//! Mengganggu pengguna yang sedang bekerja: datang ke depan jendela di dekat kursor, mencari
//! perhatian, lalu pulang.
//!
//! Hanya tampilannya yang mengganggu. Kursor, fokus, dan klik pengguna tidak disentuh.

use std::{f64::consts::TAU, time::Duration};

use super::{Keadaan, Laporan, Pet, SELAMANYA, bermain::Rencana, suasana::gerak};
use crate::sprite::Frame;

const LOMPAT: &str = "ganggu-heboh";
const LEDEK: &str = "ganggu-ledek";
const TEMPEL: &str = "ganggu-tempel";
pub(super) const SAAT_MENGGANGGU: &[&str] = &["ganggu-ketuk", TEMPEL, LOMPAT, LEDEK];
pub(super) const SAAT_DITANGGAPI: &[&str] = &["tertawa", "cinta-malu", "sapa-lambai"];
pub(super) const SAAT_DICUEKIN: &[&str] = &["kesal-buang-muka", "kesal-hentak", "tutup-lesu"];

/// Lama satu lompatan, sama dengan setengah putaran gambar `ganggu-heboh`.
const LAMA_LOMPAT: f64 = 0.42;
const TINGGI_LOMPAT: f64 = 9.0;
/// Jarak terjauh dari kursor saat datang, dalam piksel sprite.
const SEKITAR_KURSOR: u64 = 40;
/// Kursor sedekat ini dari tepi pet dianggap menanggapi.
const JARAK_TANGGAP: f64 = 4.0;

const LAMA_MENGHITUNG: Duration = Duration::from_secs(20);

impl Pet {
    pub fn atur_jeda_ganggu(&mut self, jeda: Duration) {
        self.jeda_ganggu = jeda;
        self.menuju_ganggu = self.acak.sekitar(jeda);
    }

    /// Apakah pet sedang menunggu ditanggapi.
    pub fn mengganggu(&self) -> bool {
        matches!(self.keadaan, Keadaan::Mengganggu(_))
            && !self.ditanggapi
            && self.melapor != Some(Laporan::HitungMundur)
    }

    /// Letak kursor selama pet mengganggu, dari kiri layar dan dari lantai.
    pub fn kursor_mendekat(&mut self, x: f64, naik: f64) {
        let dekat = |v: f64, awal: f64, sisi: u32| {
            (awal - JARAK_TANGGAP..=awal + f64::from(sisi) + JARAK_TANGGAP).contains(&v)
        };
        if self.mengganggu()
            && dekat(x, self.x, self.karakter.lebar)
            && dekat(naik, self.naik, self.karakter.tinggi)
        {
            self.ditanggapi = true;
            self.sisa_main = 0;
            self.kenyal.laju += 2.5;
        }
    }

    /// Mulai mengganggu bila sudah waktunya dan pengguna sedang memakai PC.
    pub(super) fn coba_mengganggu(&mut self) -> bool {
        if self.jeda_ganggu.is_zero()
            || !self.menuju_ganggu.is_zero()
            || self.pengguna_pergi
            || self.dunia.layar_penuh
            || !self.bisa_berpindah()
            || !SAAT_MENGGANGGU.iter().any(|n| self.karakter.punya(n))
        {
            return false;
        }
        self.menuju_ganggu = self.acak.sekitar(self.jeda_ganggu);
        let tujuan = self.tempat_dekat_kursor();
        self.berangkat(Rencana::Ganggu, tujuan);
        true
    }

    /// Letak di sekitar kursor, atau di mana saja bila kursornya tidak diketahui.
    pub(super) fn tempat_dekat_kursor(&mut self) -> f64 {
        let tujuan = match self.kursor.map(|k| k.x) {
            Some(x) => {
                let geser = self.acak.antara(0, SEKITAR_KURSOR * 2) as f64 - SEKITAR_KURSOR as f64;
                x - f64::from(self.karakter.lebar) / 2.0 + geser
            }
            None => self.acak.antara(0, self.batas as u64) as f64,
        };
        tujuan.clamp(0.0, self.batas)
    }

    /// Pet sudah muncul di depan jendela.
    pub(super) fn mulai_mengganggu(&mut self, melapor: Option<Laporan>) {
        // Kabar lebih penting daripada mengganggu.
        let mut melapor = melapor.or_else(|| {
            let ada = !self.laporan.is_empty();
            ada.then(|| self.laporan.remove(0))
        });
        let terlambat = self.waktu_setempat.hitung_mundur.is_none();
        if melapor == Some(Laporan::HitungMundur) && terlambat {
            // Tahunnya sudah berganti selagi pet menuju ke sini; langsung berpesta.
            self.batal_lapor(Laporan::TahunBaru);
            melapor = Some(Laporan::TahunBaru);
        }
        self.melapor = melapor;
        self.ditanggapi = false;
        self.sisa_main = match melapor {
            Some(l) => l.babak(),
            None => 1 + self.acak.antara(0, 1) as u32,
        };
        self.ganggu_lagi();
    }

    pub(super) fn ganggu_lagi(&mut self) {
        let nama = self.pilih(self.melapor.map_or(SAAT_MENGGANGGU, Laporan::animasi));
        let lama = if self.melapor == Some(Laporan::HitungMundur) {
            // Berakhir saat tahunnya berganti; ini hanya jaga-jaga.
            self.keadaan = Keadaan::Mengganggu(nama);
            self.layar_info.clear();
            self.layar_info
                .extend(self.karakter.animasi(nama).iter().map(|f| Frame {
                    piksel: f.piksel.clone(),
                    durasi: f.durasi,
                }));
            self.gambar_hitungan();
            LAMA_MENGHITUNG
        } else {
            self.lama_utuh(nama, 2_000)
        };
        self.ganti(Keadaan::Mengganggu(nama), lama);
        self.kenyal.laju = -2.5;
    }

    /// Satu babak mengganggu selesai.
    pub(super) fn lanjut_mengganggu(&mut self) {
        match self.keadaan {
            Keadaan::Mengganggu(_) => {
                self.naik = 0.0;
                if self.sisa_main > 0 {
                    self.sisa_main -= 1;
                    self.ganggu_lagi();
                    return;
                }
                if !self.laporan.is_empty() && !self.dunia.layar_penuh {
                    // Masih ada kabar lain; sampaikan sekalian, tidak perlu pulang dulu.
                    let l = self.laporan.remove(0);
                    self.mulai_mengganggu(Some(l));
                    return;
                }
                if self.melapor.is_some() && !self.ditanggapi {
                    // Kabarnya sudah disampaikan; tidak perlu kesal.
                    self.menunggu_putusan = true;
                    self.sisa = SELAMANYA;
                    return;
                }
                let nama = self.pilih(if self.ditanggapi {
                    SAAT_DITANGGAPI
                } else {
                    SAAT_DICUEKIN
                });
                self.ganti(Keadaan::SelesaiGanggu(nama), self.lama_utuh(nama, 1_400));
                self.kenyal.laju = -2.5;
            }
            _ => {
                self.menunggu_putusan = true;
                self.sisa = SELAMANYA;
            }
        }
    }

    pub(super) fn lompatan_ganggu(&self, nama: &str) -> f64 {
        if nama != LOMPAT {
            return 0.0;
        }
        let t = (self.lama / LAMA_LOMPAT).fract();
        TINGGI_LOMPAT * 4.0 * t * (1.0 - t)
    }

    pub(super) fn regang_ganggu(&self, nama: &str) -> f64 {
        let ayun = |periode: f64| (self.lama / periode * TAU).cos();
        match nama {
            // Gepeng saat menapak, memanjang saat di udara.
            LOMPAT => -0.07 * ayun(LAMA_LOMPAT),
            // Menekan mukanya ke layar, makin gepeng lalu mengendur.
            TEMPEL => -0.05 * (1.0 - ayun(1.92)),
            _ => gerak(nama, self.lama).map_or(-0.015 * (1.0 - ayun(1.2)), |g| g.0),
        }
    }

    pub(super) fn condong_ganggu(&self, nama: &str) -> f64 {
        if nama == LEDEK {
            (self.lama / 0.6 * TAU).sin() * 3.0
        } else {
            gerak(nama, self.lama).map_or(0.0, |g| g.1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dunia::Dunia, pet::POTONGAN, sprite::Karakter};

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 5);
        p.atur_batas(429.0, 238.0);
        p.atur_jeda_ganggu(Duration::from_secs(20));
        p
    }

    fn sampai(p: &mut Pet, selesai: impl Fn(&Pet) -> bool) {
        let mulai = p.waktu;
        while !selesai(p) {
            let (depan, naik) = (p.di_depan(), p.naik());
            p.maju(POTONGAN);
            if p.perlu_tahu_tertutup() {
                p.beri_tahu_tertutup(true);
            }
            if p.di_depan() {
                assert!(!p.bisa_disentuh(), "klik tetap tembus");
            }
            if !depan && p.di_depan() {
                let isi = p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count();
                assert!(isi < 40, "pindah lapisan saat terlihat");
            }
            if matches!(p.keadaan, Keadaan::Mengganggu(_)) {
                assert!((p.naik() - naik).abs() < 1.0, "lompatannya halus");
            }
            assert!(p.waktu - mulai < Duration::from_secs(120), "macet");
        }
    }

    #[test]
    fn datang_ke_dekat_kursor_lalu_pulang() {
        for tanggap in [false, true] {
            let mut p = pet();
            let mut terlihat = std::collections::HashSet::new();
            for _ in 0..15 {
                p.catat_kursor(200.0, 150.0);
                sampai(&mut p, |p| p.mengganggu());
                assert!((p.x() + 16.0 - 200.0).abs() <= SEKITAR_KURSOR as f64);
                let mulai = p.waktu;
                if let Keadaan::Mengganggu(n) = p.keadaan {
                    terlihat.insert(n);
                }
                p.kursor_mendekat(p.x() + 100.0, 10.0);
                assert!(p.mengganggu(), "kursornya masih jauh");
                if tanggap {
                    p.kursor_mendekat(p.x() + 10.0, 10.0);
                }
                sampai(&mut p, |p| matches!(p.keadaan, Keadaan::SelesaiGanggu(_)));
                let Keadaan::SelesaiGanggu(n) = p.keadaan else {
                    unreachable!()
                };
                assert_eq!(SAAT_DITANGGAPI.contains(&n), tanggap, "{n}");
                assert_eq!(p.naik(), 0.0);
                sampai(&mut p, |p| p.keadaan == Keadaan::Diam);
                // Terpanjang: tiga babak, kesal, lalu pulang dengan roket; sekitar 18 detik.
                assert!(p.waktu - mulai < Duration::from_secs(20), "terlalu lama");
            }
            assert_eq!(terlihat.len(), SAAT_MENGGANGGU.len());
        }
    }

    #[test]
    fn tidak_mengganggu_saat_pergi_layar_penuh_atau_dimatikan() {
        let mut penuh = pet();
        penuh.perbarui_dunia(Dunia {
            layar_penuh: true,
            ..Dunia::default()
        });
        let mut pergi = pet();
        pergi.pengguna_pergi();
        let mut mati = pet();
        mati.atur_jeda_ganggu(Duration::ZERO);
        for p in [&mut penuh, &mut pergi, &mut mati] {
            for _ in 0..15_000 {
                p.maju(POTONGAN);
                assert!(!p.di_depan());
            }
        }
    }
}
