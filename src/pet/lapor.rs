//! Kabar yang perlu diketahui pengguna. Pet langsung berpindah ke depan jendela di dekat kursor,
//! menyampaikannya, lalu pulang.

use super::{Keadaan, Pet, bermain::MUNCUL_DI_BAR, bermain::Rencana};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Laporan {
    BateraiLemah,
    Larut,
    TahunBaru,
    /// Pekerjaan yang ditunggu pengguna berhasil atau gagal, misalnya build.
    Sukses,
    Gagal,
}

impl Laporan {
    #[cfg(test)]
    pub(super) const SEMUA: [Self; 5] = [
        Self::BateraiLemah,
        Self::Larut,
        Self::TahunBaru,
        Self::Sukses,
        Self::Gagal,
    ];

    pub(super) fn animasi(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-lapor", "lemas-baterai", "lemas-oleng"],
            Self::Larut => &["malam-jam", "malam-bantal", "malam-selimut"],
            Self::TahunBaru => &["pesta-api", "pesta-terompet", "pesta-topi"],
            Self::Sukses => &["sukses-konfeti", "sukses-piala", "sukses-jempol"],
            Self::Gagal => &["gagal-panik", "gagal-kutu", "gagal-pingsan"],
        }
    }

    /// Banyaknya babak setelah yang pertama.
    pub(super) fn babak(self) -> u32 {
        match self {
            Self::Sukses | Self::Gagal => 0,
            Self::BateraiLemah | Self::Larut => 1,
            Self::TahunBaru => 4,
        }
    }
}

impl Pet {
    /// Sampaikan secepatnya. Bila pet sedang sibuk atau pengguna pergi, tunggu dulu.
    pub fn kabari(&mut self, l: Laporan) {
        self.laporan = Some(l);
        let tidur = matches!(self.keadaan, Keadaan::Tidur(_));
        if self.bisa_bereaksi() && !tidur && self.tingkat_klik.is_none() {
            self.coba_lapor();
        }
    }

    pub(super) fn batal_lapor(&mut self, l: Laporan) {
        if self.laporan == Some(l) {
            self.laporan = None;
        }
    }

    pub(super) fn coba_lapor(&mut self) -> bool {
        if self.dunia.layar_penuh || self.pengguna_pergi || self.sembunyi {
            return false;
        }
        let Some(l) = self.laporan.take() else {
            return false;
        };
        let nama = self.pilih(MUNCUL_DI_BAR);
        self.masuk(nama, true);
        self.rencana = Some(Rencana::Lapor(l));
        // Tidak berjalan ke sana, supaya kabarnya tidak terlambat.
        self.pindah = Some(self.tempat_dekat_kursor());
        true
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{dunia::Dunia, pet::POTONGAN, sprite::Karakter};

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 21);
        p.atur_batas(400.0, 200.0);
        p.catat_kursor(100.0);
        p
    }

    fn terlihat(p: &Pet) -> bool {
        p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count() >= 40
    }

    #[test]
    fn kabar_disampaikan_di_dekat_kursor_lalu_pulang() {
        for l in Laporan::SEMUA {
            let mut p = pet();
            p.kabari(l);
            let mut tampil = false;
            while p.keadaan != Keadaan::Diam {
                let (x, tadi) = (p.x(), terlihat(&p));
                p.maju(POTONGAN);
                p.beri_tahu_tertutup(true);
                if (p.x() - x).abs() > 1.0 {
                    assert!(!tadi && !terlihat(&p), "berpindah tempat saat terlihat");
                }
                if let Keadaan::Mengganggu(n) = p.keadaan {
                    assert!(l.animasi().contains(&n));
                    assert!((p.x() + 16.0 - 100.0).abs() <= 40.0);
                    assert!(p.di_depan() && !p.bisa_disentuh());
                    tampil = true;
                }
                assert!(p.waktu < Duration::from_secs(40), "{l:?} macet");
            }
            assert!(tampil && p.laporan.is_none());
        }
    }

    #[test]
    fn kabar_menunggu_sampai_bisa_dilihat() {
        let mut p = pet();
        p.perbarui_dunia(Dunia {
            layar_penuh: true,
            ..Dunia::default()
        });
        p.kabari(Laporan::Sukses);
        p.maju(Duration::from_secs(30));
        assert_eq!(p.laporan, Some(Laporan::Sukses));
        p.perbarui_dunia(Dunia::default());
        while !p.di_depan() {
            p.maju(POTONGAN);
            assert!(p.waktu < Duration::from_secs(80));
        }
        assert_eq!(p.laporan, None);
    }
}
