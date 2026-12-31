//! Menyembunyikan pet atas permintaan pengguna, dan memunculkannya lagi. Juga memicu reaksi untuk
//! dicoba.

use std::time::Duration;

use super::{Keadaan, Pet, SELAMANYA, Suasana, bermain::MUNCUL_DI_BAR, pasangan};
use crate::{aksesori::Aksesori, aplikasi::Kegiatan, warna::Warna};

/// Gambar dengan piksel lebih sedikit dari ini dianggap kosong.
const KOSONG: usize = 40;

/// Reaksi yang bisa dipicu untuk dicoba. Suasana menyala sampai dipicu sekali lagi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Coba {
    Ganggu,
    Main,
    Kejar,
    Suasana(Suasana),
}

impl Coba {
    pub fn baca(nama: &str) -> Option<Self> {
        Some(match nama {
            "ganggu" => Self::Ganggu,
            "main" => Self::Main,
            "kejar" => Self::Kejar,
            "panas" => Self::Suasana(Suasana::Panas),
            "kenyang" => Self::Suasana(Suasana::Kenyang),
            "musik" => Self::Suasana(Suasana::Musik),
            "koding" => Self::Suasana(Suasana::Kerja(Kegiatan::Koding)),
            "gambar" => Self::Suasana(Suasana::Kerja(Kegiatan::Menggambar)),
            "game" => Self::Suasana(Suasana::Kerja(Kegiatan::Bermain)),
            "baca" => Self::Suasana(Suasana::Kerja(Kegiatan::Membaca)),
            "malam" => Self::Suasana(Suasana::Larut),
            "pesta" => Self::Suasana(Suasana::Pesta),
            "putus" => Self::Suasana(Suasana::JaringanPutus),
            "lemas" => Self::Suasana(Suasana::BateraiLemah),
            _ => return None,
        })
    }
}

impl Pet {
    pub fn tersembunyi(&self) -> bool {
        self.sembunyi
    }

    /// Menghilang secepatnya. Bila pet sedang di udara atau dipegang, tunggu ia turun dulu.
    pub fn sembunyikan(&mut self) {
        if std::mem::replace(&mut self.sembunyi, true) {
            return;
        }
        match self.keadaan {
            _ if self.naik >= self.langit + f64::from(self.karakter.tinggi) => self.lenyap(),
            _ if self.bertumpu() => self.lepas_pijakan(0.0),
            Keadaan::Memanjat { .. } | Keadaan::DiAtasBar(_) | Keadaan::Merosot => {
                let arah = if self.dinding_kanan { -1.0 } else { 1.0 };
                self.lompat("jatuh-terbang", 60.0 * arah, 0.0);
            }
            // Baru mulai mengintip dan belum ada yang terlihat.
            Keadaan::Muncul(_) if self.nyaris_kosong() => self.lenyap(),
            // Yang ini memeriksa `sembunyi` sendiri begitu gerakannya selesai.
            Keadaan::Diseret(_)
            | Keadaan::Jatuh(_)
            | Keadaan::Masuk(_)
            | Keadaan::Keluar(_)
            | Keadaan::Muncul(_)
            | Keadaan::Merunduk(_)
            | Keadaan::MunculLagi
            | Keadaan::Roket
            | Keadaan::DariLangit
            | Keadaan::Payung => {}
            _ => self.menghilang(),
        }
    }

    fn nyaris_kosong(&self) -> bool {
        let piksel = self.gambar().0.piksel.as_chunks::<4>().0;
        piksel.iter().filter(|p| p[3] > 0).count() < KOSONG
    }

    /// Warna dan aksesori yang berlaku, termasuk yang masih menunggu dipakai.
    pub fn dandanan(&self) -> (Warna, Aksesori) {
        let (warna, aksesori) = self.karakter.dandanan();
        (
            self.warna_baru.unwrap_or(warna),
            self.aksesori_baru.unwrap_or(aksesori),
        )
    }

    /// Pergi lewat pintu, portal, atau asap, di lapisan yang sekarang.
    pub(super) fn menghilang(&mut self) {
        self.rencana = None;
        self.pindah = None;
        self.tetap_di_belakang = false;
        let nama = self.pilih(MUNCUL_DI_BAR);
        let ke_depan = !self.di_depan();
        self.masuk(nama, ke_depan);
    }

    /// Sudah tidak terlihat; mulai bersembunyi.
    pub(super) fn lenyap(&mut self) {
        self.rencana = None;
        self.pindah = None;
        self.tetap_di_belakang = false;
        self.pijakan = None;
        self.pakai_dandanan();
        self.naik = 0.0;
        self.turun = f64::from(self.karakter.tinggi) * 1.4;
        self.ganti(Keadaan::Sembunyi, SELAMANYA);
    }

    pub fn munculkan(&mut self) {
        let tadi = std::mem::take(&mut self.sembunyi);
        match self.keadaan {
            Keadaan::Sembunyi => {
                self.turun = 0.0;
                self.ke_depan = false;
                let nama = pasangan(self.pilih(MUNCUL_DI_BAR));
                self.ganti(Keadaan::Keluar(nama), self.lama_utuh(nama, 0));
            }
            // Berubah pikiran sebelum pet hilang: muncul lagi di belakang, bukan di depan.
            Keadaan::Masuk(_) if tadi && self.ke_depan && self.rencana.is_none() => {
                self.tetap_di_belakang = true;
            }
            _ => {}
        }
    }

    /// Apakah karakter ini punya gambar untuk berpindah tanpa terlihat.
    pub(super) fn bisa_berpindah(&self) -> bool {
        MUNCUL_DI_BAR
            .iter()
            .any(|n| self.karakter.punya(n) && self.karakter.punya(pasangan(n)))
    }

    /// Ganti warna bulu. Terjadi di balik pintu, portal, atau asap, supaya tidak tiba-tiba.
    pub fn ganti_warna(&mut self, warna: Warna) {
        self.warna_baru = Some(warna);
        self.mulai_berdandan();
    }

    pub fn ganti_aksesori(&mut self, aksesori: Aksesori) {
        self.aksesori_baru = Some(aksesori);
        self.mulai_berdandan();
    }

    fn mulai_berdandan(&mut self) {
        if self.keadaan == Keadaan::Sembunyi || !self.bisa_berpindah() {
            self.pakai_dandanan();
        } else if self.bisa_bereaksi() {
            self.berdandan();
        }
    }

    pub(super) fn berdandan(&mut self) {
        self.rencana = None;
        let nama = self.pilih(MUNCUL_DI_BAR);
        self.masuk(nama, true);
        self.tetap_di_belakang = true;
    }

    pub(super) fn pakai_dandanan(&mut self) {
        if let Some(w) = self.warna_baru.take() {
            self.karakter.warnai(w);
        }
        if let Some(a) = self.aksesori_baru.take() {
            self.karakter.pasang(a);
        }
    }

    /// Picu sebuah reaksi sekarang juga, bila pet sedang santai.
    pub fn coba(&mut self, apa: Coba) {
        match apa {
            Coba::Suasana(s) => {
                if self.dipaksa.contains(&s) {
                    self.dipaksa.retain(|d| *d != s);
                } else {
                    self.dipaksa.push(s);
                }
                self.segarkan_suasana(s);
            }
            Coba::Ganggu | Coba::Main if self.bisa_bereaksi() => {
                let (jeda, menuju) = if apa == Coba::Ganggu {
                    (&mut self.jeda_ganggu, &mut self.menuju_ganggu)
                } else {
                    (&mut self.jeda_main, &mut self.menuju_main)
                };
                // Tetap bisa dicoba walau fitur ini dimatikan.
                let semula = std::mem::replace(jeda, SELAMANYA);
                *menuju = Duration::ZERO;
                if apa == Coba::Ganggu {
                    self.coba_mengganggu();
                    self.jeda_ganggu = semula;
                    self.menuju_ganggu = self.acak.sekitar(semula);
                } else {
                    self.coba_bermain();
                    self.jeda_main = semula;
                    self.menuju_main = self.acak.sekitar(semula);
                }
            }
            Coba::Kejar if self.bisa_bereaksi() && self.kursor.is_some() => self.mulai_mengejar(),
            Coba::Ganggu | Coba::Main | Coba::Kejar => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dunia::Dunia,
        pet::{LAMA_MERUNDUK, Laporan, POTONGAN},
        sprite::Karakter,
    };

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 3);
        p.atur_batas(400.0, 200.0);
        p
    }

    fn terlihat(p: &Pet) -> bool {
        let isi = p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count();
        isi >= 40 && p.turun() < 32.0 && p.naik() < p.langit + 28.0
    }

    fn sampai(p: &mut Pet, selesai: impl Fn(&Pet) -> bool) {
        let mulai = p.waktu;
        while !selesai(p) {
            let (depan, tadi) = (p.di_depan(), terlihat(p));
            p.maju(POTONGAN);
            p.beri_tahu_tertutup(true);
            if depan != p.di_depan() {
                assert!(!tadi && !terlihat(p), "pindah lapisan saat terlihat");
            }
            assert!(p.waktu - mulai < Duration::from_secs(40), "{:?}", p.keadaan);
        }
    }

    #[test]
    fn sembunyi_dari_keadaan_apa_pun_lalu_muncul_lagi() {
        let mulai: [fn(&mut Pet); 7] = [
            |_| {},
            |p| p.diklik(),
            |p| p.coba(Coba::Ganggu),
            |p| {
                p.coba(Coba::Ganggu);
                sampai(p, Pet::mengganggu);
            },
            |p| {
                p.pengguna_pergi();
                p.maju(Duration::from_secs(8));
            },
            |p| {
                p.mulai_diseret((16.0, 2.0), (200.0, 150.0));
                p.maju(Duration::from_millis(500));
                p.sembunyikan();
                p.dilepas();
            },
            |p| p.masuk("roket-masuk", false),
        ];
        for mulai in mulai {
            let mut p = pet();
            mulai(&mut p);
            p.sembunyikan();
            sampai(&mut p, |p| p.keadaan == Keadaan::Sembunyi);
            assert!(!terlihat(&p) && !p.bisa_disentuh() && !p.di_depan());
            p.atur_suasana(Suasana::Panas, true);
            p.coba(Coba::Ganggu);
            p.pengguna_kembali(Duration::ZERO);
            p.maju(Duration::from_secs(60));
            assert_eq!(p.keadaan, Keadaan::Sembunyi, "tetap sembunyi");
            assert!(!p.bergerak(), "tidak menggambar saat sembunyi");
            p.munculkan();
            assert!(!terlihat(&p), "muncul berangsur");
            sampai(&mut p, |p| p.keadaan == Keadaan::Diam);
            assert_eq!((p.turun(), p.naik()), (0.0, 0.0));
        }
    }

    #[test]
    fn sembunyi_selalu_cepat_dan_halus() {
        let bar = Dunia {
            bar_kiri: true,
            ..Dunia::default()
        };
        // Kirim perintahnya di berbagai saat selama pet bermain, mengganggu, melapor, dan mengintip.
        for i in 0..240 {
            let mut p = pet();
            p.perbarui_dunia(bar.clone());
            p.x = 30.0;
            match i % 6 {
                0 | 1 => p.coba(Coba::Main),
                2 => p.coba(Coba::Ganggu),
                3 => p.kabari(Laporan::TahunBaru),
                4 => p.ganti(Keadaan::Merunduk("intip"), LAMA_MERUNDUK),
                _ => p.ganti(Keadaan::Merunduk("muncul-panjat"), LAMA_MERUNDUK),
            }
            for _ in 0..i * 9 {
                p.maju(POTONGAN);
                p.beri_tahu_tertutup(true);
            }
            let dari = p.keadaan;
            let (tadi, naik) = (terlihat(&p), p.naik());
            p.sembunyikan();
            assert!(tadi || !terlihat(&p), "{dari:?}: malah muncul");
            assert_eq!(p.naik(), naik, "{dari:?}: melompat");
            let mulai = p.waktu;
            sampai(&mut p, |p| p.keadaan == Keadaan::Sembunyi);
            assert!(
                p.waktu - mulai < Duration::from_millis(5_500),
                "{dari:?} lama"
            );
        }
    }

    #[test]
    fn batal_sembunyi_tidak_memunculkan_pet_di_depan() {
        for ms in [20, 300, 600, 900, 1_300, 2_000] {
            let mut p = pet();
            p.sembunyikan();
            p.maju(Duration::from_millis(ms));
            p.munculkan();
            while p.keadaan != Keadaan::Diam {
                p.maju(POTONGAN);
                assert!(!p.di_depan());
            }
        }
    }

    #[test]
    fn mencoba_suasana_tidak_mematikan_yang_asli() {
        let mut p = pet();
        p.atur_musik(true);
        p.coba(Coba::Suasana(Suasana::Musik));
        p.coba(Coba::Suasana(Suasana::Musik));
        assert_eq!(p.suasana, [Suasana::Musik]);
        p.atur_musik(false);
        assert!(p.suasana.is_empty());
    }

    #[test]
    fn berganti_warna_saat_tidak_terlihat() {
        let mut p = pet();
        let bulu = |p: &Pet| p.karakter().animasi("idle")[0].piksel.clone();
        let semula = bulu(&p);
        p.ganti_warna(Warna::Hitam);
        while p.keadaan != Keadaan::Diam {
            let (lama, tadi) = (bulu(&p), terlihat(&p));
            p.maju(POTONGAN);
            assert!(!p.di_depan(), "tetap di belakang jendela");
            if bulu(&p) != lama {
                assert!(!tadi && !terlihat(&p));
            }
            assert!(p.waktu < Duration::from_secs(20));
        }
        assert_ne!(bulu(&p), semula);
    }

    #[test]
    fn suasana_yang_dicoba_bertahan_sampai_dipicu_lagi() {
        let mut p = pet();
        p.coba(Coba::Suasana(Suasana::Panas));
        p.perbarui_kondisi(crate::pc::Kondisi::default());
        assert!(p.suasana.contains(&Suasana::Panas));
        p.coba(Coba::Suasana(Suasana::Panas));
        assert!(p.suasana.is_empty());
    }
}
