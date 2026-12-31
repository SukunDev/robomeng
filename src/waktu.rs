//! Waktu setempat: larut malam dan pergantian tahun.

use std::time::Duration;

use jiff::ZonedDateTime;

const JEDA_PERIKSA: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waktu {
    pub jam: i8,
    pub menit: i8,
    /// Sudah waktunya tidur.
    pub larut: bool,
    /// Malam tahun baru atau hari pertamanya.
    pub pesta: bool,
    pub hari_pertama: bool,
    /// Beberapa menit pertama tahun baru.
    pub tahun_baru: bool,
    /// Detik yang tersisa, hanya di menit terakhir tahun ini.
    pub hitung_mundur: Option<i8>,
}

impl Waktu {
    pub fn sekarang() -> Self {
        let z = ZonedDateTime::now();
        let mut w = Self::dari(z.month(), z.day(), z.hour(), z.minute());
        w.hitung_mundur = w.menit_terakhir().then(|| 60 - z.second());
        w
    }

    fn menit_terakhir(&self) -> bool {
        self.pesta && (self.jam, self.menit) == (23, 59) && !self.hari_pertama
    }

    /// Kapan perlu diperiksa lagi. Menjelang pergantian tahun harus tepat sampai detiknya.
    pub fn jeda(&self) -> Duration {
        let dekat = self.pesta && !self.hari_pertama && self.jam == 23 && self.menit >= 58;
        if dekat {
            Duration::from_millis(250)
        } else {
            JEDA_PERIKSA
        }
    }

    fn dari(bulan: i8, tanggal: i8, jam: i8, menit: i8) -> Self {
        let hari_pertama = (bulan, tanggal) == (1, 1);
        let pesta = hari_pertama || ((bulan, tanggal) == (12, 31) && jam >= 18);
        Self {
            jam,
            menit,
            // Di malam tahun baru orang memang sengaja begadang.
            larut: !pesta && !(5..23).contains(&jam),
            pesta,
            hari_pertama,
            tahun_baru: hari_pertama && jam == 0 && menit < 5,
            hitung_mundur: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jam_sesuai_zona_waktu_sistem() {
        let keluaran = std::process::Command::new("date").arg("+%H").output();
        let Ok(keluaran) = keluaran else { return };
        let jam: i8 = String::from_utf8_lossy(&keluaran.stdout)
            .trim()
            .parse()
            .unwrap();
        let selisih = (Waktu::sekarang().jam - jam).rem_euclid(24);
        assert!(selisih <= 1, "boleh berganti jam di antaranya");
    }

    #[test]
    fn larut_malam_dan_tahun_baru() {
        let larut = |jam| Waktu::dari(6, 10, jam, 0).larut;
        assert!(larut(23) && larut(0) && larut(4));
        assert!(!larut(5) && !larut(22));
        assert!(!Waktu::dari(12, 31, 17, 59).pesta);
        let malam = Waktu::dari(12, 31, 23, 59);
        assert!(malam.pesta && !malam.larut && !malam.tahun_baru);
        assert!(malam.menit_terakhir() && malam.jeda() < Duration::from_secs(1));
        let besoknya = Waktu::dari(1, 1, 23, 59);
        assert!(!besoknya.menit_terakhir() && besoknya.jeda() == JEDA_PERIKSA);
        assert!(!Waktu::dari(12, 31, 23, 58).menit_terakhir());
        assert!(Waktu::dari(1, 1, 0, 0).tahun_baru);
        assert!(!Waktu::dari(1, 1, 0, 5).tahun_baru);
        assert!(Waktu::dari(1, 1, 20, 0).pesta);
        assert!(Waktu::dari(1, 2, 0, 0).larut);
    }
}
