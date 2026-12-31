//! Keadaan PC: CPU, RAM, baterai, dan sambungan jaringan. Hanya membaca angka dari `/proc` dan `/sys`.

use std::{fs, path::PathBuf, time::Duration};

/// Seberapa sering keadaan PC diperiksa.
pub const JEDA_PERIKSA: Duration = Duration::from_secs(2);

/// Batas nyala dan padamnya berbeda, supaya pet tidak berganti-ganti saat angkanya di sekitar batas.
const CPU_SIBUK: Ambang = Ambang::baru(0.85, 0.6, 5, 4);
const RAM_PENUH: Ambang = Ambang::baru(0.9, 0.82, 3, 3);
/// Berapa kali berturut-turut terlihat putus; Wi-Fi yang berpindah titik akses tidak dihitung.
const KALI_PUTUS: u32 = 4;
const BEDA_TERANG: f64 = 0.15;
const BATERAI_LEMAH: f64 = 0.2;
const BATERAI_PULIH: f64 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kondisi {
    pub cpu_sibuk: bool,
    pub ram_penuh: bool,
    pub baterai_lemah: bool,
    /// Kabel dan Wi-Fi sama-sama tidak tersambung.
    pub jaringan_putus: bool,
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
    hitung_putus: u32,
    baterai: Option<PathBuf>,
    lampu: Vec<PathBuf>,
    /// Kecerahan layar saat terakhir ditanggapi, dan saat terakhir dibaca.
    terang: Option<(f64, f64)>,
}

impl Pemantau {
    pub fn baru() -> Self {
        Self {
            baterai: cari_baterai(),
            lampu: cari_lampu(),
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
        self.olah_jaringan(tersambung());
        self.olah(&baca("/proc/stat"), &baca("/proc/meminfo"), baterai)
    }

    /// `Some(true)` bila pengguna baru saja menerangkan layar, `Some(false)` bila meredupkannya.
    pub fn kecerahan_berubah(&mut self) -> Option<bool> {
        let angka = |l: &PathBuf, f: &str| -> Option<f64> {
            fs::read_to_string(l.join(f)).ok()?.trim().parse().ok()
        };
        let terang = |l| Some(angka(l, "brightness")? / angka(l, "max_brightness")?.max(1.0));
        // Laptop dengan dua GPU punya dua, dan hanya satu yang berubah.
        let jumlah = self.lampu.iter().filter_map(terang).sum();
        self.olah_terang(jumlah)
    }

    fn olah_terang(&mut self, kini: f64) -> Option<bool> {
        let (acuan, lalu) = self.terang.unwrap_or((kini, kini));
        self.terang = Some((acuan, kini));
        // Tunggu sampai pengguna selesai menggesernya.
        if (kini - lalu).abs() > 0.005 {
            return None;
        }
        let berubah = (kini - acuan).abs() >= BEDA_TERANG;
        if berubah {
            self.terang = Some((kini, kini));
        }
        berubah.then_some(kini > acuan)
    }

    fn olah_jaringan(&mut self, tersambung: Option<bool>) {
        let putus = tersambung == Some(false);
        self.hitung_putus = if putus { self.hitung_putus + 1 } else { 0 };
        self.kondisi.jaringan_putus = self.hitung_putus >= KALI_PUTUS;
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

fn cari_lampu() -> Vec<PathBuf> {
    let lampu = fs::read_dir("/sys/class/backlight").into_iter().flatten();
    lampu.flatten().map(|e| e.path()).collect()
}

/// Lama sejak PC dinyalakan, termasuk selama ditidurkan. Tidak terpengaruh perubahan jam.
pub fn lama_menyala() -> Option<Duration> {
    let isi = fs::read_to_string("/proc/uptime").ok()?;
    Duration::try_from_secs_f64(isi.split_whitespace().next()?.parse().ok()?).ok()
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

/// Apakah ada perangkat jaringan sungguhan yang tersambung. Yang maya, misalnya milik Docker,
/// diabaikan. `None` bila tidak ada perangkatnya.
fn tersambung() -> Option<bool> {
    let perangkat = fs::read_dir("/sys/class/net").ok()?.flatten();
    let fisik = perangkat
        .map(|e| e.path())
        .filter(|p| p.join("device").exists());
    let isi = |p: &PathBuf, f: &str| fs::read_to_string(p.join(f)).unwrap_or_default();
    fisik
        // Sebagian driver selalu menjawab `unknown`; pembawanya tetap terbaca.
        .map(|p| match isi(&p, "operstate").trim() {
            "up" => true,
            "unknown" => isi(&p, "carrier").trim() == "1",
            _ => false,
        })
        .reduce(|a, b| a || b)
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
    fn kecerahan_ditanggapi_sekali_setelah_selesai_digeser() {
        let mut p = Pemantau::default();
        let mut lihat = |n: &[f64]| {
            n.iter()
                .filter_map(|t| p.olah_terang(*t))
                .collect::<Vec<_>>()
        };
        assert!(lihat(&[0.4, 0.4]).is_empty());
        assert_eq!(lihat(&[0.5, 0.7, 0.9, 0.9, 0.9]), [true]);
        assert!(lihat(&[0.85, 0.85, 0.9, 0.9]).is_empty(), "terlalu sedikit");
        assert_eq!(lihat(&[0.2, 0.2, 0.2]), [false]);
    }

    #[test]
    fn jaringan_putus_sebentar_diabaikan() {
        let mut p = Pemantau::default();
        let mut lihat = |t, kali| {
            (0..kali).for_each(|_| p.olah_jaringan(t));
            p.kondisi.jaringan_putus
        };
        assert!(!lihat(Some(false), 3));
        assert!(!lihat(Some(true), 1));
        assert!(lihat(Some(false), 4));
        assert!(!lihat(Some(true), 1));
        assert!(!lihat(None, 10), "PC tanpa perangkat jaringan");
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
