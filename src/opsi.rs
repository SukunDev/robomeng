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

    fn terapkan_dandanan(&mut self, isi: &str) {
        for (nama, nilai) in isi.lines().filter_map(|b| b.split_once(" = ")) {
            if matches!(nama, "warna" | "aksesori") {
                let _ = self.atur(nama, nilai);
            }
        }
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
        // Pilihan terakhir lewat perintah mengalahkan file pengaturan. Baris yang rusak diabaikan.
        if let Some(isi) = alamat_dandanan().and_then(|a| fs::read_to_string(a).ok()) {
            opsi.terapkan_dandanan(&isi);
        }
        Ok(opsi)
    }
}

/// Simpan pilihan yang dikirim pengguna untuk dipakai saat pet dinyalakan lagi. Hanya yang dikirim,
/// supaya yang lain tetap mengikuti file pengaturan. Gagal menyimpan tidak penting.
pub fn ingat(nama: &str, nilai: &str) {
    if let Some(alamat) = alamat_dandanan() {
        if let Some(folder) = alamat.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let lama = fs::read_to_string(&alamat).unwrap_or_default();
        let _ = fs::write(alamat, perbarui(&lama, nama, nilai));
    }
}

fn perbarui(isi: &str, nama: &str, nilai: &str) -> String {
    let lain = |b: &&str| b.split_once(" = ").is_some_and(|(n, _)| n != nama);
    let mut baris: Vec<&str> = isi.lines().filter(lain).collect();
    let baru = format!("{nama} = {nilai}");
    baris.push(&baru);
    baris.join("\n") + "\n"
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
    fn hanya_dandanan_yang_dikirim_yang_diingat() {
        let mut isi = String::new();
        for (nama, a) in Aksesori::SEMUA {
            isi = perbarui(&isi, "aksesori", nama);
            let mut o = Opsi::default();
            o.terapkan("warna = mint").unwrap();
            o.terapkan_dandanan(&isi);
            assert_eq!(
                (o.warna, o.aksesori),
                (Warna::Mint, a),
                "warna dari file tetap"
            );
        }
        for (nama, w) in Warna::SEMUA {
            isi = perbarui(&isi, "warna", nama);
            let mut o = Opsi::default();
            o.terapkan_dandanan(&format!("rusak\nwarna = x\nganggu = 1\n{isi}"));
            assert_eq!((o.warna, o.aksesori), (w, Aksesori::Bunga));
            assert_eq!(o.ganggu, Opsi::default().ganggu);
        }
        assert_eq!(isi.lines().count(), 2);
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
