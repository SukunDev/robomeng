//! Kejadian acak dari semua arah sekaligus, untuk mencari urutan yang tidak terpikirkan.

use std::time::Duration;

use super::*;
use crate::{aplikasi::Kegiatan, dunia::Jendela, pc::Kondisi};

const BATAS: f64 = 400.0;
const LANGIT: f64 = 230.0;

fn terlihat(p: &Pet) -> bool {
    let isi = p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count();
    isi >= 40 && p.turun() < 28.0 && p.naik() < p.langit + 28.0
}

fn dunia(a: &mut Acak) -> Dunia {
    let jendela = (0..a.antara(0, 3)).map(|id| {
        let atas = a.antara(60, 258) as f64;
        Jendela {
            id,
            kiri: a.antara(0, 300) as f64 - 50.0,
            lebar: a.antara(20, 400) as f64,
            atas,
            bawah: (atas - a.antara(20, 200) as f64).max(0.0),
        }
    });
    Dunia {
        jendela: jendela.collect(),
        bar_kiri: a.antara(0, 1) == 0,
        bar_kanan: a.antara(0, 1) == 0,
        layar_penuh: a.antara(0, 9) == 0,
    }
}

/// Lakukan satu kejadian acak. Mengembalikan `true` bila pet boleh berpindah lapisan seketika.
fn kejadian(p: &mut Pet, a: &mut Acak, kursor: &mut (f64, f64)) -> bool {
    let ya = |a: &mut Acak| a.antara(0, 1) == 0;
    match a.antara(0, 25) {
        0..=3 => p.diklik(),
        4 => p.disentuh(),
        5 => p.diusap(a.antara(0, 60) as f64),
        6 => {
            *kursor = (p.x() + 16.0, p.naik() + 20.0);
            // Dari belakang jendela, pet muncul lewat efek menembus.
            p.mulai_diseret((16.0, 12.0), *kursor);
            return true;
        }
        7..=9 => {
            kursor.0 = (kursor.0 + a.antara(0, 120) as f64 - 60.0).clamp(0.0, BATAS + 32.0);
            kursor.1 = (kursor.1 + a.antara(0, 100) as f64 - 45.0).clamp(0.0, LANGIT + 32.0);
            p.diseret_ke(*kursor);
        }
        10 | 11 => p.dilepas(),
        12 => {
            if ya(a) {
                p.pengguna_pergi();
            } else {
                p.pengguna_kembali(Duration::from_secs(a.antara(0, 3_000)));
            }
        }
        13 => {
            let d = dunia(a);
            p.perbarui_dunia(d);
        }
        14 => {
            if ya(a) {
                p.jendela_dibuka();
            } else {
                p.jendela_ditutup();
            }
        }
        15 => p.perbarui_kondisi(Kondisi {
            cpu_sibuk: ya(a),
            ram_penuh: ya(a),
            baterai_lemah: ya(a),
            jaringan_putus: ya(a),
            dicas: Some(ya(a)),
        }),
        16 if ya(a) => p.kecerahan_berubah(ya(a)),
        16 => p.atur_musik(ya(a)),
        17 => {
            p.atur_kegiatan(ya(a).then_some(Kegiatan::Koding));
            p.atur_waktu(Waktu {
                jam: a.antara(0, 4) as i8,
                menit: 0,
                larut: ya(a),
                pesta: ya(a),
                tahun_baru: ya(a),
                hitung_mundur: ya(a).then_some(14 - a.antara(0, 1) as i8),
                ..Waktu::default()
            });
        }
        18 => p.kabari(if ya(a) {
            Laporan::Sukses
        } else {
            Laporan::Gagal
        }),
        19 => p.coba([Coba::Ganggu, Coba::Main, Coba::Kejar][a.antara(0, 2) as usize]),
        20 => {
            if ya(a) {
                p.sembunyikan();
            } else {
                p.munculkan();
            }
        }
        21 => {
            p.file_datang();
            if ya(a) {
                p.file_dilepas();
            }
            p.file_pergi();
        }
        23 if a.antara(0, 9) == 0 => p.ganti_warna(Warna::SEMUA[a.antara(0, 5) as usize].1),
        23 if ya(a) => p.ganti_aksesori(Aksesori::SEMUA[a.antara(0, 4) as usize].1),
        24 => p.tunjukkan_info(a.antara(0, 23) as i8, a.antara(0, 59) as i8),
        22 => p.digulir(a.antara(0, 12) as f64 - 6.0),
        _ => {
            p.catat_kursor(a.antara(0, 432) as f64, a.antara(0, 100) as f64);
            p.kursor_mendekat(p.x() + 10.0, p.naik() + 10.0);
        }
    }
    false
}

#[test]
fn kejadian_acak_tidak_membuat_pet_macet_atau_melompat() {
    std::thread::scope(|s| {
        for bagian in 0..4 {
            s.spawn(move || (1..=60).filter(|b| b % 4 == bagian).for_each(jalankan));
        }
    });
}

fn jalankan(benih: u64) {
    let mut a = Acak(benih * 7_919);
    let jeda = Duration::from_secs(15);
    let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), jeda, benih);
    p.atur_batas(BATAS, LANGIT);
    p.atur_jeda_main(jeda);
    p.atur_jeda_ganggu(jeda);
    let mut kursor = (0.0, 0.0);
    let periksa = |p: &Pet, sebelum: (bool, bool, Keadaan, f64), boleh: bool| {
        let (depan, tadi, keadaan, x) = sebelum;
        let konteks = || format!("benih {benih}: {keadaan:?} -> {:?}", p.keadaan);
        assert!((0.0..=BATAS).contains(&p.x()), "{}", konteks());
        assert!(p.naik() >= 0.0 && p.naik().is_finite(), "{}", konteks());
        // Bar yang tidak tertutup jendela boleh langsung didekati.
        let ke_bar = p.keadaan == Keadaan::MainBar("bar-dekati");
        if !boleh && !ke_bar && depan != p.di_depan() {
            assert!(!tadi && !terlihat(p), "pindah lapisan: {}", konteks());
        }
        let dipegang = matches!(p.keadaan, Keadaan::Diseret(_));
        if !dipegang && !boleh && (p.x() - x).abs() > 9.0 {
            assert!(!tadi && !terlihat(p), "melompat: {}", konteks());
        }
    };
    let potret = |p: &Pet| (p.di_depan(), terlihat(p), p.keadaan, p.x());
    for _ in 0..350 {
        let sebelum = potret(&p);
        let pijakan = p.bertumpu();
        let boleh = kejadian(&mut p, &mut a, &mut kursor);
        periksa(&p, sebelum, boleh || pijakan);
        for _ in 0..a.antara(1, 90) {
            let sebelum = potret(&p);
            p.maju(POTONGAN);
            periksa(&p, sebelum, false);
            if p.perlu_tahu_tertutup() {
                p.beri_tahu_tertutup(true);
            }
        }
    }
    // Setelah semuanya tenang, pet harus kembali santai.
    p.dilepas();
    p.munculkan();
    p.pengguna_kembali(Duration::ZERO);
    (p.jeda_main, p.jeda_ganggu, p.jeda_intip) = Default::default();
    let mulai = p.waktu;
    while p.keadaan != Keadaan::Diam || p.di_depan() {
        p.maju(POTONGAN);
        p.beri_tahu_tertutup(true);
        let lama = p.waktu - mulai;
        assert!(
            lama < Duration::from_secs(150),
            "benih {benih} macet di {:?}",
            p.keadaan
        );
    }
    assert_eq!((p.turun(), p.naik()), (0.0, 0.0), "benih {benih}");
}
