//! Perintah dari luar untuk pet yang sedang berjalan, lewat soket milik pengguna. Dipakai untuk
//! tombol pintas, misalnya menyembunyikan pet dengan cepat.

use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    time::Duration,
};

use crate::{
    pet::{Coba, Laporan},
    warna::Warna,
};

const BATAS_TUNGGU: Duration = Duration::from_millis(200);
const PANJANG_MAKS: u64 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Perintah {
    Sembunyi,
    Tampil,
    /// Sembunyi bila tampil, dan sebaliknya.
    Ganti,
    Coba(Coba),
    Kabar(Laporan),
    Warna(Warna),
}

impl Perintah {
    pub fn baca(teks: &str) -> Option<Self> {
        Some(match teks.trim() {
            "sembunyi" => Self::Sembunyi,
            "tampil" => Self::Tampil,
            "ganti" => Self::Ganti,
            "sukses" => Self::Kabar(Laporan::Sukses),
            "gagal" => Self::Kabar(Laporan::Gagal),
            lain => match lain.split_once(' ')? {
                ("coba", nama) => Self::Coba(Coba::baca(nama)?),
                ("warna", nama) => Self::Warna(Warna::baca(nama)?),
                _ => return None,
            },
        })
    }
}

fn alamat() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join("robomeng.sock"))
}

/// Kirim perintah ke pet yang sedang berjalan.
pub fn kirim(teks: &str) -> Result<(), String> {
    Perintah::baca(teks).ok_or_else(|| format!("perintah tidak dikenal: {teks}"))?;
    let alamat = alamat().ok_or("XDG_RUNTIME_DIR tidak ada")?;
    UnixStream::connect(alamat)
        .and_then(|mut s| s.write_all(teks.as_bytes()))
        .map_err(|e| format!("tidak ada pet yang menerima perintah: {e}"))
}

/// Soket penerima. `None` bila pet lain sudah menerimanya, atau soketnya tidak bisa dibuat.
pub struct Penerima {
    pub soket: UnixListener,
    alamat: PathBuf,
}

impl Penerima {
    pub fn buka() -> Option<Self> {
        let alamat = alamat()?;
        if UnixStream::connect(&alamat).is_ok() {
            return None;
        }
        // Sisa dari pet yang sudah berhenti.
        let _ = fs::remove_file(&alamat);
        let soket = UnixListener::bind(&alamat).ok()?;
        soket.set_nonblocking(true).ok()?;
        Some(Self { soket, alamat })
    }
}

impl Drop for Penerima {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.alamat);
    }
}

/// Terima satu perintah. `Ok(None)` bila isinya tidak dikenal.
pub fn terima(soket: &UnixListener) -> io::Result<Option<Perintah>> {
    let (aliran, _) = soket.accept()?;
    aliran.set_nonblocking(false)?;
    aliran.set_read_timeout(Some(BATAS_TUNGGU))?;
    let mut teks = String::new();
    let terbaca = aliran.take(PANJANG_MAKS).read_to_string(&mut teks);
    Ok(terbaca.ok().and_then(|_| Perintah::baca(&teks)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membaca_perintah() {
        assert_eq!(Perintah::baca("sembunyi\n"), Some(Perintah::Sembunyi));
        assert_eq!(Perintah::baca("ganti"), Some(Perintah::Ganti));
        assert_eq!(
            Perintah::baca("coba ganggu"),
            Some(Perintah::Coba(Coba::Ganggu))
        );
        assert_eq!(Perintah::baca("coba terbang"), None);
        assert_eq!(Perintah::baca(""), None);
    }
}
