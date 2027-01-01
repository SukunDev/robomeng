//! Apakah ada musik atau video yang sedang diputar, ditanyakan ke pemutar lewat D-Bus (MPRIS).
//! Hanya statusnya yang dibaca; judul lagu dan isinya tidak.
//!
//! Yang dibutuhkan hanya dua pertanyaan, jadi protokolnya ditulis langsung di sini.

use std::{
    env, fs,
    io::{self, ErrorKind, Read, Write},
    os::{
        linux::net::SocketAddrExt,
        unix::{
            fs::MetadataExt,
            net::{SocketAddr, UnixStream},
        },
    },
    time::Duration,
};

/// Seberapa sering pemutar ditanyai.
pub const JEDA_PERIKSA: Duration = Duration::from_millis(1_500);
const BATAS_TUNGGU: Duration = Duration::from_millis(500);
/// Jawaban lebih besar dari ini tidak wajar untuk pertanyaan kita.
const BALASAN_MAKS: usize = 1 << 20;
const AWALAN_PEMUTAR: &str = "org.mpris.MediaPlayer2.";
/// Jeda antarlagu tidak dianggap berhenti.
const KALI_BERHENTI: u32 = 2;

#[derive(Default)]
pub struct Pemantau {
    bus: Option<Bus>,
    main: bool,
    berhenti: u32,
}

impl Pemantau {
    /// Tanyakan sekarang. Bisa menunggu, jadi jangan dipanggil dari utas yang menggambar.
    pub fn periksa(&mut self) -> bool {
        let main = self.tanya().unwrap_or_else(|_| {
            // Bisa jadi ada jawaban yang terlambat; mulai lagi dengan sambungan baru.
            self.bus = None;
            false
        });
        self.olah(main)
    }

    fn olah(&mut self, main: bool) -> bool {
        self.berhenti = if main { 0 } else { self.berhenti + 1 };
        if main || self.berhenti >= KALI_BERHENTI {
            self.main = main;
        }
        self.main
    }

    fn tanya(&mut self) -> io::Result<bool> {
        let bus = match &mut self.bus {
            Some(b) => b,
            None => self.bus.insert(Bus::sambung()?),
        };
        for nama in bus.pemutar()? {
            match bus.sedang_main(&nama) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                // Pemutar ini macet. Jawabannya bisa datang terlambat, jadi sambung ulang sebelum
                // menanyai yang lain.
                Err(_) => *bus = Bus::sambung()?,
            }
        }
        Ok(false)
    }
}

struct Bus {
    aliran: UnixStream,
    serial: u32,
}

fn salah(pesan: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, pesan)
}

impl Bus {
    fn sambung() -> io::Result<Self> {
        let aliran = match alamat().ok_or_else(|| salah("alamat bus tidak dikenal"))? {
            Alamat::Berkas(p) => UnixStream::connect(p)?,
            Alamat::Abstrak(n) => {
                UnixStream::connect_addr(&SocketAddr::from_abstract_name(n.as_bytes())?)?
            }
        };
        aliran.set_read_timeout(Some(BATAS_TUNGGU))?;
        aliran.set_write_timeout(Some(BATAS_TUNGGU))?;
        let mut bus = Self { aliran, serial: 0 };
        let uid = fs::metadata("/proc/self")?.uid().to_string();
        let hex: String = uid.bytes().map(|b| format!("{b:02x}")).collect();
        bus.aliran
            .write_all(format!("\0AUTH EXTERNAL {hex}\r\n").as_bytes())?;
        let mut jawaban = Vec::new();
        while !jawaban.ends_with(b"\r\n") && jawaban.len() < 256 {
            let mut b = [0];
            bus.aliran.read_exact(&mut b)?;
            jawaban.push(b[0]);
        }
        if !jawaban.starts_with(b"OK ") {
            return Err(salah("bus menolak"));
        }
        bus.aliran.write_all(b"BEGIN\r\n")?;
        bus.panggil_bus("Hello")?;
        Ok(bus)
    }

    fn panggil_bus(&mut self, anggota: &str) -> io::Result<Vec<u8>> {
        let bus = "org.freedesktop.DBus";
        self.panggil(bus, "/org/freedesktop/DBus", bus, anggota, &[])?
            .ok_or_else(|| salah("bus menjawab galat"))
    }

    fn pemutar(&mut self) -> io::Result<Vec<String>> {
        let nama = daftar_teks(&self.panggil_bus("ListNames")?);
        let mut nama = nama.ok_or_else(|| salah("daftar nama rusak"))?;
        nama.retain(|n| n.starts_with(AWALAN_PEMUTAR));
        Ok(nama)
    }

    fn sedang_main(&mut self, pemutar: &str) -> io::Result<bool> {
        let isi = self.panggil(
            pemutar,
            "/org/mpris/MediaPlayer2",
            "org.freedesktop.DBus.Properties",
            "Get",
            &["org.mpris.MediaPlayer2.Player", "PlaybackStatus"],
        )?;
        // Pemutar yang baru saja ditutup menjawab galat; anggap tidak memutar.
        Ok(isi.and_then(|i| varian_teks(&i)).as_deref() == Some("Playing"))
    }

    /// `Ok(None)` bila dijawab dengan galat.
    fn panggil(
        &mut self,
        tujuan: &str,
        jalur: &str,
        antarmuka: &str,
        anggota: &str,
        isi: &[&str],
    ) -> io::Result<Option<Vec<u8>>> {
        self.serial += 1;
        let pesan = susun(self.serial, tujuan, jalur, antarmuka, anggota, isi);
        self.aliran.write_all(&pesan)?;
        loop {
            let mut kepala = [0; 16];
            self.aliran.read_exact(&mut kepala)?;
            if kepala[0] != b'l' {
                return Err(salah("urutan byte tidak didukung"));
            }
            let angka = |i: usize| u32_di(&kepala, i).unwrap_or(0) as usize;
            let (panjang_isi, panjang_medan) = (angka(4), angka(12));
            if panjang_isi.max(panjang_medan) > BALASAN_MAKS {
                return Err(salah("balasan terlalu besar"));
            }
            let mut sisa = vec![0; panjang_medan.next_multiple_of(8) + panjang_isi];
            self.aliran.read_exact(&mut sisa)?;
            match kepala[1] {
                2 => return Ok(Some(sisa.split_off(sisa.len() - panjang_isi))),
                3 => return Ok(None),
                // Sinyal, misalnya kabar bahwa nama kita sudah diterima.
                _ => {}
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Alamat {
    Berkas(String),
    Abstrak(String),
}

fn alamat() -> Option<Alamat> {
    if let Ok(a) = env::var("DBUS_SESSION_BUS_ADDRESS") {
        return baca_alamat(&a);
    }
    let folder = env::var("XDG_RUNTIME_DIR").ok()?;
    Some(Alamat::Berkas(format!("{folder}/bus")))
}

fn baca_alamat(alamat: &str) -> Option<Alamat> {
    alamat
        .split(';')
        .filter_map(|a| a.strip_prefix("unix:"))
        .flat_map(|a| a.split(','))
        .find_map(|a| match a.split_once('=')? {
            ("path", p) => Some(Alamat::Berkas(p.into())),
            ("abstract", n) => Some(Alamat::Abstrak(n.into())),
            _ => None,
        })
}

fn rata(b: &mut Vec<u8>, kelipatan: usize) {
    b.resize(b.len().next_multiple_of(kelipatan), 0);
}

fn tulis_teks(b: &mut Vec<u8>, teks: &str) {
    rata(b, 4);
    b.extend((teks.len() as u32).to_le_bytes());
    b.extend(teks.as_bytes());
    b.push(0);
}

/// Pesan panggilan D-Bus yang isinya hanya teks.
fn susun(
    serial: u32,
    tujuan: &str,
    jalur: &str,
    antarmuka: &str,
    anggota: &str,
    isi: &[&str],
) -> Vec<u8> {
    let mut badan = Vec::new();
    isi.iter().for_each(|t| tulis_teks(&mut badan, t));
    // Panggilan; jangan menyalakan pemutar yang belum berjalan; protokol versi 1.
    let mut b = vec![b'l', 1, 2, 1];
    b.extend((badan.len() as u32).to_le_bytes());
    b.extend(serial.to_le_bytes());
    b.extend([0; 4]);
    for (kode, tipe, nilai) in [
        (1, b'o', jalur),
        (2, b's', antarmuka),
        (3, b's', anggota),
        (6, b's', tujuan),
    ] {
        rata(&mut b, 8);
        b.extend([kode, 1, tipe, 0]);
        tulis_teks(&mut b, nilai);
    }
    if !isi.is_empty() {
        rata(&mut b, 8);
        b.extend([8, 1, b'g', 0, isi.len() as u8]);
        b.extend(vec![b's'; isi.len()]);
        b.push(0);
    }
    let panjang = (b.len() - 16) as u32;
    b[12..16].copy_from_slice(&panjang.to_le_bytes());
    rata(&mut b, 8);
    b.extend(badan);
    b
}

fn u32_di(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// Teks di `i`, dan letak sesudahnya.
fn teks_di(b: &[u8], i: usize) -> Option<(String, usize)> {
    let i = i.next_multiple_of(4);
    let akhir = i + 4 + u32_di(b, i)? as usize;
    let teks = std::str::from_utf8(b.get(i + 4..akhir)?).ok()?;
    Some((teks.into(), akhir + 1))
}

fn daftar_teks(b: &[u8]) -> Option<Vec<String>> {
    let akhir = 4 + u32_di(b, 0)? as usize;
    let (mut i, mut hasil) = (4, Vec::new());
    while i < akhir {
        let (teks, lanjut) = teks_di(b, i)?;
        hasil.push(teks);
        i = lanjut;
    }
    Some(hasil)
}

fn varian_teks(b: &[u8]) -> Option<String> {
    (b.get(..3)? == [1, b's', 0])
        .then(|| teks_di(b, 3))?
        .map(|t| t.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alamat_bus_terbaca() {
        let berkas = |p: &str| Some(Alamat::Berkas(p.into()));
        assert_eq!(
            baca_alamat("unix:path=/run/user/1000/bus,guid=ab"),
            berkas("/run/user/1000/bus")
        );
        assert_eq!(baca_alamat("tcp:host=a;unix:path=/b"), berkas("/b"));
        assert_eq!(
            baca_alamat("unix:abstract=/tmp/x"),
            Some(Alamat::Abstrak("/tmp/x".into()))
        );
        assert_eq!(baca_alamat("tcp:host=a"), None);
    }

    #[test]
    fn pesan_sesuai_protokol() {
        let p = susun(7, "a.b", "/c", "d.e", "Get", &["xy", "z"]);
        assert_eq!(&p[..4], [b'l', 1, 2, 1]);
        assert_eq!(
            u32_di(&p, 4),
            Some(14),
            "dua teks, yang kedua dirapatkan ke 4"
        );
        assert_eq!(u32_di(&p, 8), Some(7));
        let isi = 16 + (u32_di(&p, 12).unwrap() as usize).next_multiple_of(8);
        assert_eq!(p.len(), isi + 14);
        assert_eq!(teks_di(&p[isi..], 0), Some(("xy".into(), 7)));
        assert_eq!(teks_di(&p[isi..], 7), Some(("z".into(), 14)));
    }

    #[test]
    fn balasan_rusak_tidak_membuat_panik() {
        let mut daftar = vec![0; 4];
        tulis_teks(&mut daftar, "org.mpris.MediaPlayer2.x");
        tulis_teks(&mut daftar, "b");
        let panjang = daftar.len() as u32 - 4;
        daftar[..4].copy_from_slice(&panjang.to_le_bytes());
        let hasil = daftar_teks(&daftar).unwrap();
        assert_eq!(hasil, ["org.mpris.MediaPlayer2.x", "b"]);
        for n in 0..daftar.len() - 1 {
            assert_eq!(daftar_teks(&daftar[..n]), None);
        }
        let mut varian = vec![1, b's', 0];
        tulis_teks(&mut varian, "Playing");
        assert_eq!(varian_teks(&varian).as_deref(), Some("Playing"));
        assert_eq!(varian_teks(&varian[..8]), None);
        assert_eq!(varian_teks(&[1, b'u', 0, 0, 1, 0, 0, 0]), None);
    }

    #[test]
    fn jeda_antarlagu_diabaikan() {
        let mut p = Pemantau::default();
        let hasil: Vec<_> = [false, true, false, true, false, false]
            .map(|m| p.olah(m))
            .into();
        assert_eq!(hasil, [false, true, true, true, true, false]);
    }
}
