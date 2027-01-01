//! Muka pet sebagai layar kecil: jam, baterai, CPU, dan RAM, bergiliran tiap klik kanan.

use super::{Keadaan, Pet};
use crate::sprite::Frame;

/// Tubuh pet selama mukanya menampilkan angka. Kepalanya tidak bergeser di gambar ini.
pub(super) const SAAT_INFO: &[&str] = &["info-pinggang", "info-tunjuk", "info-pamer"];

/// Letak layar muka di sprite: kiri, atas, lebar.
const MUKA: (usize, usize, usize) = (7, 8, 18);
const TINGGI_HURUF: usize = 5;
const PANJANG_BATANG: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Info {
    Jam,
    Baterai(f64),
    Cpu(f64),
    Ram(f64),
    HitungMundur(i8),
}

impl Info {
    fn teks(self, (jam, menit): (i8, i8)) -> String {
        let persen = |huruf: char, n: f64| format!("{huruf} {:.0}", n.clamp(0.0, 1.0) * 100.0);
        match self {
            Self::Jam => format!("{jam:02}:{menit:02}"),
            Self::Baterai(n) => persen('B', n),
            Self::Cpu(n) => persen('C', n),
            Self::Ram(n) => persen('R', n),
            Self::HitungMundur(n) => n.to_string(),
        }
    }

    fn batang(self) -> Option<f64> {
        match self {
            Self::Jam | Self::HitungMundur(_) => None,
            Self::Baterai(n) | Self::Cpu(n) | Self::Ram(n) => Some(n.clamp(0.0, 1.0)),
        }
    }
}

/// Baris-baris huruf, bit paling kiri adalah piksel paling kiri.
fn huruf(h: char) -> (usize, [u8; TINGGI_HURUF]) {
    match h {
        '0' => (3, [0b111, 0b101, 0b101, 0b101, 0b111]),
        '1' => (3, [0b010, 0b110, 0b010, 0b010, 0b111]),
        '2' => (3, [0b111, 0b001, 0b111, 0b100, 0b111]),
        '3' => (3, [0b111, 0b001, 0b111, 0b001, 0b111]),
        '4' => (3, [0b101, 0b101, 0b111, 0b001, 0b001]),
        '5' => (3, [0b111, 0b100, 0b111, 0b001, 0b111]),
        '6' => (3, [0b111, 0b100, 0b111, 0b101, 0b111]),
        '7' => (3, [0b111, 0b001, 0b001, 0b010, 0b010]),
        '8' => (3, [0b111, 0b101, 0b111, 0b101, 0b111]),
        '9' => (3, [0b111, 0b101, 0b111, 0b001, 0b111]),
        'B' => (3, [0b110, 0b101, 0b110, 0b101, 0b110]),
        'C' => (3, [0b011, 0b100, 0b100, 0b100, 0b011]),
        'R' => (3, [0b110, 0b101, 0b110, 0b101, 0b101]),
        ':' => (1, [0, 1, 0, 1, 0]),
        _ => (1, [0; TINGGI_HURUF]),
    }
}

impl Pet {
    /// Tampilkan info berikutnya. `jam` dan `menit` adalah waktu sekarang.
    pub fn tunjukkan_info(&mut self, jam: i8, menit: i8) {
        let sedang = matches!(self.keadaan, Keadaan::Info(_));
        if !(self.bisa_bereaksi() || sedang) || self.makan.is_some() {
            return;
        }
        let mut pilihan = vec![Info::Jam];
        if let Some(a) = self.angka {
            pilihan.extend(a.baterai.map(Info::Baterai));
            pilihan.extend([Info::Cpu(a.cpu), Info::Ram(a.ram)]);
        }
        // Setelah lama tidak ditanya, mulai lagi dari jam.
        self.urutan_info = if sedang { self.urutan_info + 1 } else { 0 };
        let info = pilihan[self.urutan_info % pilihan.len()];
        // Selama masih diklik, posenya tetap; hanya angkanya yang berganti.
        let nama = match self.keadaan {
            Keadaan::Info(nama) => nama,
            _ => self.pilih(SAAT_INFO),
        };
        // Karakter kecil tidak punya tempat untuk angkanya.
        let muat = self.karakter.lebar as usize >= MUKA.0 + MUKA.2
            && self.karakter.tinggi as usize >= MUKA.1 + 10;
        if !muat || !self.karakter.punya(nama) || !SAAT_INFO.contains(&nama) {
            return;
        }
        self.layar_info = self.gambar_info(nama, info, (jam, menit));
        self.rencana = None;
        self.ganti(Keadaan::Info(nama), self.lama_utuh(nama, 2_400));
        self.kenyal.laju -= 1.8;
    }

    /// Perbarui angka di muka selama menghitung mundur.
    pub(super) fn gambar_hitungan(&mut self) {
        if let (Keadaan::Mengganggu(nama), Some(n)) =
            (self.keadaan, self.waktu_setempat.hitung_mundur)
        {
            self.layar_info = self.gambar_info(nama, Info::HitungMundur(n), (0, 0));
        }
    }

    fn gambar_info(&self, nama: &str, info: Info, waktu: (i8, i8)) -> Vec<Frame> {
        let lebar_sprite = self.karakter.lebar as usize;
        let (kiri, atas, lebar) = MUKA;
        let (terang, redup) = self.karakter.warna_mata();
        let teks = info.teks(waktu);
        let panjang: usize = teks.chars().map(|h| huruf(h).0 + 1).sum::<usize>() - 1;
        let batang = info.batang();
        let y0 = atas + if batang.is_some() { 1 } else { 3 };
        let lukis = |f: &Frame| {
            let mut piksel = f.piksel.clone();
            let mut titik = |x: usize, y: usize, warna: [u8; 4]| {
                let i = (y * lebar_sprite + x) * 4;
                if let Some(p) = piksel.get_mut(i..i + 4) {
                    p.copy_from_slice(&warna);
                }
            };
            let mut x = kiri + lebar.saturating_sub(panjang) / 2;
            for h in teks.chars() {
                let (l, baris) = huruf(h);
                for (dy, b) in baris.iter().enumerate() {
                    for dx in (0..l).filter(|dx| b >> (l - 1 - dx) & 1 == 1) {
                        titik(x + dx, y0 + dy, terang);
                    }
                }
                x += l + 1;
            }
            if let Some(isi) = batang {
                let isi = (isi * PANJANG_BATANG as f64).round() as usize;
                for i in 0..PANJANG_BATANG {
                    let warna = if i < isi { terang } else { redup };
                    titik(kiri + 2 + i, y0 + TINGGI_HURUF + 1, warna);
                }
            }
            Frame {
                piksel,
                durasi: f.durasi,
            }
        };
        self.karakter.animasi(nama).iter().map(lukis).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{pc::Angka, sprite::Karakter};

    fn pet() -> Pet {
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), Duration::ZERO, 17);
        p.atur_batas(400.0, 200.0);
        p
    }

    /// Isi layar muka sebagai teks, `#` untuk piksel terang.
    fn layar(p: &Pet) -> Vec<String> {
        let terang = p.karakter().warna_mata().0;
        let piksel = p.gambar().0.piksel.as_chunks::<4>().0;
        (0..10)
            .map(|y| {
                let baris = &piksel[(MUKA.1 + y) * 32 + MUKA.0..][..MUKA.2];
                let huruf = baris.iter().map(|p| if *p == terang { '#' } else { '.' });
                huruf.collect()
            })
            .collect()
    }

    #[test]
    fn jam_tergambar_di_muka() {
        let mut p = pet();
        p.tunjukkan_info(21, 7);
        assert_eq!(
            layar(&p)[3..8],
            [
                "###..#....###.###.",
                "..#.##..#.#.#...#.",
                "###..#....#.#...#.",
                "#....#..#.#.#..#..",
                "###.###...###..#..",
            ]
        );
    }

    #[test]
    fn karakter_kecil_tidak_menampilkan_angka() {
        let mut p = pet();
        (p.karakter.lebar, p.karakter.tinggi) = (16, 16);
        p.tunjukkan_info(21, 7);
        assert_eq!(p.keadaan, Keadaan::Diam);
    }

    #[test]
    fn klik_kanan_bergiliran_lalu_kembali_santai() {
        let mut p = pet();
        p.angka = Some(Angka {
            cpu: 0.5,
            ram: 1.0,
            baterai: Some(0.07),
        });
        let mut layar_lalu = Vec::new();
        let mut pose = None;
        for _ in 0..4 {
            p.tunjukkan_info(9, 30);
            let baru = layar(&p);
            assert_ne!(baru, layar_lalu);
            assert_eq!(*pose.get_or_insert(p.keadaan), p.keadaan, "posenya tetap");
            layar_lalu = baru;
        }
        assert_eq!(
            layar_lalu[7].matches('#').count(),
            PANJANG_BATANG,
            "RAM penuh"
        );
        p.tunjukkan_info(9, 30);
        assert_eq!(layar(&p)[1], ".".repeat(18), "kembali ke jam");
        p.maju(Duration::from_secs(4));
        assert_eq!(p.keadaan, Keadaan::Diam);
    }
}
