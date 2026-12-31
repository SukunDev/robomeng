//! Suasana: keadaan yang berlangsung lama, seperti CPU sibuk atau baterai lemah. Tiap suasana punya
//! animasi saat mulai, selama berlangsung, dan saat selesai.

use std::f64::consts::TAU;

use super::{
    Keadaan, Laporan, Pet,
    lapor::{MULAI_MENGHITUNG, SISA_MINIMAL},
};
use crate::{
    aplikasi::Kegiatan,
    pc::{Angka, Kondisi},
    waktu::Waktu,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Suasana {
    BateraiLemah,
    Panas,
    Kenyang,
    Musik,
    JaringanPutus,
    /// Meniru yang sedang dikerjakan pengguna.
    Kerja(Kegiatan),
    Larut,
    /// Malam tahun baru.
    Pesta,
}

pub(super) const SAAT_DICAS: &[&str] = &["cas-colok", "cas-isi", "cas-otot"];
pub(super) const SAAT_DITERANGKAN: &[&str] = &["silau-kacamata", "silau-tutup", "silau-payung"];
pub(super) const SAAT_DIREDUPKAN: &[&str] = &["gelap-senter", "gelap-lilin", "gelap-raba"];
pub(super) const SAAT_DICABUT: &[&str] = &["kaget", "tutup-cari", "bangun-bingung"];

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
const PELUANG_TEMAN: u64 = 40;

impl Suasana {
    #[cfg(test)]
    pub(super) const SEMUA: [Self; 11] = [
        Self::BateraiLemah,
        Self::Panas,
        Self::Kenyang,
        Self::Musik,
        Self::Kerja(Kegiatan::Koding),
        Self::Kerja(Kegiatan::Menggambar),
        Self::Kerja(Kegiatan::Bermain),
        Self::Kerja(Kegiatan::Membaca),
        Self::Larut,
        Self::Pesta,
        Self::JaringanPutus,
    ];

    /// Suasana yang mendesak lebih sering ditampilkan daripada yang hanya
    /// menemani.
    pub(super) fn mendesak(&self) -> bool {
        !matches!(
            self,
            Self::Kerja(_) | Self::Larut | Self::Pesta | Self::JaringanPutus
        )
    }

    pub(super) fn mulai(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-oleng", "sedih", "lemas-baterai"],
            Self::Panas => &["panas-sadar", "panas-ngebul", "panas"],
            Self::Kenyang => &["kenyang-sendawa", "kenyang-buncit", "kenyang-cegukan"],
            Self::JaringanPutus => &["putus-semut", "putus-antena", "tutup-cari"],
            Self::Musik => &["musik-pasang", "musik-dengar", "musik-jentik"],
            Self::Kerja(_) => &["kerja-lirik", "kerja-ikut", "kerja-siap"],
            Self::Larut => &["ngantuk-nguap", "malam-jam", "ngantuk-angguk"],
            Self::Pesta => &["pesta-topi", "kaget", "berbinar"],
        }
    }

    pub(super) fn selama(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => &["lemas-duduk", "lemas-baterai", "lemas-oleng"],
            Self::Panas => &["panas-kipas", "panas-lap", "panas-megap", "panas-ngebul"],
            Self::Kenyang => &["kenyang-elus", "kenyang-cegukan", "kenyang-buncit"],
            Self::Musik => JOGET,
            Self::JaringanPutus => &["putus-dino", "putus-antena", "putus-semut"],
            Self::Larut => &["malam-selimut", "malam-bantal", "malam-jam"],
            Self::Pesta => &["pesta-topi", "pesta-terompet", "pesta-api"],
            Self::Kerja(k) => match k {
                Kegiatan::Koding => &["koding-ngetik", "koding-kopi", "koding-mikir"],
                Kegiatan::Menggambar => &["gambar-lukis", "gambar-bingkai", "gambar-palet"],
                Kegiatan::Bermain => &["game-stik", "game-menang", "game-kalah"],
                Kegiatan::Membaca => &["baca-buku", "baca-kaca", "baca-gulir"],
            },
        }
    }

    pub(super) fn selesai(self) -> &'static [&'static str] {
        match self {
            Self::BateraiLemah => SAAT_DICAS,
            Self::Panas => &["panas-lega", "panas-minum", "bangun-regang"],
            Self::Kenyang => &["kenyang-kempis", "tertawa", "bangun-regang"],
            Self::JaringanPutus => &["sambung-sinyal", "tertawa", "sukses-jempol"],
            Self::Musik => &["musik-lepas", "musik-bungkuk", "musik-lagi"],
            Self::Kerja(_) => &["kerja-beres", "bangun-regang", "tutup-dadah"],
            Self::Larut => &["bangun-regang", "berbinar", "tutup-dadah"],
            Self::Pesta => &["musik-bungkuk", "tutup-dadah", "kerja-beres"],
        }
    }
}

impl Pet {
    /// Keadaan PC yang terbaru.
    pub fn perbarui_kondisi(&mut self, k: Kondisi) {
        let dicas_lalu = std::mem::replace(&mut self.dicas, k.dicas);
        let tadi_lemah = self.suasana.contains(&Suasana::BateraiLemah);
        self.atur_suasana(Suasana::Panas, k.cpu_sibuk);
        self.atur_suasana(Suasana::Kenyang, k.ram_penuh);
        self.atur_suasana(Suasana::BateraiLemah, k.baterai_lemah);
        self.atur_suasana(Suasana::JaringanPutus, k.jaringan_putus);
        match (dicas_lalu, k.dicas) {
            // Bila tadinya lemah, akhir suasananya sudah menampilkan ini.
            (Some(false), Some(true)) if !tadi_lemah => self.bereaksi_santai(SAAT_DICAS),
            (Some(true), Some(false)) if !k.baterai_lemah => self.bereaksi_santai(SAAT_DICABUT),
            _ => {}
        }
    }

    pub fn kecerahan_berubah(&mut self, lebih_terang: bool) {
        self.bereaksi_santai(if lebih_terang {
            SAAT_DITERANGKAN
        } else {
            SAAT_DIREDUPKAN
        });
    }

    pub fn catat_angka(&mut self, a: Angka) {
        self.angka = Some(a);
    }

    /// Suasana ini benar-benar mulai atau selesai.
    pub fn atur_suasana(&mut self, s: Suasana, aktif: bool) {
        self.nyata.retain(|a| *a != s);
        if aktif {
            self.nyata.push(s);
        }
        self.segarkan_suasana(s);
    }

    /// Samakan suasana pet dengan yang nyata atau yang sedang dicoba pengguna.
    pub(super) fn segarkan_suasana(&mut self, s: Suasana) {
        let aktif = self.nyata.contains(&s) || self.dipaksa.contains(&s);
        if self.suasana.contains(&s) == aktif {
            return;
        }
        if aktif {
            self.suasana.push(s);
            self.bereaksi_santai(s.mulai());
            if s == Suasana::BateraiLemah {
                self.antre_lapor(Laporan::BateraiLemah);
            }
        } else {
            self.suasana.retain(|a| *a != s);
            self.bereaksi_santai(s.selesai());
            match s {
                Suasana::BateraiLemah => self.batal_lapor(Laporan::BateraiLemah),
                Suasana::Larut => self.batal_lapor(Laporan::Larut),
                _ => {}
            }
        }
    }

    /// Bereaksi hanya bila pet sedang tidak sibuk dengan pengguna atau permainannya. Ekspresi yang
    /// sedang diputar diselesaikan dulu.
    pub(super) fn bereaksi_santai(&mut self, pilihan: &'static [&'static str]) {
        if self.rencana.is_some() || self.tingkat_klik.is_some() || self.makan.is_some() {
            return;
        }
        match self.keadaan {
            Keadaan::Diam | Keadaan::Jalan { .. } => self.bereaksi(pilihan, 1_600),
            Keadaan::Ekspresi(_) => self.reaksi_tertunda = Some(pilihan),
            _ => {}
        }
    }

    pub(super) fn lanjut_tertunda(&mut self) -> bool {
        let Some(pilihan) = self.reaksi_tertunda.take() else {
            return false;
        };
        self.bereaksi(pilihan, 1_600);
        true
    }

    /// Yang sedang dikerjakan pengguna, ditebak dari aplikasinya.
    pub fn atur_kegiatan(&mut self, kegiatan: Option<Kegiatan>) {
        let baru = kegiatan.map(Suasana::Kerja);
        let kerja = |s: &&Suasana| matches!(s, Suasana::Kerja(_));
        let lama = self.nyata.iter().find(kerja).copied();
        if lama == baru {
            return;
        }
        // Bila langsung berganti, hanya reaksi mulainya yang diputar.
        if let Some(l) = lama {
            self.atur_suasana(l, false);
        }
        if let Some(b) = baru {
            self.reaksi_tertunda = None;
            self.atur_suasana(b, true);
        }
    }

    pub fn atur_waktu(&mut self, w: Waktu) {
        let lalu = std::mem::replace(&mut self.waktu_setempat, w);
        self.atur_suasana(Suasana::Larut, w.larut);
        self.atur_suasana(Suasana::Pesta, w.pesta);
        if w.tahun_baru && !lalu.tahun_baru {
            self.batal_lapor(Laporan::HitungMundur);
            if self.menghitung_mundur() {
                self.melapor = Some(Laporan::TahunBaru);
                self.sisa_main = Laporan::TahunBaru.babak();
                self.ganggu_lagi();
            } else {
                // Bila sedang di depan jendela, babak ini yang terakhir.
                self.sisa_main = 0;
                self.kabari(Laporan::TahunBaru);
            }
        }
        if !w.tahun_baru && lalu.tahun_baru {
            // Sudah lewat; jangan dirayakan besok pagi.
            self.batal_lapor(Laporan::TahunBaru);
        }
        if w.hitung_mundur != lalu.hitung_mundur {
            let saatnya = |n| (SISA_MINIMAL..=MULAI_MENGHITUNG).contains(&n);
            if w.hitung_mundur.is_none() {
                self.sudah_menghitung = false;
            } else if w.hitung_mundur.is_some_and(saatnya) && !self.sudah_menghitung {
                self.sudah_menghitung = true;
                self.kabari(Laporan::HitungMundur);
            }
            if self.menghitung_mundur() {
                self.gambar_hitungan();
            }
        }
        // Sekali tiap jam, dan hanya bila pengguna masih di depan PC.
        if !w.larut {
            self.jam_diingatkan = None;
        } else if self.jam_diingatkan != Some(w.jam) && !self.pengguna_pergi {
            self.jam_diingatkan = Some(w.jam);
            self.antre_lapor(Laporan::Larut);
        }
    }

    pub fn atur_musik(&mut self, main: bool) {
        self.atur_suasana(Suasana::Musik, main);
    }

    /// Selama musik masih main, joget disambung tanpa berhenti dulu, kecuali sesekali.
    pub(super) fn lanjut_joget(&mut self, nama: &str) -> bool {
        let menari = JOGET.contains(&nama) || Suasana::Musik.mulai().contains(&nama);
        let mut mendesak = self.suasana.iter().filter(|s| s.mendesak());
        let hanya_musik = mendesak.next() == Some(&Suasana::Musik) && mendesak.next().is_none();
        if !menari || !hanya_musik || self.pengguna_pergi || self.acak.antara(0, 99) >= 80 {
            return false;
        }
        self.bereaksi(JOGET, 3_500);
        true
    }

    /// Lakukan sesuatu sesuai suasana, bila ada.
    pub(super) fn coba_suasana(&mut self) -> bool {
        // Baterai lemah didahulukan, lalu suasana mendesak yang lain, baru yang menemani.
        let mut calon = self.suasana.clone();
        if calon.contains(&Suasana::BateraiLemah) {
            calon = vec![Suasana::BateraiLemah];
        } else if calon.iter().any(Suasana::mendesak) {
            calon.retain(Suasana::mendesak);
        }
        if calon.is_empty() {
            return false;
        }
        let s = calon[self.acak.antara(0, calon.len() as u64 - 1) as usize];
        let peluang = match s {
            _ if self.dipaksa.contains(&s) => 100,
            _ if s.mendesak() => PELUANG,
            _ => PELUANG_TEMAN,
        };
        if self.acak.antara(0, 99) >= peluang {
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
        "koding-ngetik" => (0.015 * ayun(0.26), 0.0),
        "game-stik" => (0.03 * ayun(0.3), 2.0 * ayun(0.6)),
        "game-menang" => (0.07 * ayun(0.36), 0.0),
        "sukses-konfeti" | "pesta-topi" => (0.05 * ayun(0.44), 0.0),
        "gagal-panik" => (0.03 * ayun(0.26), 2.0 * ayun(0.52)),
        "santai-senam" => (0.02 * ayun(0.46), 2.5 * ayun(0.92)),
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
            p.laporan.clear();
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
        assert!(SAAT_DICAS.contains(&ekspresi(&p)), "diselesaikan dulu");
        while SAAT_DICAS.contains(&ekspresi(&p)) {
            p.maju(POTONGAN);
        }
        assert!(SAAT_DICABUT.contains(&ekspresi(&p)));
    }

    #[test]
    fn kegiatan_berganti_dan_kalah_oleh_yang_mendesak() {
        let mut p = pet();
        p.atur_kegiatan(Some(Kegiatan::Koding));
        assert!(
            Suasana::Kerja(Kegiatan::Koding)
                .mulai()
                .contains(&ekspresi(&p))
        );
        p.atur_kegiatan(Some(Kegiatan::Membaca));
        assert_eq!(p.suasana, [Suasana::Kerja(Kegiatan::Membaca)]);
        p.atur_suasana(Suasana::Panas, true);
        let baca = Suasana::Kerja(Kegiatan::Membaca).selama();
        for _ in 0..20_000 {
            p.maju(POTONGAN);
            assert!(!matches!(p.keadaan, Keadaan::Ekspresi(n) if baca.contains(&n)));
        }
        p.atur_kegiatan(None);
        assert_eq!(p.suasana, [Suasana::Panas]);
    }

    #[test]
    fn diingatkan_tidur_sekali_tiap_jam() {
        let mut p = pet();
        let (mut kali, mut depan) = (0, false);
        for i in 0..60_000 {
            if i % 1_000 == 0 {
                let jam = if i < 30_000 { 23 } else { 0 };
                p.atur_waktu(Waktu {
                    jam,
                    larut: true,
                    ..Waktu::default()
                });
            }
            p.maju(POTONGAN);
            p.beri_tahu_tertutup(true);
            kali += u32::from(p.di_depan() && !depan);
            depan = p.di_depan();
        }
        assert_eq!(kali, 2);
        p.atur_waktu(Waktu::default());
        assert!(p.suasana.is_empty());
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
