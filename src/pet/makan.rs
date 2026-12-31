//! File yang diseret ke pet, dan roda tetikus yang diputar di atasnya. Pet hanya berpura-pura makan;
//! file-nya tidak dibaca dan tidak diubah.

use std::time::Duration;

use super::{Keadaan, Pet};

pub(super) const FILE_DATANG: &[&str] = &["file-mangap", "file-tangkap", "file-endus"];
pub(super) const FILE_BATAL: &[&str] = &["tutup-lesu", "sedih", "kesal-buang-muka"];
pub(super) const FILE_DIMAKAN: &[&str] = &["file-kunyah", "file-telan", "file-muat"];
pub(super) const SESUDAH_MAKAN: &[&str] = &["file-jilat", "kenyang-sendawa", "sukses-jempol"];
pub(super) const SAAT_DIGULIR: &[&str] = &["gulir-layar", "gulir-geli", "gulir-ombak"];

/// Putaran roda sebanyak ini tanpa berhenti membuat pet bereaksi.
const GULIR_BEREAKSI: f64 = 5.0;
const JEDA_GULIR: Duration = Duration::from_millis(700);

/// Tahap makan file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Makan {
    /// File masih dipegang pengguna di atas pet.
    Menunggu,
    Mengunyah,
}

impl Pet {
    pub fn file_datang(&mut self) {
        if self.bisa_bereaksi() || matches!(self.keadaan, Keadaan::Info(_)) {
            self.bereaksi(FILE_DATANG, 0);
            self.makan = Some(Makan::Menunggu);
        }
    }

    /// Filenya dibawa pergi lagi.
    pub fn file_pergi(&mut self) {
        if self.makan == Some(Makan::Menunggu) {
            self.bereaksi(FILE_BATAL, 1_400);
        }
    }

    pub fn file_dilepas(&mut self) {
        if self.makan == Some(Makan::Menunggu) {
            self.bereaksi(FILE_DIMAKAN, 1_400);
            self.makan = Some(Makan::Mengunyah);
            self.kenyal.laju = 3.0;
        }
    }

    /// Babak berikutnya setelah sebuah animasi makan selesai.
    pub(super) fn lanjut_makan(&mut self, nama: &str) -> bool {
        match self.makan {
            // Tetap dengan animasi yang sama selama filenya masih dipegang.
            Some(Makan::Menunggu) => self.sisa = self.lama_utuh(nama, 0),
            Some(Makan::Mengunyah) => self.bereaksi(SESUDAH_MAKAN, 900),
            None => return false,
        }
        true
    }

    /// Selama roda masih diputar, reaksinya diteruskan dengan animasi yang sama.
    pub(super) fn lanjut_digulir(&mut self, nama: &str) -> bool {
        let masih = self.digulir_terus && self.waktu - self.gulir_terakhir < JEDA_GULIR;
        if masih {
            self.sisa = self.lama_utuh(nama, 0);
        }
        masih
    }

    /// Roda diputar sebanyak `putaran`; positif berarti ke bawah. Badannya ikut meregang ke atas atau
    /// tergencet ke bawah.
    pub fn digulir(&mut self, putaran: f64) {
        if !self.bisa_bereaksi() || self.makan.is_some() {
            return;
        }
        self.kenyal.laju = (self.kenyal.laju - putaran * 1.4).clamp(-4.0, 4.0);
        if self.waktu - self.gulir_terakhir > JEDA_GULIR {
            self.gulir = 0.0;
        }
        self.gulir_terakhir = self.waktu;
        self.gulir += putaran.abs();
        // Seperti klik beruntun: jangan memotong reaksi yang sedang diputar.
        if self.gulir >= GULIR_BEREAKSI && !self.digulir_terus && self.tingkat_klik.is_none() {
            self.gulir = 0.0;
            self.bereaksi(SAAT_DIGULIR, 900);
            self.digulir_terus = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pet::{Laporan, POTONGAN, Suasana},
        sprite::Karakter,
    };

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 13);
        p.atur_batas(400.0, 200.0);
        p
    }

    fn ekspresi(p: &Pet) -> &'static str {
        match p.keadaan {
            Keadaan::Ekspresi(n) => n,
            lain => panic!("bukan ekspresi: {lain:?}"),
        }
    }

    #[test]
    fn file_ditunggu_dimakan_lalu_puas() {
        let mut p = pet();
        p.file_datang();
        p.atur_suasana(Suasana::Panas, true);
        p.jendela_dibuka();
        p.kabari(Laporan::Sukses);
        let nama = ekspresi(&p);
        for _ in 0..1_000 {
            assert_eq!(ekspresi(&p), nama, "menunggu terus");
            p.maju(POTONGAN);
        }
        p.file_dilepas();
        p.file_pergi();
        assert!(
            FILE_DIMAKAN.contains(&ekspresi(&p)),
            "kabar pergi setelah dilepas diabaikan"
        );
        while FILE_DIMAKAN.contains(&ekspresi(&p)) {
            p.maju(POTONGAN);
        }
        assert!(SESUDAH_MAKAN.contains(&ekspresi(&p)));
        p.maju(Duration::from_secs(4));
        assert_eq!(p.makan, None);

        // Juga selagi mukanya menampilkan jam.
        let mut p = pet();
        p.tunjukkan_info(9, 0);
        p.file_datang();
        assert!(FILE_DATANG.contains(&ekspresi(&p)));
        p.file_pergi();
        assert!(FILE_BATAL.contains(&ekspresi(&p)));
        p.file_dilepas();
        assert!(FILE_BATAL.contains(&ekspresi(&p)));
    }

    #[test]
    fn digulir_mengubah_bentuk_lalu_bereaksi_tanpa_terpotong() {
        let mut p = pet();
        p.digulir(-1.0);
        p.maju(Duration::from_millis(60));
        assert!(p.bentuk().regang > 1.02, "ke atas memanjang");
        assert_eq!(p.keadaan, Keadaan::Diam, "sekali putar belum bereaksi");
        for _ in 0..5 {
            p.digulir(1.0);
        }
        let nama = ekspresi(&p);
        assert!(SAAT_DIGULIR.contains(&nama));
        for _ in 0..500 {
            p.digulir(1.0);
            p.maju(Duration::from_millis(20));
            assert_eq!(ekspresi(&p), nama);
        }
    }
}
