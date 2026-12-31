//! Perintah dari luar untuk pet yang sedang berjalan, lewat soket milik pengguna. Dipakai untuk
//! tombol pintas, misalnya menyembunyikan pet dengan cepat.

use std::{
    env, fs,
    io::{ErrorKind, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    time::Duration,
};

use crate::{
    aksesori::Aksesori,
    pet::{Coba, Laporan},
    warna::Warna,
};

/// Pengirim yang belum selesai setelah ini diputus.
pub const BATAS_TUNGGU: Duration = Duration::from_secs(2);
const PANJANG_MAKS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Perintah {
    Sembunyi,
    Tampil,
    /// Sembunyi bila tampil, dan sebaliknya.
    Ganti,
    Coba(Coba),
    Kabar(Laporan),
    Warna(Warna),
    Aksesori(Aksesori),
    Ingatkan(Duration),
    BatalIngatkan,
    Info,
}

impl Perintah {
    pub fn baca(teks: &str) -> Option<Self> {
        Some(match teks.trim() {
            "sembunyi" => Self::Sembunyi,
            "tampil" => Self::Tampil,
            "ganti" => Self::Ganti,
            "info" => Self::Info,
            "sukses" => Self::Kabar(Laporan::Sukses),
            "gagal" => Self::Kabar(Laporan::Gagal),
            lain => match lain.split_once(' ')? {
                ("coba", nama) => Self::Coba(Coba::baca(nama)?),
                ("ingatkan", "batal") => Self::BatalIngatkan,
                ("ingatkan", lama) => Self::Ingatkan(baca_lama(lama)?),
                ("aksesori", nama) => Self::Aksesori(Aksesori::baca(nama)?),
                ("warna", nama) => Self::Warna(Warna::baca(nama)?),
                _ => return None,
            },
        })
    }
}

/// `25` atau `25m` berarti menit, `90d` detik, dan `2j` jam. Paling lama sehari.
fn baca_lama(teks: &str) -> Option<Duration> {
    let (angka, detik) = match teks
        .trim()
        .split_at_checked(teks.trim().len().checked_sub(1)?)?
    {
        (angka, "d") => (angka, 1),
        (angka, "m") => (angka, 60),
        (angka, "j") => (angka, 3_600),
        _ => (teks.trim(), 60),
    };
    let lama = angka.parse::<u64>().ok()?.checked_mul(detik)?;
    (1..=86_400)
        .contains(&lama)
        .then(|| Duration::from_secs(lama))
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

/// Perintah yang sedang diterima dari satu pengirim, tanpa pernah menunggu.
#[derive(Default)]
pub struct Masukan(Vec<u8>);

impl Masukan {
    /// Baca yang sudah datang. `None` bila belum lengkap; `Some(None)` bila tidak dikenal.
    pub fn baca(&mut self, mut aliran: impl Read) -> Option<Option<Perintah>> {
        let mut potongan = [0; PANJANG_MAKS];
        loop {
            match aliran.read(&mut potongan) {
                Ok(0) => break,
                Ok(n) => self.0.extend_from_slice(&potongan[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return None,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return Some(None),
            }
            if self.0.contains(&b'\n') || self.0.len() > PANJANG_MAKS {
                break;
            }
        }
        let baris = self.0.split(|b| *b == b'\n').next().unwrap_or_default();
        Some(std::str::from_utf8(baris).ok().and_then(Perintah::baca))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pengirim_lambat_tidak_ditunggu() {
        let (mut kirim, terima) = UnixStream::pair().unwrap();
        terima.set_nonblocking(true).unwrap();
        let mut m = Masukan::default();
        assert_eq!(m.baca(&terima), None);
        kirim.write_all(b"sembu").unwrap();
        assert_eq!(m.baca(&terima), None);
        kirim.write_all(b"nyi\n").unwrap();
        assert_eq!(
            m.baca(&terima),
            Some(Some(Perintah::Sembunyi)),
            "tanpa ditutup"
        );

        let mut m = Masukan::default();
        kirim.write_all(&[b'x'; 200]).unwrap();
        assert_eq!(m.baca(&terima), Some(None), "terlalu panjang");

        let (mut kirim, terima) = UnixStream::pair().unwrap();
        kirim.write_all(b"ganti").unwrap();
        drop(kirim);
        assert_eq!(
            Masukan::default().baca(&terima),
            Some(Some(Perintah::Ganti))
        );
    }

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
        let ingatkan = |s| Some(Perintah::Ingatkan(Duration::from_secs(s)));
        assert_eq!(Perintah::baca("ingatkan 25"), ingatkan(1_500));
        assert_eq!(Perintah::baca("ingatkan 90d"), ingatkan(90));
        assert_eq!(Perintah::baca("ingatkan 2j"), ingatkan(7_200));
        assert_eq!(
            Perintah::baca("ingatkan batal"),
            Some(Perintah::BatalIngatkan)
        );
        for salah in ["0", "-5", "j", "25é", "25j", "99999999999999999999", ""] {
            assert_eq!(
                Perintah::baca(&format!("ingatkan {salah}")),
                None,
                "{salah}"
            );
        }
    }
}
