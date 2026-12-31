//! Menyembunyikan pet atas permintaan pengguna, dan memunculkannya lagi. Juga memicu reaksi untuk
//! dicoba.

use std::time::Duration;

use super::{Keadaan, Pet, SELAMANYA, Suasana, bermain::MUNCUL_DI_BAR, pasangan};
use crate::{aplikasi::Kegiatan, warna::Warna};

/// Sedekat ini dari lantai, pet boleh langsung menghilang.
const DEKAT_LANTAI: f64 = 12.0;

/// Reaksi yang bisa dipicu untuk dicoba. Suasana menyala sampai dipicu sekali lagi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Coba {
    Ganggu,
    Main,
    Suasana(Suasana),
}

impl Coba {
    pub fn baca(nama: &str) -> Option<Self> {
        Some(match nama {
            "ganggu" => Self::Ganggu,
            "main" => Self::Main,
            "panas" => Self::Suasana(Suasana::Panas),
            "kenyang" => Self::Suasana(Suasana::Kenyang),
            "musik" => Self::Suasana(Suasana::Musik),
            "koding" => Self::Suasana(Suasana::Kerja(Kegiatan::Koding)),
            "gambar" => Self::Suasana(Suasana::Kerja(Kegiatan::Menggambar)),
            "game" => Self::Suasana(Suasana::Kerja(Kegiatan::Bermain)),
            "baca" => Self::Suasana(Suasana::Kerja(Kegiatan::Membaca)),
            "malam" => Self::Suasana(Suasana::Larut),
            "pesta" => Self::Suasana(Suasana::Pesta),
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
        if self.bertumpu() {
            self.lepas_pijakan(0.0);
        }
        let menapak = self.naik < DEKAT_LANTAI && self.turun == 0.0;
        let sibuk = matches!(
            self.keadaan,
            Keadaan::Diseret(_) | Keadaan::Jatuh(_) | Keadaan::Masuk(_) | Keadaan::Keluar(_)
        );
        if menapak && !sibuk {
            self.menghilang();
        }
    }

    pub(super) fn menghilang(&mut self) {
        self.rencana = None;
        self.pindah = None;
        self.tetap_di_belakang = false;
        self.naik = 0.0;
        let nama = self.pilih(MUNCUL_DI_BAR);
        // Menghilang di lapisan yang sekarang.
        let ke_depan = !self.di_depan();
        self.masuk(nama, ke_depan);
    }

    pub fn munculkan(&mut self) {
        self.sembunyi = false;
        if self.keadaan == Keadaan::Sembunyi {
            self.turun = 0.0;
            self.ke_depan = false;
            let nama = pasangan(self.pilih(MUNCUL_DI_BAR));
            self.ganti(Keadaan::Keluar(nama), self.lama_utuh(nama, 0));
        }
    }

    /// Ganti warna bulu. Terjadi di balik pintu, portal, atau asap, supaya tidak tiba-tiba.
    pub fn ganti_warna(&mut self, warna: Warna) {
        self.warna_baru = Some(warna);
        if self.keadaan == Keadaan::Sembunyi {
            self.pakai_warna_baru();
        } else if self.bisa_bereaksi() {
            self.berganti_warna();
        }
    }

    pub(super) fn berganti_warna(&mut self) {
        self.rencana = None;
        let nama = self.pilih(MUNCUL_DI_BAR);
        self.masuk(nama, true);
        self.tetap_di_belakang = true;
    }

    pub(super) fn pakai_warna_baru(&mut self) {
        if let Some(w) = self.warna_baru.take() {
            self.karakter.warnai(w);
        }
    }

    /// Picu sebuah reaksi sekarang juga, bila pet sedang santai.
    pub fn coba(&mut self, apa: Coba) {
        match apa {
            Coba::Suasana(s) => {
                let aktif = !self.dipaksa.contains(&s);
                if aktif {
                    self.dipaksa.push(s);
                } else {
                    self.dipaksa.retain(|d| *d != s);
                }
                self.atur_suasana(s, aktif);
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
            Coba::Ganggu | Coba::Main => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pet::POTONGAN, sprite::Karakter};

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
            p.pengguna_kembali();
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
