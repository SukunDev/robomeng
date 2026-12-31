mod aksesori;
mod aplikasi;
mod dunia;
mod hyprland;
mod kendali;
mod layar;
mod musik;
mod opsi;
mod pc;
mod pet;
mod sprite;
mod waktu;
mod warna;

use std::{env, error::Error, process::ExitCode};

use opsi::Opsi;
use pet::Pet;
use sprite::Karakter;
use warna::Warna;

/// Sisi pet di layar, dalam piksel, bila `--skala` tidak diisi.
const UKURAN_TAMPIL: u32 = 128;

const BANTUAN: &str = "\
robomeng: pet pixel art untuk desktop Wayland

Pemakaian: robomeng [opsi]
  --karakter <folder>  folder berisi sprite.png dan sprite.json
  --skala <1-16>       kelipatan ukuran gambar (bawaan: tampil 128 piksel)
  --warna <nama>       krem, hitam, oranye, abu, mint, atau merah-muda
  --aksesori <nama>    tidak, topi, pita, mahkota, atau bunga
  --intip <detik>      rata-rata jarak antar intipan ke depan jendela (bawaan: 180, 0 = mati)
  --main <detik>       rata-rata jarak antar permainan dengan bar dan jendela (bawaan: 300, 0 = mati)
  --ganggu <detik>     rata-rata jarak antar gangguan saat Anda bekerja (bawaan: 600, 0 = mati)
  --tidur <detik>      pet tidur bila PC tidak disentuh selama ini (bawaan: 180, 0 = mati)
  --tanpa <daftar>     matikan reaksi, dipisah koma: pc, musik, kerja, waktu
  --kirim <perintah>   kirim perintah ke pet yang sedang berjalan, lalu selesai:
                       sembunyi, tampil, ganti (sembunyi atau tampil),
                       \"warna <nama>\", \"aksesori <nama>\",
                       \"ingatkan <lama>\" (25 = menit, 90d = detik, 2j = jam),
                       \"ingatkan batal\",
                       info (jam, lalu baterai, CPU, dan RAM),
                       sukses atau gagal (kabar pekerjaan, misalnya build),
                       atau \"coba <reaksi>\": ganggu, main, kejar, panas, kenyang, lemas, musik,
                       koding, gambar, game, baca, malam, pesta, putus
  --bantuan            tampilkan bantuan ini

Opsi yang sama bisa ditulis di ~/.config/robomeng/robomeng.conf, misalnya `ganggu = 0`.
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
    let mut dari_perintah = Vec::new();
    let mut argumen = env::args_os().skip(1);
    while let Some(a) = argumen.next() {
        match a.to_str() {
            Some("--bantuan" | "--help" | "-h") => {
                println!("{BANTUAN}");
                return Ok(());
            }
            Some("--kirim") => {
                let perintah = argumen.next().ok_or("--kirim butuh perintah")?;
                return Ok(kendali::kirim(&perintah.to_string_lossy())?);
            }
            Some(nama) if nama.starts_with("--") => {
                let nilai = argumen
                    .next()
                    .ok_or_else(|| format!("{nama} butuh nilai"))?;
                let nilai = nilai
                    .into_string()
                    .map_err(|_| format!("{nama}: bukan UTF-8"))?;
                dari_perintah.push((nama[2..].to_owned(), nilai));
            }
            _ => return Err(format!("opsi tidak dikenal: {}", a.display()).into()),
        }
    }
    let mut opsi = Opsi::dari_file()?;
    for (nama, nilai) in dari_perintah {
        opsi.atur(&nama, &nilai)?;
    }
    let mut karakter = match &opsi.karakter {
        Some(f) => Karakter::dari_folder(f)?,
        None => Karakter::bawaan()?,
    };
    if opsi.warna != Warna::default() {
        karakter.warnai(opsi.warna);
    }
    karakter.pasang(opsi.aksesori);
    let skala = opsi
        .skala
        .unwrap_or((UKURAN_TAMPIL / karakter.tinggi).max(1));
    let mut pet = Pet::baru(karakter, opsi.intip);
    pet.atur_jeda_main(opsi.main);
    pet.atur_jeda_ganggu(opsi.ganggu);
    layar::jalankan(pet, skala, &opsi)
}
