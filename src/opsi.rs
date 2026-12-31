//! Pilihan pengguna, dari file pengaturan lalu dari baris perintah. Namanya sama di keduanya.

use std::{env, fs, io::ErrorKind, path::PathBuf, time::Duration};

use crate::{aksesori::Aksesori, warna::Warna};

#[derive(Debug, PartialEq)]
pub struct Opsi {
    pub karakter: Option<PathBuf>,
    pub skala: Option<u32>,
    pub warna: Warna,
    pub aksesori: Aksesori,
    /// Rata-rata jarak antar intipan ke depan jendela. Nol berarti tidak pernah, juga di bawah ini.
    pub intip: Duration,
    /// Rata-rata jarak antar permainan dengan bar dan jendela.
    pub main: Duration,
    /// Rata-rata jarak antar gangguan saat pengguna bekerja.
    pub ganggu: Duration,
    /// Lama PC tidak disentuh sampai pet tidur.
    pub tidur: Duration,
    pub tanpa: Vec<Fitur>,
}

/// Reaksi yang bisa dimatikan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fitur {
    Pc,
    Musik,
    Kerja,
    Waktu,
}

impl Default for Opsi {
    fn default() -> Self {
        Self {
            karakter: None,
            skala: None,
            warna: Warna::default(),
            aksesori: Aksesori::default(),
            intip: Duration::from_secs(180),
            main: Duration::from_secs(300),
            ganggu: Duration::from_secs(600),
            tidur: Duration::from_secs(180),
            tanpa: Vec::new(),
        }
    }
}

impl Opsi {
    pub fn aktif(&self, f: Fitur) -> bool {
        !self.tanpa.contains(&f)
    }

    pub fn atur(&mut self, nama: &str, nilai: &str) -> Result<(), String> {
        let detik = || {
            let n = nilai.parse().ok().filter(|n| *n <= 86_400);
            n.map(Duration::from_secs)
                .ok_or_else(|| format!("{nama} harus angka 0 sampai 86400"))
        };
        match nama {
            "karakter" => self.karakter = Some(nilai.into()),
            "skala" => {
                let n = nilai.parse().ok().filter(|n| (1..=16).contains(n));
                self.skala = Some(n.ok_or("skala harus angka 1 sampai 16")?);
            }
            "warna" => {
                self.warna = Warna::baca(nilai).ok_or_else(|| {
                    let nama = Warna::SEMUA.map(|w| w.0).join(", ");
                    format!("warna harus salah satu dari: {nama}")
                })?;
            }
            "aksesori" => {
                self.aksesori = Aksesori::baca(nilai).ok_or_else(|| {
                    let nama = Aksesori::SEMUA.map(|a| a.0).join(", ");
                    format!("aksesori harus salah satu dari: {nama}")
                })?;
            }
            "intip" => self.intip = detik()?,
            "main" => self.main = detik()?,
            "ganggu" => self.ganggu = detik()?,
            "tidur" => self.tidur = detik()?,
            "tanpa" => {
                self.tanpa = nilai
                    .split(',')
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(|n| match n {
                        "pc" => Ok(Fitur::Pc),
                        "musik" => Ok(Fitur::Musik),
                        "kerja" => Ok(Fitur::Kerja),
                        "waktu" => Ok(Fitur::Waktu),
                        _ => Err(format!("fitur tidak dikenal: {n}")),
                    })
                    .collect::<Result<_, _>>()?;
            }
            _ => return Err(format!("opsi tidak dikenal: {nama}")),
        }
        Ok(())
    }

    /// Terapkan isi file pengaturan: satu `nama = nilai` tiap baris, `#` untuk komentar.
    fn terapkan(&mut self, isi: &str) -> Result<(), String> {
        for (i, baris) in isi.lines().enumerate() {
            let baris = baris.trim();
            if baris.is_empty() || baris.starts_with('#') {
                continue;
            }
            let (nama, nilai) = baris
                .split_once('=')
                .ok_or_else(|| format!("baris {}: harus `nama = nilai`", i + 1))?;
            self.atur(nama.trim(), nilai.trim())
                .map_err(|e| format!("baris {}: {e}", i + 1))?;
        }
        Ok(())
    }

    /// Opsi bawaan ditambah file pengaturan, bila ada.
    pub fn dari_file() -> Result<Self, String> {
        let mut opsi = Self::default();
        let Some(alamat) = alamat() else {
            return Ok(opsi);
        };
        let gagal = |e: String| format!("{}: {e}", alamat.display());
        match fs::read_to_string(&alamat) {
            Ok(isi) => opsi.terapkan(&isi).map_err(gagal)?,
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(gagal(e.to_string())),
        }
        // Pilihan terakhir lewat perintah mengalahkan file pengaturan. Bila isinya rusak, abaikan.
        if let Some(isi) = alamat_dandanan().and_then(|a| fs::read_to_string(a).ok()) {
            let mut diingat = Self::default();
            if diingat.terapkan(&isi).is_ok() {
                (opsi.warna, opsi.aksesori) = (diingat.warna, diingat.aksesori);
            }
        }
        Ok(opsi)
    }
}

/// Simpan pilihan pengguna untuk dipakai saat pet dinyalakan lagi. Gagal menyimpan tidak penting.
pub fn ingat_dandanan(dandanan: (Warna, Aksesori)) {
    if let Some(alamat) = alamat_dandanan() {
        if let Some(folder) = alamat.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let _ = fs::write(alamat, isi_dandanan(dandanan));
    }
}

fn isi_dandanan((warna, aksesori): (Warna, Aksesori)) -> String {
    let warna = Warna::SEMUA
        .iter()
        .find(|w| w.1 == warna)
        .map_or("", |w| w.0);
    let aksesori = Aksesori::SEMUA.iter().find(|a| a.1 == aksesori);
    let aksesori = aksesori.map_or("", |a| a.0);
    format!("warna = {warna}\naksesori = {aksesori}\n")
}

fn alamat_dandanan() -> Option<PathBuf> {
    Some(folder("XDG_STATE_HOME", ".local/state")?.join("robomeng/dandanan"))
}

fn folder(peubah: &str, bawaan: &str) -> Option<PathBuf> {
    env::var_os(peubah)
        .filter(|f| !f.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(bawaan)))
}

fn alamat() -> Option<PathBuf> {
    Some(folder("XDG_CONFIG_HOME", ".config")?.join("robomeng/robomeng.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_pengaturan_terbaca() {
        let mut o = Opsi::default();
        o.terapkan("# komentar\n\nskala = 3\nganggu=0\n tanpa = musik, waktu \n")
            .unwrap();
        assert_eq!((o.skala, o.ganggu), (Some(3), Duration::ZERO));
        assert_eq!(o.main, Opsi::default().main);
        assert!(!o.aktif(Fitur::Musik) && !o.aktif(Fitur::Waktu) && o.aktif(Fitur::Pc));
        o.atur("tanpa", "").unwrap();
        assert!(o.aktif(Fitur::Musik), "baris perintah mengganti isi file");
    }

    #[test]
    fn dandanan_tersimpan_utuh() {
        for (_, w) in Warna::SEMUA {
            for (_, a) in Aksesori::SEMUA {
                let mut o = Opsi::default();
                o.terapkan(&isi_dandanan((w, a))).unwrap();
                assert_eq!((o.warna, o.aksesori), (w, a));
            }
        }
    }

    #[test]
    fn kesalahan_menyebut_barisnya() {
        for (isi, pesan) in [
            ("skala = 3\nskala = 99", "baris 2: skala"),
            ("tidur", "baris 1: harus"),
            ("suara = 1", "baris 1: opsi tidak dikenal: suara"),
            ("warna = biru", "baris 1: warna harus"),
            ("tanpa = radio", "baris 1: fitur tidak dikenal: radio"),
        ] {
            let e = Opsi::default().terapkan(isi).unwrap_err();
            assert!(e.starts_with(pesan), "{e}");
        }
    }
}
