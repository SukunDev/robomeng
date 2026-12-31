mod aplikasi;
mod dunia;
mod hyprland;
mod kendali;
mod layar;
mod musik;
mod pc;
mod pet;
mod sprite;
mod waktu;

use std::{env, error::Error, ffi::OsString, path::PathBuf, process::ExitCode, time::Duration};

use pet::Pet;
use sprite::Karakter;

/// Sisi pet di layar, dalam piksel, bila `--skala` tidak diisi.
const UKURAN_TAMPIL: u32 = 128;

/// Rata-rata jarak antar intipan, dalam detik, bila `--intip` tidak diisi.
const JEDA_INTIP: u64 = 180;

/// Lama PC tidak disentuh sampai pet tidur, dalam detik, bila `--tidur` tidak diisi.
const JEDA_TIDUR: u64 = 180;

/// Rata-rata jarak antar permainan dengan bar dan jendela, dalam detik, bila `--main` tidak diisi.
const JEDA_MAIN: u64 = 300;

/// Rata-rata jarak antar gangguan saat pengguna bekerja, dalam detik, bila `--ganggu` tidak diisi.
const JEDA_GANGGU: u64 = 600;

const BANTUAN: &str = "\
robomeng: pet pixel art untuk desktop Wayland

Pemakaian: robomeng [opsi]
  --karakter <folder>  folder berisi sprite.png dan sprite.json
  --skala <1-16>       kelipatan ukuran gambar (bawaan: tampil 128 piksel)
  --intip <detik>      rata-rata jarak antar intipan ke depan jendela (bawaan: 180, 0 = mati)
  --main <detik>       rata-rata jarak antar permainan dengan bar dan jendela (bawaan: 300, 0 = mati)
  --ganggu <detik>     rata-rata jarak antar gangguan saat Anda bekerja (bawaan: 600, 0 = mati)
  --tidur <detik>      pet tidur bila PC tidak disentuh selama ini (bawaan: 180, 0 = mati)
  --kirim <perintah>   kirim perintah ke pet yang sedang berjalan, lalu selesai:
                       sembunyi, tampil, ganti (sembunyi atau tampil),
                       sukses atau gagal (kabar pekerjaan, misalnya build),
                       atau \"coba <reaksi>\": ganggu, main, panas, kenyang, lemas, musik,
                       koding, gambar, game, baca, malam, pesta
  --bantuan            tampilkan bantuan ini

Hentikan dengan Ctrl+C.";

fn main() -> ExitCode {
    match mulai() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("robomeng: {e}");
            ExitCode::FAILURE
        }
    }
}

fn mulai() -> Result<(), Box<dyn Error>> {
    let mut folder: Option<PathBuf> = None;
    let mut skala: Option<u32> = None;
    let mut jeda_intip = Duration::from_secs(JEDA_INTIP);
    let mut jeda_main = Duration::from_secs(JEDA_MAIN);
    let mut jeda_ganggu = Duration::from_secs(JEDA_GANGGU);
    let mut jeda_tidur = Duration::from_secs(JEDA_TIDUR);
    let mut argumen = env::args_os().skip(1);
    while let Some(a) = argumen.next() {
        match a.to_str() {
            Some("--karakter") => {
                folder = Some(argumen.next().ok_or("--karakter butuh folder")?.into())
            }
            Some("--skala") => {
                let nilai = argumen.next().and_then(|n| n.to_str()?.parse().ok());
                skala = Some(
                    nilai
                        .filter(|n| (1..=16).contains(n))
                        .ok_or("--skala harus angka 1 sampai 16")?,
                );
            }
            Some("--intip") => jeda_intip = detik("--intip", argumen.next())?,
            Some("--main") => jeda_main = detik("--main", argumen.next())?,
            Some("--ganggu") => jeda_ganggu = detik("--ganggu", argumen.next())?,
            Some("--tidur") => jeda_tidur = detik("--tidur", argumen.next())?,
            Some("--kirim") => {
                let perintah = argumen.next().ok_or("--kirim butuh perintah")?;
                return Ok(kendali::kirim(&perintah.to_string_lossy())?);
            }
            Some("--bantuan" | "--help" | "-h") => {
                println!("{BANTUAN}");
                return Ok(());
            }
            _ => return Err(format!("opsi tidak dikenal: {}", a.display()).into()),
        }
    }
    let karakter = match folder {
        Some(f) => Karakter::dari_folder(&f)?,
        None => Karakter::bawaan()?,
    };
    let skala = skala.unwrap_or((UKURAN_TAMPIL / karakter.tinggi).max(1));
    let mut pet = Pet::baru(karakter, jeda_intip);
    pet.atur_jeda_main(jeda_main);
    pet.atur_jeda_ganggu(jeda_ganggu);
    layar::jalankan(pet, skala, jeda_tidur)
}

fn detik(opsi: &str, nilai: Option<OsString>) -> Result<Duration, String> {
    nilai
        .and_then(|n| n.to_str()?.parse().ok())
        .filter(|n| *n <= 86_400)
        .map(Duration::from_secs)
        .ok_or_else(|| format!("{opsi} harus angka 0 sampai 86400"))
}
