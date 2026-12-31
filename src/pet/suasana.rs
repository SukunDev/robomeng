//! Suasana: keadaan yang berlangsung lama, seperti CPU sibuk atau baterai lemah. Tiap suasana punya
//! animasi saat mulai, selama berlangsung, dan saat selesai.

use std::f64::consts::TAU;

use super::{Keadaan, Pet, bermain::Rencana};
use crate::pc::Kondisi;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Suasana {
    BateraiLemah,
    Panas,
    Kenyang,
    Musik,
}

pub(super) const SAAT_DICAS: &[&str] = &["cas-colok", "cas-isi", "cas-otot"];
pub(super) const SAAT_DICABUT: &[&str] = &["kaget", "tutup-cari", "bangun-bingung"];
/// Diputar di depan jendela, karena pengguna perlu tahu.
pub(super) const LAPOR_BATERAI: &[&str] = &["lemas-lapor", "lemas-baterai", "lemas-oleng"];

const JOGET: &[&str] = &[
    "joget-goyang",
    "joget-tangan",
    "joget-angguk",
    "joget-gitar",
];
/// Dua ketukan joget, dalam detik; sama dengan dua gambar `joget-*`.
const DUA_KETUKAN: f64 = 0.48;

/// Dari 100 kali memilih kegiatan, sebanyak ini mengikuti suasana.
const PELUANG: u64 = 70;

impl Suasana {
    #[cfg(test)]
    pub(super) const SEMUA: [Self; 4] =
        [Self::BateraiLemah, Self::Panas, Self::Kenyang, Self::Musik];

    pub(super) fn mulai(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-oleng", "sedih", "lemas-baterai"],
            Self::Panas => &["panas-sadar", "panas-ngebul", "panas"],
            Self::Kenyang => &["kenyang-sendawa", "kenyang-buncit", "kenyang-cegukan"],
            Self::Musik => &["musik-pasang", "musik-dengar", "musik-jentik"],
        }
    }

    pub(super) fn selama(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-duduk", "lemas-baterai", "lemas-oleng"],
            Self::Panas => &["panas-kipas", "panas-lap", "panas-megap", "panas-ngebul"],
            Self::Kenyang => &["kenyang-elus", "kenyang-cegukan", "kenyang-buncit"],
            Self::Musik => JOGET,
        }
    }

    pub(super) fn selesai(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => SAAT_DICAS,
            Self::Panas => &["panas-lega", "panas-minum", "bangun-regang"],
            Self::Kenyang => &["kenyang-kempis", "tertawa", "bangun-regang"],
            Self::Musik => &["musik-lepas", "musik-bungkuk", "musik-lagi"],
        }
    }
}

impl Pet {
    /// Keadaan PC yang terbaru.
    pub fn perbarui_kondisi(&mut self, k: Kondisi) {
        let dicas_lalu = std::mem::replace(&mut self.dicas, k.dicas);
        let tadi_lemah = self.suasana.contains(&Suasana::BateraiLemah);
        let dipaksa = self.dipaksa.clone();
        let paksa = |s| dipaksa.contains(&s);
        self.atur_suasana(Suasana::Panas, k.cpu_sibuk || paksa(Suasana::Panas));
        self.atur_suasana(Suasana::Kenyang, k.ram_penuh || paksa(Suasana::Kenyang));
        let lemah = k.baterai_lemah || paksa(Suasana::BateraiLemah);
        self.atur_suasana(Suasana::BateraiLemah, lemah);
        match (dicas_lalu, k.dicas) {
            // Bila tadinya lemah, akhir suasananya sudah menampilkan ini.
            (Some(false), Some(true)) if !tadi_lemah => self.bereaksi_santai(SAAT_DICAS),
            (Some(true), Some(false)) if !k.baterai_lemah => self.bereaksi_santai(SAAT_DICABUT),
            _ => {}
        }
    }

    pub fn atur_suasana(&mut self, s: Suasana, aktif: bool) {
        if self.suasana.contains(&s) == aktif {
            return;
        }
        if aktif {
            self.suasana.push(s);
            self.bereaksi_santai(s.mulai());
            self.perlu_lapor |= s == Suasana::BateraiLemah;
        } else {
            self.suasana.retain(|a| *a != s);
            self.bereaksi_santai(s.selesai());
            self.perlu_lapor &= s != Suasana::BateraiLemah;
        }
    }

    /// Bereaksi hanya bila pet sedang tidak sibuk dengan pengguna atau permainannya.
    fn bereaksi_santai(&mut self, pilihan: &[&'static str]) {
        let santai = matches!(
            self.keadaan,
            Keadaan::Diam | Keadaan::Ekspresi(_) | Keadaan::Jalan { .. }
        );
        if santai && self.rencana.is_none() && self.tingkat_klik.is_none() {
            self.bereaksi(pilihan, 1_600);
        }
    }

    pub fn atur_musik(&mut self, main: bool) {
        let paksa = self.dipaksa.contains(&Suasana::Musik);
        self.atur_suasana(Suasana::Musik, main || paksa);
    }

    /// Selama musik masih main, joget disambung tanpa berhenti dulu, kecuali sesekali.
    pub(super) fn lanjut_joget(&mut self, nama: &str) -> bool {
        let menari = JOGET.contains(&nama) || Suasana::Musik.mulai().contains(&nama);
        let hanya_musik = self.suasana == [Suasana::Musik];
        if !menari || !hanya_musik || self.pengguna_pergi || self.acak.antara(0, 99) >= 80 {
            return false;
        }
        self.bereaksi(JOGET, 3_500);
        true
    }

    /// Lakukan sesuatu sesuai suasana, bila ada.
    pub(super) fn coba_suasana(&mut self) -> bool {
        if self.perlu_lapor && !self.dunia.layar_penuh && !self.pengguna_pergi {
            self.perlu_lapor = false;
            let tujuan = self.tempat_dekat_kursor();
            self.berangkat(Rencana::Lapor, tujuan);
            return true;
        }
        // Baterai lemah didahulukan; selebihnya bergantian.
        let s = match self.suasana.as_slice() {
            [] => return false,
            aktif if aktif.contains(&Suasana::BateraiLemah) => Suasana::BateraiLemah,
            aktif => aktif[self.acak.antara(0, aktif.len() as u64 - 1) as usize],
        };
        if self.acak.antara(0, 99) >= PELUANG {
            return false;
        }
        let ms = self.acak.antara(2_000, 4_000);
        self.bereaksi(s.selama(), ms);
        true
    }
}

/// Gerak badan yang menyertai sebuah gambar ekspresi: regangan dan condongnya pada `t` detik.
pub(super) fn gerak(nama: &str, t: f64) -> Option<(f64, f64)> {
    let ayun = |periode: f64| (t / periode * TAU).sin();
    Some(match nama {
        // Terengah-engah.
        "panas-megap" => (0.04 * ayun(0.34), 0.0),
        "panas-ngebul" => (0.03 * ayun(0.26), 0.0),
        "lemas-oleng" => (-0.04, 3.0 * ayun(1.16)),
        "cas-otot" => (0.05 * ayun(0.44), 0.0),
        "joget-goyang" => (0.05 * ayun(DUA_KETUKAN), 3.0 * ayun(DUA_KETUKAN * 2.0)),
        "joget-tangan" => (0.06 * ayun(DUA_KETUKAN), 0.0),
        "joget-angguk" => (0.04 * ayun(DUA_KETUKAN), 0.0),
        "joget-gitar" => (0.04 * ayun(DUA_KETUKAN), 2.0 * ayun(DUA_KETUKAN * 2.0)),
        "kenyang-buncit" => (0.03 * ayun(0.96), 0.0),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{pet::POTONGAN, sprite::Karakter};

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 9);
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
    fn suasana_punya_awal_isi_dan_akhir() {
        for s in Suasana::SEMUA {
            let mut p = pet();
            p.atur_suasana(s, true);
            assert!(s.mulai().contains(&ekspresi(&p)));
            p.perlu_lapor = false;
            let mut terlihat = std::collections::HashSet::new();
            for _ in 0..40_000 {
                p.maju(POTONGAN);
                if let Keadaan::Ekspresi(n) = p.keadaan {
                    terlihat.insert(n);
                }
            }
            assert!(s.selama().iter().all(|n| terlihat.contains(n)), "{s:?}");
            p.diam();
            p.atur_suasana(s, false);
            assert!(s.selesai().contains(&ekspresi(&p)));
        }
    }

    #[test]
    fn baterai_lemah_dilaporkan_di_depan_sekali() {
        let mut p = pet();
        let lemah = Kondisi {
            baterai_lemah: true,
            dicas: Some(false),
            ..Kondisi::default()
        };
        let (mut kali, mut depan) = (0, false);
        for i in 0..30_000 {
            if i % 250 == 0 {
                p.perbarui_kondisi(lemah);
            }
            p.maju(POTONGAN);
            p.beri_tahu_tertutup(true);
            kali += u32::from(p.di_depan() && !depan);
            depan = p.di_depan();
            assert!(!depan || !p.bisa_disentuh(), "klik tetap tembus");
        }
        assert_eq!(kali, 1);
    }

    #[test]
    fn charger_dipasang_dan_dicabut() {
        let k = |dicas| Kondisi {
            dicas: Some(dicas),
            ..Kondisi::default()
        };
        let mut p = pet();
        p.perbarui_kondisi(k(false));
        assert_eq!(p.keadaan, Keadaan::Diam, "keadaan awal bukan kejadian");
        p.perbarui_kondisi(k(true));
        assert!(SAAT_DICAS.contains(&ekspresi(&p)));
        p.perbarui_kondisi(k(false));
        assert!(SAAT_DICABUT.contains(&ekspresi(&p)));
    }

    #[test]
    fn suasana_tidak_memotong_klik_atau_tidur() {
        let mut p = pet();
        p.diklik();
        let nama = ekspresi(&p);
        p.atur_suasana(Suasana::Panas, true);
        assert_eq!(ekspresi(&p), nama);
        let mut p = pet();
        p.pengguna_pergi();
        p.maju(Duration::from_secs(8));
        assert!(matches!(p.keadaan, Keadaan::Tidur(_)));
        p.atur_suasana(Suasana::Panas, true);
        assert!(matches!(p.keadaan, Keadaan::Tidur(_)));
    }
}
