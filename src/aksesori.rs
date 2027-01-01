//! Hiasan kepala yang ditempelkan ke gambar karakter saat dimuat.

/// Letak kepala di sebuah frame: kolom tengah, baris puncak, dan lebarnya.
pub type Kepala = (i32, i32, i32);

/// Lebar kepala yang tidak diperkecil.
const LEBAR_UTUH: i32 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Aksesori {
    #[default]
    Tidak,
    Topi,
    Pita,
    Mahkota,
    Bunga,
}

impl Aksesori {
    pub const SEMUA: [(&str, Self); 5] = [
        ("tidak", Self::Tidak),
        ("topi", Self::Topi),
        ("pita", Self::Pita),
        ("mahkota", Self::Mahkota),
        ("bunga", Self::Bunga),
    ];

    pub fn nama(self) -> &'static str {
        Self::SEMUA
            .iter()
            .find(|(_, s)| *s == self)
            .map_or("", |s| s.0)
    }

    pub fn baca(nama: &str) -> Option<Self> {
        Self::SEMUA.iter().find(|(n, _)| *n == nama).map(|a| a.1)
    }

    /// Gambarnya, dan letak sudut kiri atasnya dari puncak kepala.
    fn gambar(self) -> (&'static [&'static str], (i32, i32)) {
        match self {
            Self::Tidak => (&[], (0, 0)),
            Self::Topi => (
                &[
                    ".....ww.....",
                    "...oowwoo...",
                    "..orrrrrro..",
                    ".orrrrrrrro.",
                    ".oqqqqqqqqo.",
                    "owwwwwwwwwwo",
                    ".oooooooooo.",
                ],
                (-6, -4),
            ),
            Self::Pita => (
                &[
                    ".oo...oo.",
                    "orrooorro",
                    "orqrrrqro",
                    "orrooorro",
                    ".oo...oo.",
                ],
                (1, -3),
            ),
            Self::Mahkota => (
                &[
                    "o...oo...o",
                    "go.oggo.og",
                    "ggoggggogg",
                    "ggggrrgggg",
                    "hhhhhhhhhh",
                    "oooooooooo",
                ],
                (-5, -4),
            ),
            Self::Bunga => (
                &["..oo..", ".oppo.", "oppgpo", "opgppo", ".oppo.", "..oo.."],
                (4, -3),
            ),
        }
    }

    /// Titik-titik hiasan pada kepala di `k`: kolom, baris, dan warnanya (BGRA). Ikut mengecil bersama
    /// kepalanya.
    pub fn titik(self, k: Kepala) -> impl Iterator<Item = (i32, i32, [u8; 4])> {
        let (baris, geser) = self.gambar();
        let (tengah, puncak, lebar) = k;
        let kecil = move |v: i32| (v * lebar).div_euclid(LEBAR_UTUH);
        let asal = move |v: i32| (v * LEBAR_UTUH + LEBAR_UTUH / 2) / lebar;
        let sisi = |n: usize| (n as i32 * lebar + LEBAR_UTUH - 1) / LEBAR_UTUH;
        let (w, h) = (
            sisi(baris.first().map_or(0, |b| b.len())),
            sisi(baris.len()),
        );
        (0..h).flat_map(move |y| {
            (0..w).filter_map(move |x| {
                let huruf = baris
                    .get(asal(y) as usize)?
                    .as_bytes()
                    .get(asal(x) as usize)?;
                let (kiri, atas) = (tengah + kecil(geser.0), puncak + kecil(geser.1));
                Some((kiri + x, atas + y, warna(*huruf)?))
            })
        })
    }
}

/// Sengaja berbeda dari semua palet di `warna.rs`, supaya tidak ikut tertukar.
fn warna(huruf: u8) -> Option<[u8; 4]> {
    let rgb: u32 = match huruf {
        b'o' => 0x2b2440,
        b'r' => 0xe5484d,
        b'q' => 0xb02a3c,
        b'w' => 0xf7f5fb,
        b'g' => 0xf6c945,
        b'h' => 0xce9428,
        b'p' => 0xff8ad1,
        _ => return None,
    };
    Some([rgb as u8, (rgb >> 8) as u8, (rgb >> 16) as u8, 0xff])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sprite::Karakter, warna::Warna};

    #[test]
    fn aksesori_bisa_dilepas_tanpa_bekas() {
        let asli = Karakter::bawaan().unwrap();
        let mut k = Karakter::bawaan().unwrap();
        for (nama, a) in Aksesori::SEMUA {
            assert_eq!(Aksesori::baca(nama), Some(a));
            k.pasang(a);
            let sama = k.animasi("idle")[0].piksel == asli.animasi("idle")[0].piksel;
            assert_eq!(sama, a == Aksesori::Tidak, "{nama}");
            k.warnai(Warna::Hitam);
            k.warnai(Warna::Krem);
        }
        k.pasang(Aksesori::Tidak);
        for nama in [
            "idle",
            "walk",
            "tidur-duduk",
            "gantung-ayun",
            "payung",
            "intip",
        ] {
            for (a, b) in k.animasi(nama).iter().zip(asli.animasi(nama)) {
                assert!(a.piksel == b.piksel, "{nama}");
            }
        }
    }
}
