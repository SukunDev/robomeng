//! Mengejar kursor yang bergerak di dekat lantai, seperti kucing. Kursornya sendiri tidak disentuh.

use std::time::Duration;

use super::{Keadaan, LAJU_JALAN, LARI, Pet, SELAMANYA};

pub(super) const MENGINTAI: &[&str] = &["kejar-intai", "kejar-kaget", "kejar-pemanasan"];
pub(super) const TERTANGKAP: &[&str] = &["kejar-terkam", "kejar-cakar", "kejar-menang"];
pub(super) const LOLOS: &[&str] = &["tutup-cari", "tepi-pandang", "tutup-lesu"];

const JEDA_KEJAR: Duration = Duration::from_secs(45);
/// Kursor yang diam selama ini tidak menarik lagi.
const KURSOR_MENARIK: Duration = Duration::from_secs(2);
const LAMA_KEJAR: f64 = 7.0;
// Dalam piksel sprite.
const TINGGI_MULAI: f64 = 60.0;
const TINGGI_MENYERAH: f64 = 90.0;
const JARAK_MULAI: std::ops::RangeInclusive<f64> = 30.0..=220.0;
const JARAK_TERTANGKAP: f64 = 4.0;

/// Letak kursor terakhir yang diketahui.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kursor {
    pub x: f64,
    /// Ketinggiannya dari lantai.
    pub naik: f64,
    bergerak: Duration,
}

impl Pet {
    /// Letak kursor dari kiri layar dan dari lantai, dalam piksel sprite.
    pub fn catat_kursor(&mut self, x: f64, naik: f64) {
        let bergerak = match self.kursor {
            Some(k) if (k.x - x).hypot(k.naik - naik) < 1.0 => k.bergerak,
            _ => self.waktu,
        };
        self.kursor = Some(Kursor { x, naik, bergerak });
    }

    /// Apakah letak kursor perlu diikuti terus.
    pub fn mengejar(&self) -> bool {
        matches!(self.keadaan, Keadaan::Mengintai(_) | Keadaan::Mengejar)
    }

    fn tujuan_kejar(&self) -> Option<f64> {
        let tengah = f64::from(self.karakter.lebar) / 2.0;
        let k = self.kursor?;
        Some((k.x - tengah).clamp(0.0, self.batas))
    }

    pub(super) fn coba_mengejar(&mut self) -> bool {
        let Some(k) = self.kursor else {
            return false;
        };
        let jarak = self.tujuan_kejar().map_or(0.0, |t| (t - self.x).abs());
        let menarik = self.waktu - k.bergerak < KURSOR_MENARIK
            && k.naik < TINGGI_MULAI
            && JARAK_MULAI.contains(&jarak);
        if !menarik
            || self.jeda_main.is_zero()
            || !self.menuju_kejar.is_zero()
            || !self.karakter.punya(LARI)
            || self.tertutup_di_sini()
        {
            return false;
        }
        self.mulai_mengejar();
        true
    }

    pub(super) fn mulai_mengejar(&mut self) {
        self.menuju_kejar = self.acak.sekitar(JEDA_KEJAR);
        self.rencana = None;
        let nama = self.pilih(MENGINTAI);
        self.ganti(Keadaan::Mengintai(nama), self.lama_utuh(nama, 0));
    }

    pub(super) fn selesai_mengintai(&mut self) {
        self.gaya_jalan = LARI;
        self.ganti(Keadaan::Mengejar, SELAMANYA);
        self.kenyal.laju = 2.0;
    }

    pub(super) fn bergeser_mengejar(&mut self, detik: f64) {
        let tinggi = self.kursor.map_or(f64::MAX, |k| k.naik);
        let Some(tujuan) = self.tujuan_kejar().filter(|_| tinggi < TINGGI_MENYERAH) else {
            self.bereaksi(LOLOS, 0);
            return;
        };
        let sisa = tujuan - self.x;
        if sisa.abs() <= JARAK_TERTANGKAP {
            self.bereaksi(TERTANGKAP, 0);
            self.kenyal.laju = -3.0;
        } else if self.lama > LAMA_KEJAR {
            self.bereaksi(LOLOS, 0);
        } else {
            self.hadap_kiri = sisa < 0.0;
            self.x += (LAJU_JALAN * 2.0 * detik).min(sisa.abs()).copysign(sisa);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dunia::{Dunia, Jendela},
        pet::POTONGAN,
        sprite::Karakter,
    };

    /// Pet santai dengan kursor yang terus bergerak di sekitar `(x, naik)`.
    fn jalankan(p: &mut Pet, x: f64, naik: f64, lama: u64, selesai: impl Fn(&Pet) -> bool) -> bool {
        let akhir = p.waktu + Duration::from_secs(lama);
        let mut geser = 0.0;
        while p.waktu < akhir {
            if selesai(p) {
                return true;
            }
            geser = 2.0 - geser;
            p.catat_kursor(x + geser, naik);
            p.maju(POTONGAN);
        }
        false
    }

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 4);
        p.atur_batas(400.0, 200.0);
        p.jeda_main = Duration::from_secs(3_600);
        p.menuju_main = p.jeda_main;
        p.x = 200.0;
        p
    }

    fn sedang(p: &Pet, daftar: &[&str]) -> bool {
        matches!(p.keadaan, Keadaan::Ekspresi(n) if daftar.contains(&n))
    }

    #[test]
    fn kursor_di_lantai_dikejar_sampai_tertangkap() {
        for kursor in [80.0, 330.0] {
            let mut p = pet();
            assert!(jalankan(&mut p, kursor, 20.0, 60, Pet::mengejar));
            assert!(!p.di_depan());
            assert!(jalankan(&mut p, kursor, 20.0, 10, |p| sedang(
                p, TERTANGKAP
            )));
            assert!((p.x() + 16.0 - kursor).abs() < 8.0);
        }
    }

    #[test]
    fn menyerah_bila_kursor_naik_atau_tak_terkejar() {
        let mut p = pet();
        assert!(jalankan(&mut p, 80.0, 20.0, 60, |p| p.keadaan == Keadaan::Mengejar));
        assert!(jalankan(&mut p, 80.0, 150.0, 1, |p| sedang(p, LOLOS)));

        let mut p = pet();
        p.catat_kursor(40.0, 10.0);
        p.mulai_mengejar();
        let mulai = p.waktu;
        while p.mengejar() {
            // Selalu lari menjauh.
            let x = if p.x() < 200.0 { 380.0 } else { 20.0 };
            p.catat_kursor(x, 10.0);
            p.maju(POTONGAN);
            assert!(p.waktu - mulai < Duration::from_secs(12));
        }
        assert!(sedang(&p, LOLOS));
    }

    #[test]
    fn tidak_mengejar_bila_tertutup_diam_atau_tinggi() {
        let mut p = pet();
        assert!(
            !jalankan(&mut p, 80.0, 120.0, 60, Pet::mengejar),
            "terlalu tinggi"
        );
        p.catat_kursor(80.0, 10.0);
        for _ in 0..8_000 {
            p.maju(POTONGAN);
            assert!(
                p.waktu < Duration::from_secs(62) || !p.mengejar(),
                "kursornya diam"
            );
        }
        let mut p = pet();
        p.perbarui_dunia(Dunia {
            jendela: vec![Jendela {
                id: 1,
                kiri: 0.0,
                lebar: 432.0,
                atas: 200.0,
                bawah: 2.0,
            }],
            ..Dunia::default()
        });
        assert!(
            !jalankan(&mut p, 80.0, 10.0, 60, Pet::mengejar),
            "tertutup jendela"
        );
    }
}
