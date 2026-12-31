//! Bermain dengan bar dan jendela, dan bereaksi saat jendela dibuka atau ditutup.
//!
//! Semuanya terjadi di depan jendela. Pet datang dan pulang dengan cara pindah lapisan yang biasa.

use std::time::Duration;

use super::{
    Gerak, Keadaan, LAJU_BENTUR_KERAS, LAJU_JALAN, LAMA_MERUNDUK, Laporan, Pegas, Pet, SAAT_JATUH,
    SELAMANYA,
};
use crate::dunia::Dunia;

pub(super) const MUNCUL_DI_BAR: &[&str] = &["pintu-masuk", "portal-masuk", "asap-masuk"];
pub(super) const MAIN_BAR: &[&str] = &["bar-dorong", "bar-sandar", "bar-ketuk", "bar-panjat"];
pub(super) const DI_ATAS_BAR: &[&str] = &["bar-gelantung", "bar-lambai", "bar-ngintip"];
pub(super) const TURUN_DARI_BAR: &[&str] = &["bar-merosot", "jatuh-terbang", "jatuh-panik"];
pub(super) const GANTUNG: &[&str] = &[
    "gantung-ayun",
    "gantung-lepas-satu",
    "gantung-lihat-bawah",
    "gantung-santai",
    "gantung-kelelawar",
];
pub(super) const DUDUK: &[&str] = &["duduk-ayun", "duduk-lambai", "duduk-ngemil"];
/// Berdiri dari duduk, berjalan di tepi atas jendela, lalu sampai di ujungnya.
pub(super) const BERDIRI: &[&str] = &["bangun-regang", "kerja-siap", "berbinar"];
pub(super) const JALAN_DI_TEPI: &[&str] = &["tepi-seimbang", "tepi-santai", "tepi-tegang"];
pub(super) const DI_UJUNG: &[&str] = &["tepi-intip", "tepi-goyah", "tepi-pandang"];
/// Dijatuhkan pengguna ke atas jendela.
pub(super) const MENDARAT_DI_TEPI: &[&str] = &["darat-gaya", "darat-gepeng", "tepi-goyah"];
pub(super) const SAAT_DIBUKA: &[&str] = &["buka-terlonjak", "buka-tepuk", "buka-selidik"];
pub(super) const SAAT_DITUTUP: &[&str] = &["tutup-dadah", "tutup-cari", "tutup-lesu"];

const LAJU_PANJAT: f64 = 34.0;
const LAJU_MEROSOT: f64 = 150.0;
const LAMA_TURUN: f64 = 0.75;
/// Baris sprite yang menempel di tepi jendela, dari atas: tangan saat bergantung, pantat saat duduk.
const BARIS_TANGAN: f64 = 2.0;
const BARIS_DUDUK: f64 = 27.0;
const BARIS_KAKI: f64 = 31.0;
/// Laju tubuh naik saat berdiri dan turun saat duduk, dalam piksel sprite per detik.
const LAJU_BERDIRI: f64 = 26.0;
const JARAK_TEPI_MIN: f64 = 16.0;
const JARAK_TEPI_MAKS: f64 = 140.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Rencana {
    Bar { kanan: bool },
    Jendela(u64),
    Ganggu,
    Lapor(Laporan),
}

/// Jendela tempat pet bertumpu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pijakan {
    id: u64,
    gantung: bool,
    /// Letak pet dari kiri jendela.
    geser: f64,
    /// Baris sprite yang menempel di tepi. Bergeser halus antara duduk dan berdiri.
    baris: f64,
    /// Ditaruh pengguna, bukan naik sendiri.
    pub(super) ditaruh: bool,
}

impl Pet {
    /// Keadaan jendela dan bar berubah.
    pub fn perbarui_dunia(&mut self, dunia: Dunia) {
        self.dunia = dunia;
        let Some(p) = self.pijakan else {
            return;
        };
        match self.dunia.cari(p.id).copied() {
            Some(j) => {
                let mut p = p;
                if !p.gantung {
                    // Jendelanya bisa menyempit.
                    let ruang = (j.lebar - f64::from(self.karakter.lebar)).max(0.0);
                    p.geser = p.geser.clamp(0.0, ruang);
                    if let Keadaan::JalanDiTepi { tujuan, .. } = &mut self.keadaan {
                        *tujuan = tujuan.clamp(0.0, ruang);
                    }
                }
                self.pijakan = Some(p);
                // Jendelanya digeser: ikut terbawa.
                self.x = (j.kiri + p.geser).clamp(0.0, self.batas);
                if self.di_tepi() {
                    self.naik = self.tinggi_pijakan(j.atas, p.baris);
                }
            }
            None => self.lepas_pijakan(0.0),
        }
    }

    /// Apakah pet bertumpu di jendela, sehingga letaknya perlu diikuti terus.
    pub fn bertumpu(&self) -> bool {
        self.pijakan.is_some()
    }

    /// Pet mungkin segera bertumpu di jendela, jadi letak jendelanya harus yang terbaru.
    pub fn bisa_mendarat(&self) -> bool {
        matches!(self.keadaan, Keadaan::Diseret(_) | Keadaan::Jatuh(_))
    }

    pub fn jendela_dibuka(&mut self) {
        self.bereaksi_pada_jendela(SAAT_DIBUKA);
    }

    pub fn jendela_ditutup(&mut self) {
        self.bereaksi_pada_jendela(SAAT_DITUTUP);
    }

    fn bereaksi_pada_jendela(&mut self, pilihan: &[&'static str]) {
        let santai = matches!(
            self.keadaan,
            Keadaan::Diam | Keadaan::Ekspresi(_) | Keadaan::Jalan { .. }
        );
        let sibuk = self.makan.is_some() || self.tingkat_klik.is_some() || self.digulir_terus;
        if santai && !sibuk && !self.tertutup_di_sini() {
            self.bereaksi(pilihan, 0);
        }
    }

    pub(super) fn tertutup_di_sini(&self) -> bool {
        let sisi = (
            f64::from(self.karakter.lebar),
            f64::from(self.karakter.tinggi),
        );
        self.dunia.menutupi(self.x, self.naik, sisi)
    }

    /// Mulai bermain bila sudah waktunya dan ada yang bisa dimainkan.
    pub(super) fn coba_bermain(&mut self) -> bool {
        if self.jeda_main.is_zero() || !self.menuju_main.is_zero() || self.dunia.layar_penuh {
            return false;
        }
        self.menuju_main = self.acak.sekitar(self.jeda_main);
        let lebar = f64::from(self.karakter.lebar);
        let mut pilihan = Vec::new();
        if self.dunia.bar_kiri {
            pilihan.push(Rencana::Bar { kanan: false });
        }
        if self.dunia.bar_kanan {
            pilihan.push(Rencana::Bar { kanan: true });
        }
        let cukup = |j: &&crate::dunia::Jendela| {
            j.lebar >= lebar * 1.5 && j.atas - j.bawah >= lebar && j.atas > lebar * 1.5
        };
        pilihan.extend(
            self.dunia
                .jendela
                .iter()
                .filter(cukup)
                .map(|j| Rencana::Jendela(j.id)),
        );
        // Jangan memainkan hal yang sama dua kali berturut-turut bila ada yang lain.
        if pilihan.len() > 1 {
            pilihan.retain(|r| Some(*r) != self.rencana_terakhir);
        }
        if pilihan.is_empty() {
            return false;
        }
        let rencana = pilihan[self.acak.antara(0, pilihan.len() as u64 - 1) as usize];
        self.rencana_terakhir = Some(rencana);
        let tujuan = match rencana {
            Rencana::Bar { kanan: false } => 0.0,
            Rencana::Bar { kanan: true } => self.batas,
            Rencana::Ganggu | Rencana::Lapor(_) => return false,
            Rencana::Jendela(id) => {
                let Some(j) = self.dunia.cari(id).copied() else {
                    return false;
                };
                let ruang = (j.lebar - lebar).max(0.0) as u64;
                (j.kiri + self.acak.antara(0, ruang) as f64).clamp(0.0, self.batas)
            }
        };
        self.berangkat(rencana, tujuan);
        true
    }

    /// Berjalan ke tempat rencana itu dilakukan.
    pub(super) fn berangkat(&mut self, rencana: Rencana, tujuan: f64) {
        if (tujuan - self.x).abs() > 1.0 {
            self.jalan_ke(tujuan);
            self.rencana = Some(rencana);
        } else {
            self.x = tujuan;
            self.rencana = Some(rencana);
            self.tiba_di_tempat_main();
        }
    }

    /// Sudah sampai di bawah tempat bermain; sekarang pindah ke depan.
    pub(super) fn tiba_di_tempat_main(&mut self) {
        match self.rencana {
            Some(Rencana::Bar { .. }) if self.tertutup_di_sini() => {
                let nama = self.pilih(MUNCUL_DI_BAR);
                self.masuk(nama, true);
            }
            Some(Rencana::Bar { .. }) => self.mulai_bermain(),
            // Selalu datang dengan animasi: di luar Hyprland tidak diketahui apakah ia tertutup.
            Some(Rencana::Ganggu | Rencana::Lapor(_)) => {
                let nama = self.pilih(MUNCUL_DI_BAR);
                self.masuk(nama, true);
            }
            Some(Rencana::Jendela(_)) => {
                self.ganti(Keadaan::Merunduk("payung"), LAMA_MERUNDUK);
            }
            None => self.diam(),
        }
    }

    /// Pet sudah di depan dan siap bermain.
    pub(super) fn mulai_bermain(&mut self) {
        match self.rencana.take() {
            Some(Rencana::Bar { kanan }) => {
                self.dinding_kanan = kanan;
                self.ganti(
                    Keadaan::MainBar("bar-dekati"),
                    self.lama_utuh("bar-dekati", 0),
                );
            }
            Some(Rencana::Jendela(id)) => self.turun_ke_jendela(id),
            Some(Rencana::Ganggu) => self.mulai_mengganggu(None),
            Some(Rencana::Lapor(l)) => self.mulai_mengganggu(Some(l)),
            None => self.tampil(),
        }
    }

    fn turun_ke_jendela(&mut self, id: u64) {
        self.naik = self.di_luar_layar();
        let Some(j) = self.dunia.cari(id).copied() else {
            // Jendelanya keburu hilang.
            self.ganti(Keadaan::Payung, SELAMANYA);
            return;
        };
        let puncak = self.langit + f64::from(self.karakter.tinggi);
        let gantung = j.atas + BARIS_DUDUK > puncak;
        self.pijakan = Some(Pijakan {
            id,
            gantung,
            geser: self.x - j.kiri,
            baris: if gantung { BARIS_TANGAN } else { BARIS_DUDUK },
            ditaruh: false,
        });
        self.condong = Pegas::default();
        self.ganti(Keadaan::TurunKeTepi, Duration::from_secs_f64(LAMA_TURUN));
    }

    /// Sedang bertumpu di tepi jendela, bukan sedang menuju ke sana.
    fn di_tepi(&self) -> bool {
        matches!(
            self.keadaan,
            Keadaan::Bertengger(_) | Keadaan::DiTepi(_) | Keadaan::JalanDiTepi { .. }
        )
    }

    /// Gerak yang berlangsung terus selama pet berada di tepi jendela.
    pub(super) fn bergeser_di_tepi(&mut self, detik: f64) {
        let Some(mut p) = self.pijakan else {
            return;
        };
        let Some(j) = self.dunia.cari(p.id).copied() else {
            return;
        };
        if !p.gantung {
            let duduk = matches!(self.keadaan, Keadaan::Bertengger(_));
            let tujuan = if duduk { BARIS_DUDUK } else { BARIS_KAKI };
            let langkah = LAJU_BERDIRI * detik;
            p.baris += (tujuan - p.baris).clamp(-langkah, langkah);
        }
        let mut sampai = false;
        if let Keadaan::JalanDiTepi { tujuan, .. } = self.keadaan {
            let langkah = LAJU_JALAN * detik;
            let sisa = tujuan - p.geser;
            sampai = sisa.abs() <= langkah;
            p.geser += sisa.clamp(-langkah, langkah);
            self.x = (j.kiri + p.geser).clamp(0.0, self.batas);
        }
        self.pijakan = Some(p);
        self.naik = self.tinggi_pijakan(j.atas, p.baris);
        if sampai {
            let nama = self.pilih(DI_UJUNG);
            self.ganti(Keadaan::DiTepi(nama), self.lama_utuh(nama, 1_200));
            self.kenyal.laju = -1.8;
        }
    }

    /// Saat jatuh melewati tepi atas sebuah jendela, berhenti di sana. `sebelum` adalah ketinggian
    /// pet satu langkah yang lalu.
    pub(super) fn mendarat_di_jendela(&mut self, sebelum: f64) -> bool {
        if self.dunia.layar_penuh || self.gerak.vy >= 0.0 {
            return false;
        }
        let kaki = f64::from(self.karakter.tinggi) - BARIS_KAKI;
        let lebar = f64::from(self.karakter.lebar);
        let kena = |j: &&crate::dunia::Jendela| {
            let dilewati = sebelum + kaki >= j.atas && self.naik + kaki <= j.atas;
            let di_atasnya = self.x >= j.kiri && self.x + lebar <= j.kiri + j.lebar;
            // Jendela yang menempel di lantai atau di langit tidak menyisakan tempat.
            dilewati && di_atasnya && j.atas > lebar && j.atas - kaki <= self.langit
        };
        let tertinggi =
            |a: &&crate::dunia::Jendela, b: &&crate::dunia::Jendela| a.atas.total_cmp(&b.atas);
        let Some(j) = self
            .dunia
            .jendela
            .iter()
            .filter(kena)
            .max_by(tertinggi)
            .copied()
        else {
            return false;
        };
        let bentur = self.gerak.vy;
        self.pijakan = Some(Pijakan {
            id: j.id,
            gantung: false,
            geser: self.x - j.kiri,
            baris: BARIS_KAKI,
            ditaruh: true,
        });
        self.naik = j.atas - kaki;
        self.condong = Pegas::default();
        // Pengguna sengaja menaruhnya di sini, jadi betah lebih lama.
        self.sisa_main = 4 + self.acak.antara(0, 4) as u32;
        let nama = self.pilih(MENDARAT_DI_TEPI);
        self.ganti(Keadaan::DiTepi(nama), self.lama_utuh(nama, 700));
        self.kenyal.laju = (bentur / LAJU_BENTUR_KERAS).max(-1.0) * 6.0;
        true
    }

    /// Apakah di atas jendela ini ada ruang untuk berdiri, bukan hanya duduk atau bergantung.
    fn muat_berdiri(&self) -> bool {
        let tinggi = f64::from(self.karakter.tinggi);
        let jendela = self.pijakan.filter(|p| !p.gantung);
        jendela
            .and_then(|p| self.dunia.cari(p.id))
            .is_some_and(|j| j.atas - tinggi + BARIS_KAKI <= self.langit)
    }

    /// Berjalan ke arah yang ruangnya lebih lapang. `false` bila jendelanya terlalu sempit.
    fn jalan_di_tepi(&mut self) -> bool {
        let Some(p) = self.pijakan else {
            return false;
        };
        let Some(j) = self.dunia.cari(p.id).copied() else {
            return false;
        };
        // Jendela bisa sebagian di luar layar.
        let kiri = (-j.kiri).max(0.0);
        let kanan = (j.lebar - f64::from(self.karakter.lebar)).min(self.batas - j.kiri);
        let ke_kiri = p.geser - kiri > kanan - p.geser;
        let jarak = if ke_kiri {
            p.geser - kiri
        } else {
            kanan - p.geser
        };
        if jarak < JARAK_TEPI_MIN {
            return false;
        }
        let jarak = jarak.min(JARAK_TEPI_MAKS);
        self.hadap_kiri = ke_kiri;
        let nama = self.pilih(JALAN_DI_TEPI);
        let tujuan = p.geser + if ke_kiri { -jarak } else { jarak };
        self.ganti(Keadaan::JalanDiTepi { nama, tujuan }, SELAMANYA);
        true
    }

    fn tinggi_pijakan(&self, tepi: f64, baris: f64) -> f64 {
        (tepi - f64::from(self.karakter.tinggi) + baris).clamp(0.0, self.langit)
    }

    pub(super) fn bergantung(&self) -> bool {
        self.pijakan.is_some_and(|p| p.gantung)
    }

    /// Gerak yang berlangsung terus selama bermain.
    pub(super) fn bergeser_bermain(&mut self, detik: f64) {
        match self.keadaan {
            Keadaan::Memanjat { tujuan } => {
                // Naik per tarikan tangan, bukan dengan laju tetap.
                let tarikan = 1.0 + 0.8 * (self.lama * std::f64::consts::TAU / 0.3).sin();
                self.naik += LAJU_PANJAT * tarikan * detik;
                if self.naik >= tujuan {
                    self.sisa_main = 1 + self.acak.antara(0, 1) as u32;
                    self.di_atas_bar();
                }
            }
            Keadaan::Merosot => {
                self.naik -= (self.lama * 260.0).min(LAJU_MEROSOT) * detik;
                if self.naik <= 0.0 {
                    self.naik = 0.0;
                    self.ganti(
                        Keadaan::MainBar("bar-sandar"),
                        self.lama_utuh("bar-sandar", 0),
                    );
                    self.kenyal.laju = -4.0;
                    self.sisa_main = 0;
                }
            }
            Keadaan::TurunKeTepi => {
                let pijakan = self.pijakan;
                if let Some((p, j)) = pijakan.and_then(|p| Some((p, *self.dunia.cari(p.id)?))) {
                    let tujuan = self.tinggi_pijakan(j.atas, p.baris);
                    let t = (self.lama / LAMA_TURUN).min(1.0);
                    self.naik = tujuan + (self.di_luar_layar() - tujuan) * (1.0 - t).powi(3);
                }
            }
            _ => {}
        }
    }

    /// Sebuah babak bermain selesai.
    pub(super) fn lanjut_bermain(&mut self) {
        match self.keadaan {
            Keadaan::MainBar("bar-dekati") => {
                let nama = self.pilih(MAIN_BAR);
                if nama == "bar-panjat" {
                    let atas = (self.langit * 0.75).max(1.0);
                    let tujuan = self.acak.antara((atas * 0.4) as u64, atas as u64) as f64;
                    self.ganti(Keadaan::Memanjat { tujuan }, SELAMANYA);
                } else {
                    self.sisa_main = 1;
                    self.ganti(Keadaan::MainBar(nama), self.lama_utuh(nama, 2_200));
                }
            }
            Keadaan::MainBar(_) if self.sisa_main > 0 => {
                self.sisa_main -= 1;
                let nama = self.pilih(&MAIN_BAR[..3]);
                self.ganti(Keadaan::MainBar(nama), self.lama_utuh(nama, 1_600));
            }
            // Selesai di lantai: pulang, dengan animasi bila tertutup jendela.
            Keadaan::MainBar(_) => {
                self.menunggu_putusan = true;
                self.sisa = SELAMANYA;
            }
            Keadaan::DiAtasBar(_) if self.sisa_main > 0 => {
                self.sisa_main -= 1;
                self.di_atas_bar();
            }
            Keadaan::DiAtasBar(_) => {
                let nama = self.pilih(TURUN_DARI_BAR);
                if nama == "bar-merosot" {
                    self.ganti(Keadaan::Merosot, SELAMANYA);
                } else {
                    let arah = if self.dinding_kanan { -1.0 } else { 1.0 };
                    self.lompat(nama, 190.0 * arah, 150.0);
                }
            }
            Keadaan::TurunKeTepi => {
                self.sisa_main = 1 + self.acak.antara(0, 1) as u32;
                self.kenyal.laju = if self.bergantung() { 4.0 } else { -4.0 };
                self.condong.laju = 40.0;
                self.bertengger();
            }
            Keadaan::Bertengger(_) if self.sisa_main > 0 => {
                self.sisa_main -= 1;
                if !self.muat_berdiri() || self.acak.antara(0, 99) < 35 {
                    self.bertengger();
                } else {
                    let nama = self.pilih(BERDIRI);
                    self.ganti(Keadaan::DiTepi(nama), self.lama_utuh(nama, 0));
                }
            }
            Keadaan::DiTepi(nama) if BERDIRI.contains(&nama) => {
                if !self.jalan_di_tepi() {
                    self.bertengger();
                }
            }
            // Yang ditaruh pengguna tidak lekas jatuh.
            Keadaan::DiTepi(_) if self.sisa_main > 0 && self.pijakan.is_some_and(|p| p.ditaruh) => {
                self.bertengger();
            }
            // Dari ujung: duduk lagi, atau terpeleset ke arah jalannya.
            Keadaan::DiTepi(_) if self.acak.antara(0, 99) < 50 => self.bertengger(),
            Keadaan::DiTepi(_) => {
                let arah = if self.hadap_kiri { -1.0 } else { 1.0 };
                self.lepas_pijakan(70.0 * arah);
            }
            Keadaan::Bertengger(_) => {
                let vx = self.acak.antara(0, 160) as f64 - 80.0;
                self.lepas_pijakan(vx);
            }
            _ => {}
        }
    }

    fn di_atas_bar(&mut self) {
        let nama = self.pilih(DI_ATAS_BAR);
        self.ganti(Keadaan::DiAtasBar(nama), self.lama_utuh(nama, 2_000));
    }

    fn bertengger(&mut self) {
        let nama = self.pilih(if self.bergantung() { GANTUNG } else { DUDUK });
        self.ganti(Keadaan::Bertengger(nama), self.lama_utuh(nama, 2_200));
    }

    pub(super) fn lepas_pijakan(&mut self, vx: f64) {
        self.pijakan = None;
        let nama = self.pilih(SAAT_JATUH);
        self.lompat(nama, vx, 0.0);
    }

    pub(super) fn lompat(&mut self, nama: &'static str, vx: f64, vy: f64) {
        self.condong = Pegas::default();
        self.gerak = Gerak {
            vx,
            vy,
            puncak: self.naik,
            ..Gerak::default()
        };
        self.ganti(Keadaan::Jatuh(nama), SELAMANYA);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dunia::Jendela, pet::POTONGAN, sprite::Karakter};

    const LANGIT: f64 = 238.0;

    fn jendela(id: u64, atas: f64) -> Jendela {
        Jendela {
            id,
            kiri: 4.0,
            lebar: 440.0,
            atas,
            bawah: 4.0,
        }
    }

    fn pet(dunia: Dunia) -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 11);
        p.atur_batas(429.0, LANGIT);
        p.atur_jeda_main(Duration::from_secs(20));
        p.perbarui_dunia(dunia);
        p
    }

    /// Jalankan sampai `selesai`, sambil memastikan pet tidak hilang keluar layar.
    fn sampai(p: &mut Pet, selesai: impl Fn(&Pet) -> bool) {
        let mulai = p.waktu;
        while !selesai(p) {
            p.maju(POTONGAN);
            if p.perlu_tahu_tertutup() {
                p.beri_tahu_tertutup(true);
            }
            assert!((0.0..=p.batas).contains(&p.x()));
            assert!(
                p.waktu - mulai < Duration::from_secs(400),
                "macet di {:?}",
                p.keadaan
            );
        }
    }

    #[test]
    fn bermain_dengan_bar_lalu_pulang() {
        for kanan in [false, true] {
            let mut p = pet(Dunia {
                jendela: vec![],
                bar_kiri: !kanan,
                bar_kanan: kanan,
                layar_penuh: false,
            });
            let (mut memanjat, mut di_lantai) = (false, false);
            for _ in 0..12 {
                sampai(&mut p, |p| {
                    matches!(p.keadaan, Keadaan::MainBar("bar-dekati"))
                });
                assert_eq!(p.x(), if kanan { p.batas } else { 0.0 });
                assert!(p.di_depan() && !p.bisa_disentuh(), "klik tetap tembus");
                assert_eq!(p.gambar().1, kanan, "menghadap ke bar");
                sampai(&mut p, |p| {
                    !matches!(p.keadaan, Keadaan::MainBar("bar-dekati"))
                });
                memanjat |= matches!(p.keadaan, Keadaan::Memanjat { .. });
                di_lantai |= matches!(p.keadaan, Keadaan::MainBar(_));
                sampai(&mut p, |p| p.keadaan == Keadaan::Diam);
                assert_eq!((p.naik(), p.di_depan()), (0.0, false));
            }
            assert!(memanjat && di_lantai);
        }
    }

    #[test]
    fn duduk_bila_ada_ruang_dan_bergantung_bila_mepet() {
        for (atas, gantung) in [(150.0, false), (LANGIT + 28.0, true)] {
            let mut p = pet(Dunia {
                jendela: vec![jendela(7, atas)],
                ..Dunia::default()
            });
            sampai(&mut p, |p| matches!(p.keadaan, Keadaan::Bertengger(_)));
            p.maju(POTONGAN);
            assert_eq!(p.bergantung(), gantung);
            let baris = if gantung { BARIS_TANGAN } else { BARIS_DUDUK };
            assert_eq!(p.naik() + 32.0 - baris, atas, "menempel di tepi atas");
            sampai(&mut p, |p| matches!(p.keadaan, Keadaan::Jatuh(_)));
            assert!(!p.bertumpu());
            sampai(&mut p, |p| p.keadaan == Keadaan::Diam);
        }
    }

    #[test]
    fn berjalan_di_tepi_atas_jendela() {
        let mut p = pet(Dunia {
            jendela: vec![jendela(7, 150.0)],
            ..Dunia::default()
        });
        let (mut kiri, mut kanan) = (false, false);
        for _ in 0..12 {
            sampai(&mut p, |p| matches!(p.keadaan, Keadaan::JalanDiTepi { .. }));
            p.maju(Duration::from_millis(400));
            while matches!(p.keadaan, Keadaan::JalanDiTepi { .. }) {
                let x = p.x();
                p.maju(POTONGAN);
                assert_eq!(p.naik() + 32.0 - BARIS_KAKI, 150.0, "kakinya di tepi");
                assert!((p.x() - x).abs() < 0.3, "tidak melompat");
                assert!(
                    (4.0..=4.0 + 440.0 - 32.0).contains(&p.x()),
                    "tetap di jendela"
                );
                assert!(p.di_depan() && !p.bisa_disentuh());
                kiri |= p.x() < x;
                kanan |= p.x() > x;
            }
            assert!(matches!(p.keadaan, Keadaan::DiTepi(n) if DI_UJUNG.contains(&n)));
        }
        assert!(kiri && kanan);
        sampai(&mut p, |p| matches!(p.keadaan, Keadaan::JalanDiTepi { .. }));
        p.perbarui_dunia(Dunia::default());
        assert!(matches!(p.keadaan, Keadaan::Jatuh(_)), "jendelanya ditutup");
    }

    #[test]
    fn dijatuhkan_ke_atas_jendela_lalu_bisa_diambil_lagi() {
        let taruh = |x: f64| {
            let mut p = pet(Dunia {
                jendela: vec![jendela(7, 120.0)],
                ..Dunia::default()
            });
            p.mulai_diseret((16.0, 2.0), (p.x() + 16.0, 30.0));
            for i in 0..80 {
                p.maju(POTONGAN);
                p.diseret_ke((x, 30.0 + f64::from(i) * 2.5));
            }
            p.maju(Duration::from_millis(300));
            p.dilepas();
            p
        };
        for _ in 0..40 {
            let mut p = taruh(200.0);
            p.acak.0 ^= p.waktu.as_nanos() as u64 * 31;
            sampai(&mut p, Pet::bertumpu);
            p.maju(Duration::from_secs(5));
            assert!(p.bertumpu(), "terlalu cepat jatuh");
        }
        let mut p = taruh(200.0);
        while matches!(p.keadaan, Keadaan::Jatuh(_)) {
            p.maju(POTONGAN);
        }
        assert!(matches!(p.keadaan, Keadaan::DiTepi(n) if MENDARAT_DI_TEPI.contains(&n)));
        assert_eq!(p.naik() + 32.0 - BARIS_KAKI, 120.0);
        assert!(p.bisa_disentuh(), "boleh diambil lagi");
        p.maju(Duration::from_secs(6));
        assert!(p.bertumpu(), "betah di sana");
        p.mulai_diseret((16.0, 2.0), (p.x() + 16.0, p.naik() + 30.0));
        assert!(matches!(p.keadaan, Keadaan::Diseret(_)) && !p.bertumpu());

        // Di luar jendela tetap jatuh ke lantai, begitu juga yang turun sendiri dari jendela.
        let mut p = taruh(460.0);
        p.perbarui_dunia(Dunia {
            jendela: vec![Jendela {
                lebar: 200.0,
                ..jendela(7, 120.0)
            }],
            ..Dunia::default()
        });
        sampai(&mut p, |p| matches!(p.keadaan, Keadaan::Mendarat(_)));
        assert_eq!(p.naik(), 0.0);
    }

    #[test]
    fn jendela_menyempit_saat_pet_berjalan_di_tepinya() {
        let mut p = pet(Dunia {
            jendela: vec![jendela(7, 150.0)],
            ..Dunia::default()
        });
        sampai(&mut p, |p| matches!(p.keadaan, Keadaan::JalanDiTepi { .. }));
        let mut sempit = jendela(7, 150.0);
        sempit.lebar = 60.0;
        let mulai = p.waktu;
        while matches!(p.keadaan, Keadaan::JalanDiTepi { .. }) {
            p.perbarui_dunia(Dunia {
                jendela: vec![sempit],
                ..Dunia::default()
            });
            p.maju(Duration::from_millis(150));
            assert!(
                p.waktu - mulai < Duration::from_secs(8),
                "tidak pernah sampai"
            );
        }
    }

    #[test]
    fn hanya_duduk_bila_ruangnya_tidak_cukup_untuk_berdiri() {
        let mut p = pet(Dunia {
            jendela: vec![jendela(7, LANGIT + 3.0)],
            ..Dunia::default()
        });
        for _ in 0..60_000 {
            p.maju(POTONGAN);
            p.beri_tahu_tertutup(true);
            assert!(!matches!(p.keadaan, Keadaan::DiTepi(_)));
        }
    }

    #[test]
    fn dilepas_dari_atas_layar_jatuh_tanpa_melompat() {
        for sembunyi in [false, true] {
            for ms in [0, 40, 100, 200, 350] {
                let mut p = pet(Dunia {
                    jendela: vec![jendela(7, 150.0)],
                    ..Dunia::default()
                });
                sampai(&mut p, |p| p.keadaan == Keadaan::TurunKeTepi);
                p.maju(Duration::from_millis(ms));
                if sembunyi {
                    p.sembunyikan();
                } else {
                    p.perbarui_dunia(Dunia::default());
                }
                while matches!(p.keadaan, Keadaan::Jatuh(_)) {
                    let naik = p.naik();
                    p.maju(POTONGAN);
                    assert!((p.naik() - naik).abs() < 9.5, "{ms} ms: melompat");
                }
            }
        }
    }

    #[test]
    fn jatuh_bila_jendela_hilang_dan_ikut_bila_digeser() {
        let mut p = pet(Dunia {
            jendela: vec![jendela(7, 150.0)],
            ..Dunia::default()
        });
        sampai(&mut p, |p| matches!(p.keadaan, Keadaan::Bertengger(_)));
        let (x, naik) = (p.x(), p.naik());
        let mut geser = jendela(7, 170.0);
        geser.kiri -= 3.0;
        p.perbarui_dunia(Dunia {
            jendela: vec![geser],
            ..Dunia::default()
        });
        assert_eq!((p.x(), p.naik()), ((x - 3.0).max(0.0), naik + 20.0));
        p.perbarui_dunia(Dunia::default());
        assert!(matches!(p.keadaan, Keadaan::Jatuh(_)));
        sampai(&mut p, |p| p.naik() == 0.0);
    }

    #[test]
    fn bereaksi_pada_jendela_hanya_bila_terlihat() {
        let mut p = pet(Dunia::default());
        p.jendela_dibuka();
        assert!(matches!(p.keadaan, Keadaan::Ekspresi(n) if SAAT_DIBUKA.contains(&n)));
        p.jendela_ditutup();
        assert!(matches!(p.keadaan, Keadaan::Ekspresi(n) if SAAT_DITUTUP.contains(&n)));

        let mut p = pet(Dunia {
            jendela: vec![jendela(7, 200.0)],
            ..Dunia::default()
        });
        p.jendela_dibuka();
        assert_eq!(
            p.keadaan,
            Keadaan::Diam,
            "tertutup jendela, tidak ada yang melihat"
        );
    }

    #[test]
    fn tidak_bermain_saat_layar_penuh_atau_dimatikan() {
        let dunia = Dunia {
            bar_kiri: true,
            layar_penuh: true,
            ..Dunia::default()
        };
        let mut p = pet(dunia.clone());
        let mut q = pet(Dunia {
            layar_penuh: false,
            ..dunia
        });
        q.atur_jeda_main(Duration::ZERO);
        for _ in 0..20_000 {
            p.maju(POTONGAN);
            q.maju(POTONGAN);
            assert!(!p.di_depan() && !q.di_depan());
        }
    }
}
