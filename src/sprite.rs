//! Membaca paket karakter: spritesheet PNG dan data JSON hasil ekspor Aseprite.

use std::{collections::HashMap, error::Error, fs, io::Cursor, path::Path, time::Duration};

use serde::Deserialize;

use crate::{
    aksesori::{Aksesori, Kepala},
    pet::Tembus,
    warna::Warna,
};

/// Satu gambar siap tampil: ARGB8888 premultiplied, urutan byte B, G, R, A.
pub struct Frame {
    pub piksel: Vec<u8>,
    pub durasi: Duration,
}

pub struct Karakter {
    pub lebar: u32,
    pub tinggi: u32,
    frame: Vec<Frame>,
    animasi: HashMap<String, (usize, usize)>,
    warna: Warna,
    /// Letak kepala tiap frame; kosong bila karakternya tidak menyediakannya.
    kepala: Vec<Option<Kepala>>,
    aksesori: Aksesori,
    /// Piksel asli di balik aksesori: nomor frame, letak bytenya, dan warnanya.
    tertutup: Vec<(u32, u32, [u8; 4])>,
}

#[derive(Deserialize)]
struct Atlas {
    frames: Vec<AtlasFrame>,
    meta: Meta,
}

#[derive(Deserialize)]
struct AtlasFrame {
    frame: Kotak,
    duration: u64,
}

#[derive(Deserialize)]
struct Kotak {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

#[derive(Deserialize)]
struct Meta {
    #[serde(rename = "frameTags")]
    tag: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
    from: usize,
    to: usize,
}

impl Karakter {
    /// Karakter bawaan yang ikut tertanam di program.
    pub fn bawaan() -> Result<Self, Box<dyn Error>> {
        let mut k = Self::dari_data(
            include_bytes!("../assets/karakter/robot-kucing/sprite.png"),
            include_str!("../assets/karakter/robot-kucing/sprite.json"),
        )?;
        k.letakkan_kepala(include_str!("../assets/karakter/robot-kucing/kepala.json"))?;
        Ok(k)
    }

    fn letakkan_kepala(&mut self, json: &str) -> Result<(), Box<dyn Error>> {
        self.kepala = serde_json::from_str(json)?;
        if self.kepala.len() != self.frame.len() {
            return Err("isi kepala.json tidak sebanyak frame".into());
        }
        if self.kepala.iter().flatten().any(|k| k.2 < 1) {
            return Err("lebar kepala di kepala.json tidak boleh nol".into());
        }
        Ok(())
    }

    /// Folder berisi `sprite.png` dan `sprite.json`, dan `kepala.json` bila bisa memakai aksesori.
    pub fn dari_folder(folder: &Path) -> Result<Self, Box<dyn Error>> {
        let baca = |nama: &str| {
            let path = folder.join(nama);
            fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let mut k = Self::dari_data(
            &baca("sprite.png")?,
            std::str::from_utf8(&baca("sprite.json")?)?,
        )?;
        if folder.join("kepala.json").exists() {
            k.letakkan_kepala(std::str::from_utf8(&baca("kepala.json")?)?)?;
        }
        Ok(k)
    }

    fn dari_data(gambar: &[u8], json: &str) -> Result<Self, Box<dyn Error>> {
        let atlas: Atlas = serde_json::from_str(json)?;

        let mut dekoder = png::Decoder::new(Cursor::new(gambar));
        dekoder.set_transformations(
            png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
        );
        let mut pembaca = dekoder.read_info()?;
        let mut rgba = vec![0; pembaca.output_buffer_size().ok_or("gambar terlalu besar")?];
        let info = pembaca.next_frame(&mut rgba)?;
        if info.color_type != png::ColorType::Rgba {
            return Err("sprite.png harus berwarna RGBA".into());
        }

        let pertama = &atlas
            .frames
            .first()
            .ok_or("sprite.json tidak punya frame")?
            .frame;
        let (lebar, tinggi) = (pertama.w, pertama.h);
        if lebar == 0 || tinggi == 0 {
            return Err("ukuran frame tidak boleh nol".into());
        }

        let mut frame = Vec::with_capacity(atlas.frames.len());
        for f in &atlas.frames {
            let k = &f.frame;
            let muat = |awal: u32, panjang: u32, batas: u32| {
                awal.checked_add(panjang)
                    .is_some_and(|akhir| akhir <= batas)
            };
            if (k.w, k.h) != (lebar, tinggi) {
                return Err("semua frame harus berukuran sama".into());
            }
            if !muat(k.x, k.w, info.width) || !muat(k.y, k.h, info.height) {
                return Err("frame berada di luar sprite.png".into());
            }
            let mut piksel = Vec::with_capacity((lebar * tinggi * 4) as usize);
            for y in k.y..k.y + k.h {
                let awal = y as usize * info.line_size + k.x as usize * 4;
                for p in rgba[awal..awal + k.w as usize * 4].as_chunks::<4>().0 {
                    let kali = |c: u8| (c as u16 * p[3] as u16 / 255) as u8;
                    piksel.extend([kali(p[2]), kali(p[1]), kali(p[0]), p[3]]);
                }
            }
            frame.push(Frame {
                piksel,
                durasi: Duration::from_millis(f.duration.max(1)),
            });
        }

        let mut animasi = HashMap::new();
        for t in atlas.meta.tag {
            if t.from > t.to || t.to >= frame.len() {
                return Err(format!("rentang animasi '{}' tidak valid", t.name).into());
            }
            animasi.insert(t.name, (t.from, t.to));
        }
        if !animasi.contains_key("idle") {
            return Err("karakter harus punya animasi 'idle'".into());
        }
        Ok(Self {
            lebar,
            tinggi,
            frame,
            animasi,
            warna: Warna::default(),
            kepala: Vec::new(),
            aksesori: Aksesori::default(),
            tertutup: Vec::new(),
        })
    }

    /// Ganti warna bulunya. Karakter yang tidak memakai palet robot kucing tidak berubah.
    pub fn warnai(&mut self, baru: Warna) {
        // Yang di balik aksesori juga harus ikut berganti.
        let aksesori = self.aksesori;
        self.pasang(Aksesori::Tidak);
        for f in &mut self.frame {
            self.warna.tukar(baru, &mut f.piksel);
        }
        self.warna = baru;
        self.pasang(aksesori);
    }

    /// Pasang hiasan kepala, menggantikan yang lama.
    pub fn pasang(&mut self, baru: Aksesori) {
        for (n, i, asli) in self.tertutup.drain(..).rev() {
            let i = i as usize;
            self.frame[n as usize].piksel[i..i + 4].copy_from_slice(&asli);
        }
        self.aksesori = baru;
        let (lebar, tinggi) = (self.lebar as i32, self.tinggi as i32);
        for (n, kepala) in self.kepala.iter().enumerate() {
            let Some(kepala) = kepala else {
                continue;
            };
            for (x, y, warna) in baru.titik(*kepala) {
                if !(0..lebar).contains(&x) || !(0..tinggi).contains(&y) {
                    continue;
                }
                let i = ((y * lebar + x) * 4) as usize;
                let p = &mut self.frame[n].piksel[i..i + 4];
                self.tertutup
                    .push((n as u32, i as u32, [p[0], p[1], p[2], p[3]]));
                p.copy_from_slice(&warna);
            }
        }
        self.tertutup.shrink_to_fit();
    }

    /// Warna mata yang terang dan yang redup, dalam urutan byte piksel.
    pub fn warna_mata(&self) -> ([u8; 4], [u8; 4]) {
        self.warna.mata()
    }

    pub fn punya(&self, animasi: &str) -> bool {
        self.animasi.contains_key(animasi)
    }

    /// Frame sebuah animasi. Bila animasinya tidak ada, pakai `idle`.
    pub fn animasi(&self, nama: &str) -> &[Frame] {
        let (dari, sampai) = self.animasi.get(nama).unwrap_or(&self.animasi["idle"]);
        &self.frame[*dari..=*sampai]
    }
}

/// Sudut yang dibulatkan, supaya gambar tidak diperbarui untuk perubahan yang tidak terlihat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SudutBulat(i32);

impl SudutBulat {
    /// Kira-kira satu piksel layar di ujung badan.
    const PER_RADIAN: f64 = 128.0;

    pub fn dari(radian: f64) -> Self {
        Self((radian * Self::PER_RADIAN).round() as i32)
    }

    fn radian(self) -> f64 {
        f64::from(self.0) / Self::PER_RADIAN
    }
}

/// Letak dan bentuk pet di kanvas, dalam piksel layar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letak {
    /// Sudut kiri atas sprite yang belum berubah bentuk.
    pub x: i32,
    pub y: i32,
    pub skala: i32,
    pub cermin: bool,
    /// Tinggi setelah diregangkan.
    pub tinggi: i32,
    /// Putaran mengelilingi tumpuan. Jangan pernah menggantinya dengan skew.
    pub sudut: SudutBulat,
    /// Telapak tetap di tempatnya; hanya untuk gambar `gantung-*`.
    pub kunci_telapak: bool,
    /// Baris yang diam, dari atas sprite.
    pub tumpuan: i32,
}

// Letak lengan pada gambar `gantung-*`, dalam piksel sprite. Lengannya di luar kepala.
const LENGAN_DARI_TENGAH: f64 = 11.5;
const PERGELANGAN: f64 = 5.0;
const BAHU: f64 = 17.0;

/// Lukis sprite ke kanvas kosong tanpa dihaluskan, sambil meregangkan dan memutarnya.
/// Bagian yang keluar dari kanvas dipotong.
pub fn lukis(
    sumber: &[u8],
    (lebar, tinggi): (i32, i32),
    kanvas: &mut [u8],
    lebar_kanvas: usize,
    l: Letak,
) {
    let asli = tinggi * l.skala;
    let regang = f64::from(l.tinggi) / f64::from(asli);
    // Lebar mengimbangi tinggi, tetapi lebih sedikit, supaya kepalanya tidak tampak membengkak.
    let melebar = 1.0 + (1.0 / regang - 1.0) * 0.6;
    let tengah = f64::from(lebar * l.skala) / 2.0;
    let tumpuan = f64::from(l.tumpuan);
    let ke_sprite = |v: f64, batas: i32| {
        // Nilai negatif harus ditolak dulu, karena `as` membulatkannya ke nol.
        let v = (v >= 0.0).then_some((v / f64::from(l.skala)) as i32)?;
        (v < batas).then_some(v as usize)
    };
    // Kanvas bisa selebar layar; cukup periksa kolom yang mungkin terisi.
    let luas = lebar * l.skala / 2;
    let batas = |x: i32| x.clamp(0, lebar_kanvas as i32) as usize;
    let kolom = batas(l.x - luas)..batas(l.x + lebar * l.skala + luas);
    let (sin, cos) = l.sudut.radian().sin_cos();
    let asal_kolom = |tegak_x: f64| {
        let sx = ke_sprite(tengah + tegak_x / melebar, lebar)?;
        Some(if l.cermin {
            lebar as usize - 1 - sx
        } else {
            sx
        })
    };
    if sin == 0.0 {
        // Tegak: asal tiap kolom sama di semua baris. Ini yang paling sering terjadi.
        let asal: Vec<_> = kolom
            .clone()
            .map(|x| asal_kolom(f64::from(x as i32 - l.x) + 0.5 - tengah))
            .collect();
        for (y, baris) in kanvas.chunks_exact_mut(lebar_kanvas * 4).enumerate() {
            let dy = f64::from(y as i32 - l.y) + 0.5 - tumpuan;
            let Some(sy) = ke_sprite(tumpuan + dy / regang, tinggi) else {
                continue;
            };
            let piksel = &mut baris.as_chunks_mut::<4>().0[kolom.clone()];
            for (p, sx) in piksel.iter_mut().zip(&asal) {
                if let Some(sx) = sx {
                    p.copy_from_slice(&sumber[(sy * lebar as usize + sx) * 4..][..4]);
                }
            }
        }
        return;
    }
    for (y, baris) in kanvas.chunks_exact_mut(lebar_kanvas * 4).enumerate() {
        let dy = f64::from(y as i32 - l.y) + 0.5 - tumpuan;
        let piksel = &mut baris.as_chunks_mut::<4>().0[kolom.clone()];
        for (x, p) in kolom.clone().zip(piksel) {
            let dx = f64::from(x as i32 - l.x) + 0.5 - tengah;
            // Putar balik ke posisi tegak, lalu cari piksel asalnya.
            let (tegak_x, mut tegak_y) = (dx * cos - dy * sin, dx * sin + dy * cos);
            if l.kunci_telapak && tegak_x.abs() > LENGAN_DARI_TENGAH * f64::from(l.skala) {
                // Telapak tetap di tepi; lengannya yang memanjang atau memendek.
                let baris = (tumpuan + tegak_y) / f64::from(l.skala);
                let kunci = ((BAHU - baris) / (BAHU - PERGELANGAN)).clamp(0.0, 1.0);
                tegak_y -= tegak_x * sin * kunci;
            }
            let sy = ke_sprite(tumpuan + tegak_y / regang, tinggi);
            if let (Some(sx), Some(sy)) = (asal_kolom(tegak_x), sy) {
                p.copy_from_slice(&sumber[(sy * lebar as usize + sx) * 4..][..4]);
            }
        }
    }
}

/// Bagian pet yang masih tersembunyi di balik jendela selagi ia menembus ke depan.
pub struct Tirai<'a> {
    pub cara: Tembus,
    /// Dari 0 sampai 1.
    pub maju: f64,
    /// Bagian tubuh yang dipegang, dalam piksel kanvas.
    pub pusat: (f64, f64),
    /// Jendela yang menutupi pet, dalam piksel kanvas: x, y, lebar, tinggi.
    pub jendela: &'a [(i32, i32, i32, i32)],
}

/// Warna tepi yang menyala, dari yang terluar (B, G, R, A).
const TEPI_TEMBUS: [[u8; 4]; 2] = [[0xff, 0xfd, 0xd2, 0xff], [0xf0, 0xe3, 0x4f, 0xff]];

/// Sembunyikan bagian yang belum menembus. Bagian di luar jendela tidak pernah disentuh, karena
/// sudah terlihat sejak sebelum pet dipegang.
pub fn tembuskan(kanvas: &mut [u8], lebar_kanvas: usize, l: Letak, t: &Tirai) {
    /// Jarak terjauh yang perlu dijangkau, dalam piksel sprite.
    const JANGKAUAN: f64 = 52.0;
    let skala = l.skala;
    let batas = 4.0 + (JANGKAUAN - 4.0) * t.maju.clamp(0.0, 1.0).powf(1.4);
    for (y, baris) in kanvas.chunks_exact_mut(lebar_kanvas * 4).enumerate() {
        let sy = (y as i32 - l.y).div_euclid(skala);
        let py = l.y + sy * skala + skala / 2;
        for (x, p) in baris.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if p[3] == 0 {
                continue;
            }
            let sx = (x as i32 - l.x).div_euclid(skala);
            let px = l.x + sx * skala + skala / 2;
            let di_balik = |&(jx, jy, jw, jh): &(i32, i32, i32, i32)| {
                (jx..jx + jw).contains(&(x as i32)) && (jy..jy + jh).contains(&(y as i32))
            };
            if !t.jendela.iter().any(di_balik) {
                continue;
            }
            let dx = (f64::from(px) - t.pusat.0) / f64::from(skala);
            let dy = (f64::from(py) - t.pusat.1) / f64::from(skala);
            let jauh = match t.cara {
                Tembus::Lingkaran => dx.hypot(dy),
                Tembus::Celah => dy.abs() * 1.25 + (f64::from(sx) * 0.9).sin() * 1.5 + 1.5,
                Tembus::Butiran => dx.hypot(dy) * 0.75 + f64::from(acak(sx, sy)) / 255.0 * 13.0,
            };
            if jauh > batas {
                *p = [0; 4];
            } else if jauh > batas - 1.5 {
                *p = TEPI_TEMBUS[0];
            } else if jauh > batas - 3.0 {
                *p = TEPI_TEMBUS[1];
            }
        }
    }
}

/// Angka acak yang tetap untuk tiap piksel sprite.
fn acak(x: i32, y: i32) -> u8 {
    let n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    ((n ^ (n >> 13)).wrapping_mul(1_274_126_177) >> 24) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karakter_bawaan_terbaca() {
        let k = Karakter::bawaan().unwrap();
        assert_eq!((k.lebar, k.tinggi), (32, 32));
        let idle = k.animasi("idle");
        assert!(idle.len() > 8);
        assert_eq!(idle[0].durasi, Duration::from_millis(1_500));
        assert!(idle.iter().all(|f| f.piksel.len() == 32 * 32 * 4));
        // Pojok transparan, badan tidak.
        assert_eq!(idle[0].piksel[3], 0);
        assert_eq!(idle[0].piksel[(25 * 32 + 15) * 4 + 3], 255);
    }

    #[test]
    fn animasi_yang_tidak_ada_memakai_idle() {
        let k = Karakter::bawaan().unwrap();
        assert_eq!(k.animasi("belum-ada").len(), k.animasi("idle").len());
    }

    #[test]
    fn frame_di_luar_gambar_ditolak() {
        let json = include_str!("../assets/karakter/robot-kucing/sprite.json").replacen(
            "\"x\": 0",
            "\"x\": 9999",
            1,
        );
        let png = include_bytes!("../assets/karakter/robot-kucing/sprite.png");
        assert!(Karakter::dari_data(png, &json).is_err());
    }

    #[test]
    fn walk_terpisah_dari_idle() {
        let k = Karakter::bawaan().unwrap();
        assert!(k.punya("walk") && !k.punya("belum-ada"));
        assert_eq!(k.animasi("walk").len(), 16);
    }

    #[test]
    fn lukis_memperbesar_mencerminkan_dan_memotong() {
        let dasar = Letak {
            x: 0,
            y: 0,
            skala: 2,
            cermin: false,
            tinggi: 2,
            sudut: SudutBulat::default(),
            kunci_telapak: false,
            tumpuan: 2,
        };
        let hasil = |l: Letak| {
            let mut kanvas = vec![0; 6 * 2 * 4];
            lukis(&[1, 1, 1, 1, 2, 2, 2, 2], (2, 1), &mut kanvas, 6, l);
            kanvas.chunks(4).map(|p| p[0]).collect::<Vec<_>>()
        };
        let kanan = Letak { x: 1, ..dasar };
        assert_eq!(hasil(kanan), [0, 1, 1, 2, 2, 0, 0, 1, 1, 2, 2, 0]);
        let cermin = Letak {
            x: 4,
            cermin: true,
            ..dasar
        };
        assert_eq!(hasil(cermin), [0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 2, 2]);
        let turun = Letak {
            x: 1,
            y: 1,
            ..dasar
        };
        assert_eq!(hasil(turun), [0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 0]);
        let kiri = Letak { x: -2, ..dasar };
        assert_eq!(hasil(kiri), [2, 2, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0]);
    }

    /// Berayun tidak boleh mengubah bentuk: jarak antar bagian tubuh tetap, tidak seperti skew.
    #[test]
    fn berputar_mempertahankan_bentuk() {
        // Tiga titik pada sprite 32x32: kepala kiri, kepala kanan, dan kaki.
        let titik = [(6, 8), (25, 8), (15, 29)];
        let mut sumber = vec![0; 32 * 32 * 4];
        for (i, (x, y)) in titik.iter().enumerate() {
            sumber[(y * 32 + x) * 4..][..4].fill(i as u8 + 1);
        }
        let letak = |sudut| {
            let mut kanvas = vec![0; 200 * 200 * 4];
            let l = Letak {
                x: 36,
                y: 30,
                skala: 4,
                cermin: false,
                tinggi: 128,
                sudut: SudutBulat(sudut),
                kunci_telapak: false,
                tumpuan: 8,
            };
            lukis(&sumber, (32, 32), &mut kanvas, 200, l);
            [1, 2, 3].map(|i| {
                let isi = kanvas.chunks(4).enumerate().filter(|(_, p)| p[0] == i);
                let isi: Vec<_> = isi.map(|(n, _)| (n % 200, n / 200)).collect();
                let rata = |f: fn(&(usize, usize)) -> usize| {
                    isi.iter().map(f).sum::<usize>() as f64 / isi.len() as f64
                };
                (rata(|p| p.0), rata(|p| p.1))
            })
        };
        let (tegak, miring) = (letak(0), letak(20));
        let jarak = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
        for (a, b) in [(0, 1), (1, 2), (0, 2)] {
            let selisih = jarak(tegak[a], tegak[b]) - jarak(miring[a], miring[b]);
            assert!(selisih.abs() < 1.0, "bentuk berubah {selisih}");
        }
        assert!(miring[2].0 > tegak[2].0 + 10.0, "kaki terayun ke kanan");
        assert!(miring[0].1 > miring[1].1 + 5.0, "kepala ikut miring");
    }

    #[test]
    fn telapak_tetap_di_tepi_saat_berayun() {
        // Telapak kiri dan kanan pada baris 2.
        let mut sumber = vec![0; 32 * 32 * 4];
        for (i, x) in [2, 29].into_iter().enumerate() {
            sumber[(2 * 32 + x) * 4..][..4].fill(i as u8 + 1);
        }
        for sudut in [-20, 0, 20] {
            let mut kanvas = vec![0; 200 * 200 * 4];
            let l = Letak {
                x: 36,
                y: 30,
                skala: 4,
                cermin: false,
                tinggi: 128,
                sudut: SudutBulat(sudut),
                kunci_telapak: true,
                tumpuan: 8,
            };
            lukis(&sumber, (32, 32), &mut kanvas, 200, l);
            for telapak in [1, 2] {
                let baris: Vec<_> = (0..200 * 200)
                    .filter(|n| kanvas[n * 4] == telapak)
                    .map(|n| n / 200)
                    .collect();
                let rata = baris.iter().sum::<usize>() as f64 / baris.len() as f64;
                assert!((rata - 39.5).abs() < 1.5, "telapak {telapak} di {rata}");
            }
        }
    }

    #[test]
    fn lukis_meregang_dari_tumpuan() {
        // Sprite 1x4 diperkecil jadi setengah tinggi: kaki tetap di tempat, kepala turun.
        let sumber: Vec<u8> = (1..=4).flat_map(|v| [v; 4]).collect();
        let hasil = |tumpuan| {
            let mut kanvas = vec![0; 4 * 4];
            let l = Letak {
                x: 0,
                y: 0,
                skala: 1,
                cermin: false,
                tinggi: 2,
                sudut: SudutBulat::default(),
                kunci_telapak: false,
                tumpuan,
            };
            lukis(&sumber, (1, 4), &mut kanvas, 1, l);
            kanvas.chunks(4).map(|p| p[0]).collect::<Vec<_>>()
        };
        assert_eq!(hasil(4)[..2], [0, 0]);
        assert_eq!(hasil(4)[3], 4);
        assert_eq!(hasil(0)[2..], [0, 0]);
        assert_eq!(hasil(0)[0], 2);
    }

    #[test]
    fn menembus_dari_kursor_dan_tidak_menyentuh_yang_sudah_terlihat() {
        let l = Letak {
            x: 0,
            y: 0,
            skala: 1,
            cermin: false,
            tinggi: 32,
            sudut: SudutBulat::default(),
            kunci_telapak: false,
            tumpuan: 32,
        };
        // Jendela menutupi 28 baris teratas; kursor memegang kaki di celah bawahnya.
        let jendela = [(0, 0, 32, 28)];
        for cara in [Tembus::Lingkaran, Tembus::Celah, Tembus::Butiran] {
            let mut lalu = 0;
            for maju in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let mut kanvas = vec![9; 32 * 32 * 4];
                let pusat = (16.0, 30.0);
                let t = Tirai {
                    cara,
                    maju,
                    pusat,
                    jendela: &jendela,
                };
                tembuskan(&mut kanvas, 32, l, &t);
                assert!(
                    kanvas[28 * 32 * 4..].iter().all(|b| *b == 9),
                    "celah tidak berubah"
                );
                let tampak = kanvas.chunks(4).filter(|p| p[3] > 0).count();
                assert!(tampak >= lalu, "{cara:?} tidak boleh menghilang lagi");
                lalu = tampak;
                if maju == 0.0 {
                    assert!(tampak < 32 * 9, "{cara:?} belum menembus");
                }
            }
            assert_eq!(lalu, 32 * 32, "{cara:?} akhirnya tampil utuh");
        }
    }
}
