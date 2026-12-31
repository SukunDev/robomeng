//! Warna bulu dan mata. Gambarnya sama; hanya warna paletnya yang ditukar.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Warna {
    #[default]
    Krem,
    Hitam,
    Oranye,
    Abu,
    Mint,
    MerahMuda,
}

/// Bulu: bayangan gelap, utama, bayangan, kilau. Lalu mata dan syal: utama, gelap, terang.
type Palet = [u32; 7];

impl Warna {
    pub const SEMUA: [(&str, Self); 6] = [
        ("krem", Self::Krem),
        ("hitam", Self::Hitam),
        ("oranye", Self::Oranye),
        ("abu", Self::Abu),
        ("mint", Self::Mint),
        ("merah-muda", Self::MerahMuda),
    ];

    pub fn nama(self) -> &'static str {
        Self::SEMUA
            .iter()
            .find(|(_, s)| *s == self)
            .map_or("", |s| s.0)
    }

    pub fn baca(nama: &str) -> Option<Self> {
        Self::SEMUA.iter().find(|(n, _)| *n == nama).map(|w| w.1)
    }

    fn palet(self) -> Palet {
        match self {
            Self::Krem => [
                0xa8898c, 0xf3e6d0, 0xd6bfae, 0xfffaf0, 0x4fe3f0, 0x1f8fa8, 0xd2fdff,
            ],
            Self::Hitam => [
                0x3a3454, 0x5c567a, 0x494366, 0x8780ab, 0xffd84f, 0xc7961f, 0xfff3b8,
            ],
            Self::Oranye => [
                0xb5583c, 0xf5a55a, 0xd97b42, 0xffd29a, 0x7df0b0, 0x2f9e74, 0xdaffe9,
            ],
            Self::Abu => [
                0x737a8c, 0xc3cad6, 0x9ba3b4, 0xe8edf5, 0xffa0c4, 0xb8477a, 0xffdceb,
            ],
            Self::Mint => [
                0x5e9c8c, 0xbdebd3, 0x8ccbb3, 0xe9fff4, 0xc9a2ff, 0x7a4fc0, 0xeedfff,
            ],
            Self::MerahMuda => [
                0xb06a86, 0xfbc4d4, 0xe597b0, 0xffe6ed, 0x6fb7ff, 0x2f6db8, 0xdceeff,
            ],
        }
    }

    pub fn mata(self) -> ([u8; 4], [u8; 4]) {
        let p = self.palet();
        (bgr(p[4]), bgr(p[5]))
    }

    /// Ubah piksel BGRA dari warna ini ke warna `baru`. Warna di luar palet dibiarkan.
    pub fn tukar(self, baru: Self, piksel: &mut [u8]) {
        let (dari, ke) = (self.palet().map(bgr), baru.palet().map(bgr));
        for p in piksel.as_chunks_mut::<4>().0 {
            if let Some(i) = dari.iter().position(|w| w == p) {
                *p = ke[i];
            }
        }
    }
}

fn bgr(w: u32) -> [u8; 4] {
    [w as u8, (w >> 8) as u8, (w >> 16) as u8, 0xff]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Karakter;

    #[test]
    fn warna_bisa_bolak_balik_tanpa_rusak() {
        let asli = Karakter::bawaan().unwrap();
        let mut k = Karakter::bawaan().unwrap();
        for (nama, w) in Warna::SEMUA {
            assert_eq!(Warna::baca(nama), Some(w));
            k.warnai(w);
            let sama = k.animasi("idle")[0].piksel == asli.animasi("idle")[0].piksel;
            assert_eq!(sama, w == Warna::Krem, "{nama}");
        }
        k.warnai(Warna::Krem);
        for nama in [
            "idle",
            "pesta-api",
            "joget-gitar",
            "pintu-masuk",
            "gagal-kutu",
        ] {
            for (a, b) in k.animasi(nama).iter().zip(asli.animasi(nama)) {
                assert!(a.piksel == b.piksel, "{nama}");
            }
        }
    }
}
