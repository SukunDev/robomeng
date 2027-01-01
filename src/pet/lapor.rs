//! Kabar yang perlu diketahui pengguna. Pet langsung berpindah ke depan jendela di dekat kursor,
//! menyampaikannya, lalu pulang.

use super::{Keadaan, Pet, bermain::MUNCUL_DI_BAR, bermain::Rencana, info::SAAT_INFO};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Laporan {
    BateraiLemah,
    Larut,
    /// Detik-detik terakhir tahun ini, disambung `TahunBaru`.
    HitungMundur,
    TahunBaru,
    /// Pengingat yang diminta pengguna sudah waktunya.
    Pengingat,
    /// Pengguna kembali setelah lama pergi.
    Sambutan,
    /// Pekerjaan yang ditunggu pengguna berhasil atau gagal, misalnya build.
    Sukses,
    Gagal,
}

impl Laporan {
    #[cfg(test)]
    pub(super) const SEMUA: [Self; 8] = [
        Self::BateraiLemah,
        Self::Larut,
        Self::HitungMundur,
        Self::TahunBaru,
        Self::Pengingat,
        Self::Sambutan,
        Self::Sukses,
        Self::Gagal,
    ];

    pub(super) fn animasi(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-lapor", "lemas-baterai", "lemas-oleng"],
            Self::Larut => &["malam-jam", "malam-bantal", "malam-selimut"],
            Self::HitungMundur => SAAT_INFO,
            Self::TahunBaru => &["pesta-api", "pesta-terompet", "pesta-topi"],
            Self::Pengingat => &["ingat-weker", "ingat-lonceng", "ingat-papan"],
            Self::Sambutan => &["sambut-lambai", "sambut-hati", "sambut-spanduk"],
            Self::Sukses => &["sukses-konfeti", "sukses-piala", "sukses-jempol"],
            Self::Gagal => &["gagal-panik", "gagal-kutu", "gagal-pingsan"],
        }
    }

    /// Banyaknya babak setelah yang pertama.
    pub(super) fn babak(self) -> u32 {
        match self {
            Self::Sukses | Self::Gagal | Self::Sambutan | Self::HitungMundur => 0,
            Self::BateraiLemah | Self::Larut => 1,
            Self::Pengingat => 2,
            Self::TahunBaru => 4,
        }
    }
}

/// Tanda bahwa permintaan pengingat sudah diterima.
pub(super) const SAAT_MENCATAT: &[&str] = &["catat-tulis", "catat-hormat", "catat-putar"];

/// Sisa detik saat pet dipanggil; muncul di depan jendela butuh sekitar 3 detik.
pub(super) const MULAI_MENGHITUNG: i8 = 14;
/// Kurang dari ini, pet tidak sempat menghitung.
pub(super) const SISA_MINIMAL: i8 = 5;

impl Pet {
    pub(super) fn menghitung_mundur(&self) -> bool {
        matches!(self.keadaan, Keadaan::Mengganggu(_))
            && self.melapor == Some(Laporan::HitungMundur)
    }

    pub fn mencatat(&mut self) {
        self.bereaksi_santai(SAAT_MENCATAT);
    }

    /// Sampaikan secepatnya. Bila pet sedang sibuk atau pengguna pergi, tunggu dulu.
    pub fn kabari(&mut self, l: Laporan) {
        self.antre_lapor(l);
        let tidur = matches!(self.keadaan, Keadaan::Tidur(_));
        let sibuk = tidur || self.tingkat_klik.is_some() || self.makan.is_some();
        if self.bisa_bereaksi() && !sibuk {
            self.coba_lapor();
        }
    }

    pub(super) fn antre_lapor(&mut self, l: Laporan) {
        // Dari beberapa pekerjaan yang selesai, cukup hasil yang terbaru.
        let hasil = |l: &Laporan| matches!(l, Laporan::Sukses | Laporan::Gagal);
        self.laporan.retain(|a| *a != l && !(hasil(a) && hasil(&l)));
        self.laporan.push(l);
    }

    pub fn batal_lapor(&mut self, l: Laporan) {
        self.laporan.retain(|a| *a != l);
    }

    pub(super) fn coba_lapor(&mut self) -> bool {
        let layar_diketahui = self.batas < f64::MAX;
        if self.laporan.is_empty()
            || !layar_diketahui
            || !self.bisa_berpindah()
            || self.dunia.layar_penuh
            || self.pengguna_pergi
            || self.sembunyi
        {
            return false;
        }
        let l = self.laporan.remove(0);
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
        p.catat_kursor(100.0, 150.0);
        p
    }

    fn terlihat(p: &Pet) -> bool {
        p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count() >= 40
    }

    #[test]
    fn kabar_disampaikan_di_dekat_kursor_lalu_pulang() {
        for l in Laporan::SEMUA {
            let mut p = pet();
            p.waktu_setempat.hitung_mundur = Some(10);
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
            assert!(tampil && p.laporan.is_empty());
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
        assert_eq!(p.laporan, [Laporan::Sukses]);
        p.perbarui_dunia(Dunia::default());
        while !p.di_depan() {
            p.maju(POTONGAN);
            assert!(p.waktu < Duration::from_secs(80));
        }
        assert!(p.laporan.is_empty());
    }

    #[test]
    fn disambut_hanya_setelah_lama_pergi() {
        for (menit, disambut) in [(5, false), (40, true)] {
            let mut p = pet();
            p.pengguna_pergi();
            p.maju(Duration::from_secs(10));
            p.pengguna_kembali(Duration::from_secs(menit * 60));
            let mut tampil = false;
            for _ in 0..3_000 {
                p.maju(POTONGAN);
                p.beri_tahu_tertutup(true);
                tampil |= p.di_depan();
            }
            assert_eq!(tampil, disambut, "{menit} menit");
        }
    }

    #[test]
    fn menghitung_mundur_lalu_disambung_kembang_api() {
        let mut p = pet();
        let mut layar = Vec::new();
        for detik in (0..=MULAI_MENGHITUNG).rev() {
            p.atur_waktu(crate::waktu::Waktu {
                hitung_mundur: (detik > 0).then_some(detik),
                tahun_baru: detik == 0,
                ..Default::default()
            });
            if detik == 0 {
                break;
            }
            for _ in 0..125 {
                p.maju(POTONGAN);
            }
            if p.menghitung_mundur() {
                layar.push(p.gambar().0.piksel.clone());
            }
        }
        assert!(layar.len() >= 10, "sudah tampil di sepuluh detik terakhir");
        assert!(layar.windows(2).all(|l| l[0] != l[1]), "angkanya berganti");
        let pesta = Laporan::TahunBaru.animasi();
        assert!(matches!(p.keadaan, Keadaan::Mengganggu(n) if pesta.contains(&n)));
        assert!(p.di_depan() && p.laporan.is_empty());
    }

    /// Jalankan pergantian tahun dari `sisa` detik sebelumnya sampai 25 detik sesudahnya.
    fn ganti_tahun(p: &mut Pet, sisa: i8) -> Option<i32> {
        let mut pesta = None;
        for t in -i32::from(sisa)..25 {
            p.atur_waktu(crate::waktu::Waktu {
                hitung_mundur: (t < 0).then_some(-t as i8),
                tahun_baru: t >= 0,
                pesta: true,
                ..Default::default()
            });
            for _ in 0..125 {
                p.maju(POTONGAN);
                p.beri_tahu_tertutup(true);
                assert!(
                    t < 0 || !p.menghitung_mundur(),
                    "berdiri dengan muka kosong"
                );
                let nama = Laporan::TahunBaru.animasi();
                if t >= 0 && matches!(p.keadaan, Keadaan::Mengganggu(n) if nama.contains(&n)) {
                    pesta.get_or_insert(t);
                }
            }
        }
        pesta
    }

    #[test]
    fn pesta_tepat_waktu_walau_pet_sedang_sibuk() {
        for benih in 1..13 {
            for sisa in 1..=20 {
                let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, benih);
                p.atur_batas(400.0, 200.0);
                match benih % 4 {
                    0 => p.diklik(),
                    1 => p.kabari(Laporan::Sukses),
                    2 => p.coba(crate::pet::Coba::Ganggu),
                    _ => {}
                }
                p.maju(Duration::from_millis(benih * 137 % 5_000));
                let pesta = ganti_tahun(&mut p, sisa);
                // Paling lama: pet baru saja mulai pulang dengan roket.
                let batas = 14;
                assert!(
                    pesta.is_some_and(|t| t <= batas),
                    "benih {benih}, sisa {sisa}: {pesta:?}"
                );
            }
        }
    }

    #[test]
    fn pesta_yang_terlewat_tidak_dirayakan_besoknya() {
        let mut p = pet();
        p.sembunyikan();
        ganti_tahun(&mut p, 20);
        p.atur_waktu(crate::waktu::Waktu::default());
        assert!(p.laporan.is_empty());
    }

    #[test]
    fn kabar_tidak_saling_menghapus() {
        let mut p = pet();
        p.sembunyikan();
        for l in [
            Laporan::BateraiLemah,
            Laporan::Gagal,
            Laporan::Larut,
            Laporan::Sukses,
        ] {
            p.kabari(l);
        }
        let sisa = [Laporan::BateraiLemah, Laporan::Larut, Laporan::Sukses];
        assert_eq!(
            p.laporan, sisa,
            "hanya hasil pekerjaan terbaru yang disimpan"
        );
    }

    #[test]
    fn kabar_sebelum_ukuran_layar_diketahui_ditunda() {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 21);
        p.atur_waktu(crate::waktu::Waktu {
            pesta: true,
            tahun_baru: true,
            ..Default::default()
        });
        p.kabari(Laporan::TahunBaru);
        assert_eq!(p.laporan, [Laporan::TahunBaru]);
        p.atur_batas(400.0, 200.0);
        while !p.mengganggu() {
            p.maju(POTONGAN);
            assert!(p.waktu < Duration::from_secs(40));
        }
    }
}
