//! Keadaan PC: CPU, RAM, dan baterai. Hanya membaca angka dari `/proc` dan `/sys`.

use std::{fs, path::PathBuf, time::Duration};

/// Seberapa sering keadaan PC diperiksa.
pub const JEDA_PERIKSA: Duration = Duration::from_secs(2);

/// Batas nyala dan padamnya berbeda, supaya pet tidak berganti-ganti saat angkanya di sekitar batas.
const CPU_SIBUK: Ambang = Ambang::baru(0.85, 0.6, 5, 4);
const RAM_PENUH: Ambang = Ambang::baru(0.9, 0.82, 3, 3);
const BATERAI_LEMAH: f64 = 0.2;
const BATERAI_PULIH: f64 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kondisi {
    pub cpu_sibuk: bool,
    pub ram_penuh: bool,
    pub baterai_lemah: bool,
    /// `None` bila PC tidak punya baterai.
    pub dicas: Option<bool>,
}

/// Angka terakhir, masing-masing dari 0 sampai 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Angka {
    pub cpu: f64,
    pub ram: f64,
    pub baterai: Option<f64>,
}

struct Ambang {
    nyala: f64,
    padam: f64,
    /// Berapa kali berturut-turut melewati batas sebelum dianggap berubah.
    kali_nyala: u32,
    kali_padam: u32,
}

impl Ambang {
    const fn baru(nyala: f64, padam: f64, kali_nyala: u32, kali_padam: u32) -> Self {
        Self {
            nyala,
            padam,
            kali_nyala,
            kali_padam,
        }
    }

    fn periksa(&self, aktif: &mut bool, hitung: &mut u32, nilai: f64) {
        let (lewat, kali) = if *aktif {
            (nilai < self.padam, self.kali_padam)
        } else {
            (nilai > self.nyala, self.kali_nyala)
        };
        *hitung = if lewat { *hitung + 1 } else { 0 };
        if *hitung >= kali {
            *aktif = !*aktif;
            *hitung = 0;
        }
    }
}

#[derive(Default)]
pub struct Pemantau {
    kondisi: Kondisi,
    pub angka: Angka,
    /// Waktu CPU sejak menyala: seluruhnya dan yang menganggur.
    cpu_lalu: Option<(u64, u64)>,
    hitung_cpu: u32,
    hitung_ram: u32,
    baterai: Option<PathBuf>,
}

impl Pemantau {
    pub fn baru() -> Self {
        Self {
            baterai: cari_baterai(),
            ..Self::default()
        }
    }

    pub fn periksa(&mut self) -> Kondisi {
        let baca = |f: &str| fs::read_to_string(f).unwrap_or_default();
        let baterai = self.baterai.as_ref().and_then(|b| {
            let isi = |f: &str| fs::read_to_string(b.join(f)).ok();
            let persen: f64 = isi("capacity")?.trim().parse().ok()?;
            Some((persen / 100.0, isi("status")?.trim() != "Discharging"))
        });
        self.olah(&baca("/proc/stat"), &baca("/proc/meminfo"), baterai)
    }

    fn olah(&mut self, stat: &str, meminfo: &str, baterai: Option<(f64, bool)>) -> Kondisi {
        let k = &mut self.kondisi;
        if let Some(baru) = waktu_cpu(stat) {
            if let Some(lalu) = self.cpu_lalu {
                let semua = baru.0.saturating_sub(lalu.0);
                let nganggur = baru.1.saturating_sub(lalu.1);
                if semua > 0 {
                    let sibuk = 1.0 - nganggur as f64 / semua as f64;
                    self.angka.cpu = sibuk;
                    CPU_SIBUK.periksa(&mut k.cpu_sibuk, &mut self.hitung_cpu, sibuk);
                }
            }
            self.cpu_lalu = Some(baru);
        }
        if let Some(terpakai) = ram_terpakai(meminfo) {
            self.angka.ram = terpakai;
            RAM_PENUH.periksa(&mut k.ram_penuh, &mut self.hitung_ram, terpakai);
        }
        self.angka.baterai = baterai.map(|(isi, _)| isi);
        k.dicas = baterai.map(|(_, dicas)| dicas);
        k.baterai_lemah = baterai.is_some_and(|(isi, dicas)| {
            let batas = if k.baterai_lemah {
                BATERAI_PULIH
            } else {
                BATERAI_LEMAH
            };
            !dicas && isi <= batas
        });
        *k
    }
}

fn cari_baterai() -> Option<PathBuf> {
    fs::read_dir("/sys/class/power_supply")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            let isi = |f: &str| fs::read_to_string(p.join(f)).unwrap_or_default();
            // `Device` berarti baterai mouse, headset, dan sejenisnya.
            isi("type").trim() == "Battery" && isi("scope").trim() != "Device"
        })
}

fn waktu_cpu(stat: &str) -> Option<(u64, u64)> {
    let baris = stat.lines().next()?.strip_prefix("cpu ")?;
    let angka: Vec<u64> = baris
        .split_whitespace()
        // Dua kolom terakhir (guest) sudah termasuk di kolom user dan nice.
        .take(8)
        .filter_map(|a| a.parse().ok())
        .collect();
    Some((angka.iter().sum(), angka.get(3)? + angka.get(4)?))
}

fn ram_terpakai(meminfo: &str) -> Option<f64> {
    let nilai = |nama: &str| -> Option<f64> {
        let baris = meminfo.lines().find_map(|b| b.strip_prefix(nama))?;
        baris.split_whitespace().next()?.parse().ok()
    };
    Some(1.0 - nilai("MemAvailable:")? / nilai("MemTotal:")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAM: &str = "MemTotal: 1000 kB\nMemFree: 10 kB\nMemAvailable: 500 kB\n";

    /// Beri beban CPU berturut-turut dan kembalikan kapan saja dianggap sibuk.
    fn beban(p: &mut Pemantau, waktu: &mut (u64, u64), persen: u64, kali: u32) -> Vec<bool> {
        (0..kali)
            .map(|_| {
                waktu.0 += persen;
                waktu.1 += 100 - persen;
                let stat = format!("cpu  {} 0 0 {} 0 0 0 0 0 0\ncpu0 1\n", waktu.0, waktu.1);
                p.olah(&stat, RAM, None).cpu_sibuk
            })
            .collect()
    }

    #[test]
    fn cpu_harus_sibuk_beberapa_saat_dan_tidak_berganti_ganti() {
        let (mut p, mut w) = (Pemantau::default(), (0, 0));
        beban(&mut p, &mut w, 10, 2);
        let sebentar = beban(&mut p, &mut w, 100, 4);
        assert!(!sebentar.contains(&true), "lonjakan singkat diabaikan");
        beban(&mut p, &mut w, 10, 1);
        assert_eq!(beban(&mut p, &mut w, 95, 5).last(), Some(&true));
        assert!(
            !beban(&mut p, &mut w, 75, 20).contains(&false),
            "di antara batas"
        );
        assert_eq!(beban(&mut p, &mut w, 20, 4).last(), Some(&false));
    }

    #[test]
    fn ram_dan_baterai_terbaca() {
        assert_eq!(ram_terpakai(RAM), Some(0.5));
        assert_eq!(ram_terpakai(""), None);
        let mut p = Pemantau::default();
        let penuh = "MemTotal: 1000 kB\nMemAvailable: 50 kB\n";
        let terakhir = (0..3).map(|_| p.olah("", penuh, None)).last().unwrap();
        assert!(terakhir.ram_penuh && !terakhir.cpu_sibuk);
        assert_eq!(terakhir.dicas, None);

        let mut lemah = |isi, dicas| p.olah("", RAM, Some((isi, dicas))).baterai_lemah;
        assert!(!lemah(0.22, false));
        assert!(lemah(0.2, false));
        assert!(lemah(0.22, false), "belum pulih");
        assert!(!lemah(0.2, true), "sedang dicas");
    }
}
