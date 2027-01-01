//! Perilaku pet: kapan diam, berjalan, berekspresi, mengintip, tidur, dan bereaksi pada pengguna.
//! Tidak tahu apa pun soal layar.

mod bermain;
mod ganggu;
mod info;
mod kejar;
mod lapor;
mod makan;
mod sembunyi;
mod suasana;
#[cfg(test)]
mod uji_acak;

use std::{
    collections::HashMap,
    ops::RangeInclusive,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{
    aksesori::Aksesori,
    dunia::Dunia,
    pc::Angka,
    sprite::{Frame, Karakter},
    waktu::Waktu,
    warna::Warna,
};
use bermain::{Pijakan, Rencana};
use kejar::Kursor;
pub use lapor::Laporan;
use makan::Makan;
pub use sembunyi::Coba;
pub use suasana::Suasana;

/// Laju jalan, dalam piksel sprite per detik. Animasi `walk` memundurkan telapak kaki 1 piksel tiap
/// 45 ms, jadi pet harus maju secepat itu supaya kakinya tidak tampak meluncur.
const LAJU_JALAN: f64 = 1.0 / 0.045;
/// Gaya jalan. Langkah kakinya sama, jadi lajunya juga sama.
const GAYA_JALAN: &[&str] = &["walk", "jalan-riang", "jalan-baris", "jalan-malas"];
/// Dua kali lebih cepat dari gaya lain.
const LARI: &str = "jalan-lari";
const JARAK_LARI: f64 = 150.0;
/// Lama setengah putaran `walk`, yaitu satu langkah.
const SATU_LANGKAH: f64 = 0.36;
/// Percepatan roket, dan laju turun dengan payung, dalam piksel sprite (per detik).
const DORONGAN_ROKET: f64 = 900.0;
const LAJU_PAYUNG: f64 = 130.0;
const LAJU_MENAPAK: f64 = 70.0;
const LAMA_MERUNDUK: Duration = Duration::from_millis(440);
const LAMA_MUNCUL_LAGI: Duration = Duration::from_millis(420);
/// Lama satu ayunan saat bergantung di tepi jendela, dalam detik.
const AYUNAN_GANTUNG: f64 = 1.8;
/// Potongan waktu terpanjang untuk menghitung gerak dan pegas.
const POTONGAN: Duration = Duration::from_millis(8);
const LAMA_DIAM_MS: RangeInclusive<u64> = 3_000..=9_000;
/// Selama ada suasana, misalnya kepanasan, pet tidak lama-lama diam biasa.
const LAMA_DIAM_SUASANA_MS: RangeInclusive<u64> = 500..=1_800;
/// Ada kabar yang menunggu disampaikan.
const LAMA_DIAM_KABAR_MS: RangeInclusive<u64> = 200..=500;
const LAMA_EKSPRESI_MS: RangeInclusive<u64> = 1_800..=3_400;
/// Pengguna yang pergi selama ini disambut saat kembali.
const LAMA_PERGI: Duration = Duration::from_secs(20 * 60);
/// Seberapa lama satu gaya tidur sebelum berganti.
const LAMA_TIDUR: Duration = Duration::from_secs(20);
/// Jarak jalan terpendek, dalam piksel sprite.
const JARAK_MIN: f64 = 24.0;
/// Yang muncul sendiri saat santai. Sisanya disimpan untuk reaksi terhadap kejadian.
const EKSPRESI_SANTAI: [&str; 8] = [
    "senang",
    "tertawa",
    "kedip-mata",
    "berbinar",
    "ngantuk",
    "lirik-kiri",
    "lirik-kanan",
    "lirik-atas",
];
/// Kegiatan kecil dengan seluruh badan, juga saat santai.
const KEGIATAN_SANTAI: &[&str] = &[
    "santai-bola",
    "santai-gelembung",
    "santai-kupu",
    "santai-siram",
    "santai-senam",
    "santai-pancing",
    "santai-layang",
    "santai-harta",
];
// Tiap interaksi punya beberapa animasi yang dipilih acak; lihat aturan di CLAUDE.md.
const SAAT_DIKLIK: &[&str] = &["senang", "tertawa", "kedip-mata"];
const SAAT_DISENTUH: &[&str] = &["lirik-atas", "kaget", "senang"];
const SAAT_KESAL: &[&str] = &["kesal", "kesal-hentak", "kesal-buang-muka"];
const SAAT_PUSING: &[&str] = &["pusing", "pusing-oleng", "pusing-bintang"];
const SAAT_CINTA: &[&str] = &["cinta", "cinta-melayang", "cinta-malu"];
const SAAT_MENGANTUK: &[&str] = &["ngantuk", "ngantuk-angguk", "ngantuk-nguap"];
const SAAT_TIDUR: &[&str] = &["tidur", "tidur-duduk", "tidur-mimpi"];
const SAAT_BANGUN: &[&str] = &["kaget", "bangun-regang", "bangun-bingung"];
const SAAT_DIANGKAT: &[&str] = &["angkat-kaget", "angkat-geli", "angkat-pasrah"];
const SAAT_DISERET: &[&str] = &[
    "seret-gantung",
    "seret-panik",
    "seret-senang",
    "seret-ngambek",
    "seret-takut-tinggi",
];
const SAAT_JATUH: &[&str] = &["jatuh-panik", "jatuh-terbang", "jatuh-pasrah"];
const MENDARAT_PELAN: &[&str] = &["darat-gaya", "darat-gepeng", "tertawa"];
const MENDARAT_KERAS: &[&str] = &["darat-gepeng", "darat-pusing", "darat-gaya"];
/// Diputar menurut gerakan seretan, bukan dipilih acak.
const TERAYUN: &str = "seret-ayun";
const DIKOCOK: &str = "seret-pusing";

/// Cara pindah dari belakang ke depan jendela. `intip` langsung bersembunyi lagi.
const KE_DEPAN: &[&str] = &[
    "intip",
    "muncul-panjat",
    "payung",
    "pintu-masuk",
    "portal-masuk",
];
/// Yang dilakukan setelah muncul utuh di depan jendela.
const DI_DEPAN: &[&str] = &["sapa-lambai", "darat-gaya", "berbinar"];
/// Cara pulang dari depan ke belakang jendela.
const KE_BELAKANG: &[&str] = &["roket-masuk", "pintu-masuk", "portal-masuk", "asap-masuk"];

/// Animasi muncul di sisi lain, pasangan dari animasi masuknya.
fn pasangan(masuk: &str) -> &'static str {
    match masuk {
        "pintu-masuk" => "pintu-keluar",
        "portal-masuk" => "portal-keluar",
        _ => "asap-keluar",
    }
}

/// Titik kursor menjepit kepala, dari sudut kiri atas pet, dibanding lebar dan tingginya.
const TENGKUK: (f64, f64) = (0.5, 0.08);

const LAMA_SERET_MS: RangeInclusive<u64> = 1_500..=3_500;
// Kecepatan dalam piksel sprite per detik.
const GRAVITASI: f64 = 1_700.0;
const LAJU_JATUH_MAKS: f64 = 1_100.0;
const LAJU_LEMPAR_MAKS: f64 = 480.0;
/// Benturan secepat ini atau lebih membuat pet gepeng maksimal.
const LAJU_BENTUR_KERAS: f64 = 800.0;
const LAJU_AYUN: f64 = 60.0;
const LAJU_PANTUL: f64 = 170.0;
/// Jatuh dari ketinggian di atas ini (piksel sprite) dianggap keras.
const TINGGI_KERAS: f64 = 60.0;
/// Balik arah sebanyak ini saat diseret membuat pet pusing.
const KOCOKAN_PUSING: u32 = 6;
/// Untuk keadaan yang diakhiri oleh gerakannya sendiri, bukan oleh waktu.
const SELAMANYA: Duration = Duration::from_secs(3_600);
/// Tanpa kabar selama ini, kursor dianggap berhenti walau pet masih dipegang.
const SERETAN_DIAM: Duration = Duration::from_millis(50);
const JEDA_KOCOK: Duration = Duration::from_millis(700);

/// Klik yang berjarak kurang dari ini dihitung beruntun.
const JEDA_KLIK: Duration = Duration::from_millis(1_200);
/// Klik beruntun sebanyak ini dianggap spam.
const KLIK_SPAM: u32 = 4;
/// Spam berikutnya dalam waktu ini membuat pet pusing, bukan kesal.
const INGAT_SPAM: Duration = Duration::from_secs(60);
/// Reaksi klik tampil paling sedikit selama ini sebelum naik ke tingkat berikutnya.
const REAKSI_KLIK_MIN_MS: u64 = 900;
/// Panjang usapan, dalam piksel sprite, sampai pet merasa disayang.
const USAPAN_CINTA: f64 = 90.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Keadaan {
    Diam,
    Ekspresi(&'static str),
    Jalan {
        tujuan: f64,
    },
    /// Bersiap mengejar kursor.
    Mengintai(&'static str),
    Mengejar,
    /// Turun ke bawah tepi layar, di belakang jendela.
    Merunduk(&'static str),
    /// `intip` atau `muncul-panjat`: muncul dari bawah tepi layar, di depan jendela.
    Muncul(&'static str),
    /// Berdiri di depan jendela atas kemauan sendiri.
    Tampil(&'static str),
    /// Menghilang lewat pintu, portal, atau asap, atau menyalakan roket. Diakhiri gambar kosong,
    /// kecuali roket.
    Masuk(&'static str),
    /// Muncul di lapisan tujuan, diawali gambar kosong.
    Keluar(&'static str),
    /// Melesat ke atas sampai keluar dari layar, di depan jendela.
    Roket,
    /// Jatuh dari atas layar, di belakang jendela.
    DariLangit,
    /// Turun pelan dari atas layar, di depan jendela.
    Payung,
    /// Naik ke tempat semula, di belakang jendela.
    MunculLagi,
    /// Bermain dengan bar di lantai.
    MainBar(&'static str),
    Memanjat {
        tujuan: f64,
    },
    DiAtasBar(&'static str),
    Merosot,
    /// Turun dari atas layar ke tepi atas jendela, lalu duduk atau bergantung di sana.
    TurunKeTepi,
    Bertengger(&'static str),
    /// Berdiri di tepi atas jendela.
    DiTepi(&'static str),
    /// `tujuan` diukur dari kiri jendela, supaya ikut terbawa bila jendelanya digeser.
    JalanDiTepi {
        nama: &'static str,
        tujuan: f64,
    },
    /// Mencari perhatian pengguna yang sedang bekerja.
    Mengganggu(&'static str),
    /// Berhenti mengganggu: puas karena ditanggapi, atau kesal karena dicuekin.
    SelesaiGanggu(&'static str),
    /// Mukanya menampilkan jam atau keadaan PC.
    Info(&'static str),
    /// Tidak terlihat sampai dipanggil lagi.
    Sembunyi,
    Tidur(&'static str),
    Diseret(&'static str),
    Jatuh(&'static str),
    Mendarat(&'static str),
}

/// Gerak pet selama diseret dan jatuh. Kecepatan dalam piksel sprite per detik.
#[derive(Default)]
struct Gerak {
    /// Kursor yang memegang pet: jarak dari kiri layar dan dari lantai, dalam piksel sprite.
    kursor: (f64, f64),
    /// Titik pada tubuh pet yang dipegang, dari sudut kiri atasnya. Bergeser ke `TENGKUK`.
    pegangan: (Pegas, Pegas),
    vx: f64,
    /// Positif berarti naik.
    vy: f64,
    terakhir: Duration,
    kocokan: u32,
    kocokan_terakhir: Duration,
    puncak: f64,
    /// Dilepas atau dilempar pengguna, jadi boleh mendarat di atas jendela.
    dari_pengguna: bool,
    sudah_memantul: bool,
}

/// Nilai yang ditarik ke `tujuan` dan berayun sebelum berhenti.
#[derive(Default)]
struct Pegas {
    nilai: f64,
    laju: f64,
}

impl Pegas {
    fn maju(&mut self, tujuan: f64, kaku: f64, redam: f64, detik: f64) {
        self.laju += ((tujuan - self.nilai) * kaku - self.laju * redam) * detik;
        self.nilai += self.laju * detik;
    }

    fn bergerak(&self, tujuan: f64) -> bool {
        (self.nilai - tujuan).abs() > 0.004 || self.laju.abs() > 0.05
    }
}

/// Perubahan bentuk yang dihitung terus-menerus di atas gambar sprite, supaya gerakannya halus.
#[derive(Clone, Copy, Debug)]
pub struct Bentuk {
    /// Tinggi dibanding aslinya. Lebarnya menyesuaikan kebalikannya.
    pub regang: f64,
    /// Ayunan kaku mengelilingi tumpuan, dalam radian. Positif berarti bagian bawah ke kanan.
    pub sudut: f64,
    /// Telapak tetap di tepi jendela selama badan berayun.
    pub kunci_telapak: bool,
    /// Baris yang diam, dalam piksel sprite dari atas: kaki, atau titik yang dipegang.
    pub tumpuan: f64,
}

/// Cara pet menembus jendela saat ditarik ke depan. Selalu mulai dari bagian yang dipegang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tembus {
    /// Lingkaran yang membesar.
    Lingkaran,
    /// Celah yang terbuka ke atas dan ke bawah, dengan tepi bergelombang.
    Celah,
    /// Butiran yang berkumpul dari sana ke luar.
    Butiran,
}

const CARA_TEMBUS: [Tembus; 3] = [Tembus::Lingkaran, Tembus::Celah, Tembus::Butiran];
const LAMA_TEMBUS: f64 = 0.42;

/// Arah kursor dilihat dari pet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arah {
    Kiri,
    Kanan,
    Atas,
}

impl Arah {
    /// `dx` dan `dy` jarak kursor dari tengah pet, `ukuran` sisi pet. `None` bila kursor di atas pet.
    pub fn dari(dx: i32, dy: i32, ukuran: i32) -> Option<Self> {
        if dx.abs().max(dy.abs()) <= ukuran / 2 {
            None
        } else if -dy > dx.abs() * 2 {
            Some(Self::Atas)
        } else if dx < 0 {
            Some(Self::Kiri)
        } else {
            Some(Self::Kanan)
        }
    }

    fn animasi(self) -> &'static str {
        match self {
            Self::Kiri => "lirik-kiri",
            Self::Kanan => "lirik-kanan",
            Self::Atas => "lirik-atas",
        }
    }
}

/// Seberapa terganggu pet oleh klik beruntun.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum TingkatKlik {
    Senang,
    Kesal,
    Pusing,
}

/// Pengenal kelompok pilihan animasi: isi pertama dan jumlahnya.
type Kelompok = (&'static str, usize);

pub struct Pet {
    karakter: Karakter,
    keadaan: Keadaan,
    /// Waktu sampai keadaan ini perlu diproses lagi.
    sisa: Duration,
    /// Posisi kiri pet dalam piksel sprite, dari 0 sampai `batas`.
    x: f64,
    batas: f64,
    /// Berapa piksel sprite pet terbenam di bawah tepi layar.
    turun: f64,
    /// Berapa piksel sprite pet terangkat dari lantai.
    naik: f64,
    langit: f64,
    gerak: Gerak,
    /// Gepeng (negatif) atau memanjang (positif).
    kenyal: Pegas,
    condong: Pegas,
    /// Lama keadaan sekarang sejak dimulai, dalam detik.
    lama: f64,
    /// Jumlah waktu yang sudah dijalani pet.
    waktu: Duration,
    /// Animasi terakhir tiap kelompok pilihan, supaya tidak terulang berturut-turut.
    varian_terakhir: HashMap<Kelompok, &'static str>,
    hadap_kiri: bool,
    frame: usize,
    sisa_frame: Duration,
    /// Rata-rata jarak antar intipan; nol berarti tidak pernah.
    jeda_intip: Duration,
    menuju_intip: Duration,
    /// Arah yang sedang dilirik saat diam.
    lirik: Option<Arah>,
    klik: u32,
    /// Reaksi klik yang sedang diputar: senang, kesal, atau pusing.
    tingkat_klik: Option<TingkatKlik>,
    /// Animasi kesal atau pusing yang dipertahankan selama spam ini.
    animasi_spam: Option<&'static str>,
    /// Kapan spam sebelumnya berakhir.
    spam_terakhir: Option<Duration>,
    sisa_klik: Duration,
    usapan: f64,
    makan: Option<Makan>,
    /// Putaran roda yang beruntun, dan kapan terakhir.
    gulir: f64,
    gulir_terakhir: Duration,
    /// Reaksi terhadap putaran roda sedang diputar.
    digulir_terus: bool,
    pengguna_pergi: bool,
    menunggu_putusan: bool,
    dunia: Dunia,
    /// Rata-rata jarak antar permainan; nol berarti tidak pernah.
    jeda_main: Duration,
    menuju_main: Duration,
    rencana: Option<Rencana>,
    rencana_terakhir: Option<Rencana>,
    pijakan: Option<Pijakan>,
    /// Rata-rata jarak antar gangguan; nol berarti tidak pernah.
    jeda_ganggu: Duration,
    menuju_ganggu: Duration,
    kursor: Option<Kursor>,
    menuju_kejar: Duration,
    gaya_jalan: &'static str,
    /// Pengguna mendatangi pet selama diganggu.
    ditanggapi: bool,
    /// Suasana yang sedang berlangsung.
    suasana: Vec<Suasana>,
    /// Kabar yang belum disampaikan ke pengguna.
    laporan: Vec<Laporan>,
    /// Tempat pet muncul lagi setelah menghilang.
    pindah: Option<f64>,
    /// Muncul lagi di lapisan yang sama, bukan di depan jendela.
    tetap_di_belakang: bool,
    warna_baru: Option<Warna>,
    aksesori_baru: Option<Aksesori>,
    /// Jam terakhir pengguna diingatkan untuk tidur.
    jam_diingatkan: Option<i8>,
    /// Hitung mundur tahun ini sudah diminta.
    sudah_menghitung: bool,
    waktu_setempat: Waktu,
    /// Suasana yang memang sedang terjadi, terlepas dari yang dicoba pengguna.
    nyata: Vec<Suasana>,
    /// Reaksi yang menunggu ekspresi sekarang selesai.
    reaksi_tertunda: Option<&'static [&'static str]>,
    /// Suasana yang dinyalakan pengguna untuk dicoba.
    dipaksa: Vec<Suasana>,
    /// Pengguna meminta pet bersembunyi.
    sembunyi: bool,
    /// Kabar yang sedang disampaikan; kosong bila pet datang untuk mengganggu.
    melapor: Option<Laporan>,
    dicas: Option<bool>,
    /// Angka CPU, RAM, dan baterai; kosong bila tidak dipantau.
    angka: Option<Angka>,
    urutan_info: usize,
    layar_info: Vec<Frame>,
    dinding_kanan: bool,
    /// Babak bermain yang tersisa.
    sisa_main: u32,
    /// Sedang menembus jendela, dan sudah berapa detik.
    tembus: Option<(Tembus, f64)>,
    tembus_terakhir: Option<Tembus>,
    /// Lapisan tujuan selama pet berpindah.
    ke_depan: bool,
    acak: Acak,
}

impl Pet {
    pub fn baru(karakter: Karakter, jeda_intip: Duration) -> Self {
        let benih = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Self::dengan_benih(karakter, jeda_intip, benih)
    }

    fn dengan_benih(karakter: Karakter, jeda_intip: Duration, benih: u64) -> Self {
        let mut acak = Acak(benih | 1);
        Self {
            keadaan: Keadaan::Diam,
            sisa: acak.lama(LAMA_DIAM_MS),
            x: f64::MAX,
            batas: f64::MAX,
            turun: 0.0,
            naik: 0.0,
            langit: f64::MAX,
            gerak: Gerak::default(),
            kenyal: Pegas::default(),
            condong: Pegas::default(),
            lama: 0.0,
            waktu: Duration::ZERO,
            varian_terakhir: HashMap::new(),
            hadap_kiri: false,
            frame: 0,
            sisa_frame: karakter.animasi("idle")[0].durasi,
            jeda_intip,
            menuju_intip: acak.sekitar(jeda_intip),
            lirik: None,
            klik: 0,
            tingkat_klik: None,
            animasi_spam: None,
            spam_terakhir: None,
            sisa_klik: Duration::ZERO,
            usapan: 0.0,
            makan: None,
            gulir: 0.0,
            gulir_terakhir: Duration::ZERO,
            digulir_terus: false,
            pengguna_pergi: false,
            menunggu_putusan: false,
            dunia: Dunia::default(),
            jeda_main: Duration::ZERO,
            menuju_main: Duration::ZERO,
            rencana: None,
            rencana_terakhir: None,
            pijakan: None,
            jeda_ganggu: Duration::ZERO,
            menuju_ganggu: Duration::ZERO,
            kursor: None,
            menuju_kejar: Duration::ZERO,
            gaya_jalan: "walk",
            ditanggapi: false,
            suasana: Vec::new(),
            laporan: Vec::new(),
            pindah: None,
            tetap_di_belakang: false,
            warna_baru: None,
            aksesori_baru: None,
            jam_diingatkan: None,
            sudah_menghitung: false,
            waktu_setempat: Waktu::default(),
            nyata: Vec::new(),
            reaksi_tertunda: None,
            dipaksa: Vec::new(),
            sembunyi: false,
            melapor: None,
            dicas: None,
            angka: None,
            urutan_info: 0,
            layar_info: Vec::new(),
            dinding_kanan: false,
            sisa_main: 0,
            tembus: None,
            tembus_terakhir: None,
            ke_depan: false,
            acak,
            karakter,
        }
    }

    pub fn atur_jeda_main(&mut self, jeda: Duration) {
        self.jeda_main = jeda;
        self.menuju_main = self.acak.sekitar(jeda);
    }

    pub fn karakter(&self) -> &Karakter {
        &self.karakter
    }

    /// Posisi kiri dalam piksel sprite.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Berapa piksel sprite pet terbenam di bawah tepi layar.
    pub fn turun(&self) -> f64 {
        self.turun
    }

    /// Berapa piksel sprite pet terangkat dari lantai.
    pub fn naik(&self) -> f64 {
        self.naik
    }

    /// Apakah pet sedang tampil di depan jendela.
    pub fn di_depan(&self) -> bool {
        use Keadaan::*;
        match self.keadaan {
            Muncul(_) | Tampil(_) | Roket | Payung | Diseret(_) | Jatuh(_) | Mendarat(_) => true,
            MainBar(_) | Memanjat { .. } | DiAtasBar(_) | Merosot | TurunKeTepi | Bertengger(_) => {
                true
            }
            Mengganggu(_) | SelesaiGanggu(_) | DiTepi(_) | JalanDiTepi { .. } => true,
            Masuk(_) => !self.ke_depan,
            Keluar(_) => self.ke_depan,
            Diam
            | Mengintai(_)
            | Mengejar
            | Ekspresi(_)
            | Jalan { .. }
            | Tidur(_)
            | Merunduk(_)
            | MunculLagi
            | Sembunyi
            | Info(_)
            | DariLangit => false,
        }
    }

    /// Selama pet pindah lapisan atau muncul sendiri di depan, klik harus tembus ke jendela.
    ///
    /// Yang ditaruh pengguna di atas jendela boleh diambil lagi.
    pub fn bisa_disentuh(&self) -> bool {
        self.bisa_bereaksi()
            || self.pijakan.is_some_and(|p| p.ditaruh)
            || matches!(
                self.keadaan,
                Keadaan::Diseret(_) | Keadaan::Jatuh(_) | Keadaan::Mendarat(_) | Keadaan::Info(_)
            )
    }

    /// Pet selesai mendarat di depan jendela dan harus memutuskan cara kembali ke belakang.
    ///
    /// Ditanyakan tepat saat akan pindah, bukan saat mendarat: pengguna bisa berganti workspace di
    /// antaranya.
    pub fn perlu_tahu_tertutup(&self) -> bool {
        self.menunggu_putusan
    }

    /// Bila tertutup jendela, pet pulang dengan animasi. Bila tidak, cukup pindah lapisan karena
    /// tidak ada bedanya di layar.
    pub fn beri_tahu_tertutup(&mut self, tertutup: bool) {
        if !std::mem::take(&mut self.menunggu_putusan) {
            return;
        }
        if tertutup {
            self.pulang();
        } else {
            self.diam();
        }
    }

    fn pulang(&mut self) {
        if self.sembunyi {
            self.menghilang();
            return;
        }
        let nama = self.pilih(KE_BELAKANG);
        self.masuk(nama, false);
    }

    fn masuk(&mut self, nama: &'static str, ke_depan: bool) {
        self.ke_depan = ke_depan;
        self.ganti(Keadaan::Masuk(nama), self.lama_utuh(nama, 0));
    }

    /// Ketinggian yang pasti di luar layar.
    fn di_luar_layar(&self) -> f64 {
        self.langit + f64::from(self.karakter.tinggi) * 1.4
    }

    /// Pet berdiri di lantai dan tidak sedang sibuk, jadi boleh berganti ekspresi.
    fn bisa_bereaksi(&self) -> bool {
        use Keadaan::*;
        matches!(
            self.keadaan,
            Diam | Ekspresi(_) | Jalan { .. } | Tidur(_) | Mengintai(_) | Mengejar
        )
    }

    /// Apakah arah kursor sedang berguna bagi pet.
    pub fn bisa_melirik(&self) -> bool {
        self.keadaan == Keadaan::Diam
    }

    pub fn lirik(&mut self, arah: Option<Arah>) {
        if self.bisa_melirik() && self.lirik != arah {
            self.lirik = arah;
            self.ulang_animasi();
        }
    }

    /// Kursor masuk ke pet: berhenti berjalan supaya bisa disentuh.
    pub fn disentuh(&mut self) {
        self.usapan = 0.0;
        if matches!(self.keadaan, Keadaan::Jalan { .. }) {
            self.bereaksi(SAAT_DISENTUH, 1_500);
        }
    }

    pub fn diklik(&mut self) {
        if self.pijakan.is_some_and(|p| p.ditaruh) {
            self.kenyal.laju = (self.kenyal.laju - 1.8).max(-3.0);
        }
        if !self.bisa_bereaksi() {
            return;
        }
        self.klik += 1;
        self.sisa_klik = JEDA_KLIK;
        self.usapan = 0.0;
        let (Some(sekarang), Keadaan::Ekspresi(nama)) = (self.tingkat_klik, self.keadaan) else {
            self.bereaksi_pada_klik();
            return;
        };
        // Animasinya tidak diganti di tiap klik; badannya saja yang mengeper.
        self.kenyal.laju = (self.kenyal.laju - 1.8).max(-3.0);
        if self.tingkat_sekarang() > sekarang {
            // Naik tingkat begitu putaran animasi yang sekarang selesai.
            let ms = REAKSI_KLIK_MIN_MS.max((self.lama * 1_000.0) as u64);
            let sampai = self.lama_utuh(nama, ms);
            let sisa = sampai.saturating_sub(Duration::from_secs_f64(self.lama));
            self.sisa = self.sisa.min(sisa.max(Duration::from_micros(1)));
        }
    }

    fn tingkat_sekarang(&self) -> TingkatKlik {
        let baru_saja = |t: Duration| self.waktu - t < INGAT_SPAM;
        if self.klik < KLIK_SPAM {
            TingkatKlik::Senang
        } else if self.spam_terakhir.is_some_and(baru_saja) {
            TingkatKlik::Pusing
        } else {
            TingkatKlik::Kesal
        }
    }

    fn bereaksi_pada_klik(&mut self) {
        self.rencana = None;
        let tingkat = self.tingkat_sekarang();
        let (pilihan, ms) = match tingkat {
            TingkatKlik::Senang => (SAAT_DIKLIK, 1_800),
            TingkatKlik::Kesal => (SAAT_KESAL, 2_000),
            TingkatKlik::Pusing => (SAAT_PUSING, 3_000),
        };
        let nama = match self.animasi_spam {
            Some(nama) => nama,
            None => self.pilih(pilihan),
        };
        if tingkat > TingkatKlik::Senang {
            self.animasi_spam = Some(nama);
        }
        self.berekspresi(nama, ms);
        self.tingkat_klik = Some(tingkat);
    }

    /// Reaksi klik selesai satu putaran. Selama pengguna masih mengeklik, animasi yang sama diteruskan,
    /// kecuali saat pertama kali berubah menjadi kesal atau pusing.
    fn lanjut_klik(&mut self, nama: &str) -> bool {
        let Some(tingkat) = self.tingkat_klik.filter(|_| self.klik > 1) else {
            return false;
        };
        if self.tingkat_sekarang() > tingkat {
            self.bereaksi_pada_klik();
            return true;
        }
        // `klik` kembali ke nol begitu pengguna berhenti, jadi di sini ia pasti masih mengeklik.
        self.sisa = self.lama_utuh(nama, 0);
        true
    }

    fn akhiri_klik(&mut self) {
        if self.klik >= KLIK_SPAM {
            self.spam_terakhir = Some(self.waktu);
        }
        self.klik = 0;
        self.animasi_spam = None;
    }

    /// Kursor bergerak di atas pet sejauh `jarak` piksel sprite.
    pub fn diusap(&mut self, jarak: f64) {
        let sudah = matches!(self.keadaan, Keadaan::Ekspresi(n) if SAAT_CINTA.contains(&n));
        if !self.bisa_bereaksi() || sudah || matches!(self.keadaan, Keadaan::Tidur(_)) {
            return;
        }
        self.usapan += jarak;
        if self.usapan >= USAPAN_CINTA {
            self.usapan = 0.0;
            self.akhiri_klik();
            self.bereaksi(SAAT_CINTA, 2_600);
        }
    }

    /// Pet dipegang di `pegangan` (dari sudut kiri atasnya) oleh `kursor` (dari kiri layar dan dari
    /// lantai). Semuanya dalam piksel sprite. Setelah itu badannya berayun sampai kursor berada di
    /// kepalanya, di mana pun ia dipegang.
    pub fn mulai_diseret(&mut self, pegangan: (f64, f64), kursor: (f64, f64)) {
        if !self.bisa_disentuh() {
            return;
        }
        let di = |nilai: f64| Pegas { nilai, laju: 0.0 };
        self.gerak = Gerak {
            kursor,
            pegangan: (di(pegangan.0), di(pegangan.1)),
            terakhir: self.waktu,
            ..Gerak::default()
        };
        self.akhiri_klik();
        self.rencana = None;
        self.pijakan = None;
        self.turun = 0.0;
        self.condong = Pegas::default();
        let nama = self.pilih(SAAT_DIANGKAT);
        self.ganti(Keadaan::Diseret(nama), self.lama_utuh(nama, 0));
        self.kenyal.laju = 4.0;
    }

    /// Pet yang baru dipegang ternyata tertutup jendela: munculkan berangsur, bukan tiba-tiba.
    pub fn mulai_menembus(&mut self) {
        let mut calon = CARA_TEMBUS.to_vec();
        calon.retain(|c| Some(*c) != self.tembus_terakhir);
        let cara = calon[self.acak.antara(0, calon.len() as u64 - 1) as usize];
        self.tembus_terakhir = Some(cara);
        self.tembus = Some((cara, 0.0));
    }

    /// Cara menembus dan kemajuannya, dari 0 sampai 1.
    pub fn menembus(&self) -> Option<(Tembus, f64)> {
        self.tembus.map(|(cara, lama)| (cara, lama / LAMA_TEMBUS))
    }

    /// Kursor yang memegang pet berpindah.
    pub fn diseret_ke(&mut self, kursor: (f64, f64)) {
        let Keadaan::Diseret(nama) = self.keadaan else {
            return;
        };
        let g = &mut self.gerak;
        // Beberapa kejadian bisa datang bersamaan; tunggu sampai kecepatannya bisa dihitung.
        let detik = (self.waktu - g.terakhir).as_secs_f64();
        if detik >= 0.004 {
            let vx = (kursor.0 - g.kursor.0) / detik;
            let vy = (kursor.1 - g.kursor.1) / detik;
            let sebelum = g.vx;
            g.vx = g.vx * 0.6 + vx * 0.4;
            g.vy = g.vy * 0.6 + vy * 0.4;
            g.terakhir = self.waktu;
            g.kursor = kursor;
            if g.vx * sebelum < 0.0 {
                let beruntun = self.waktu - g.kocokan_terakhir < JEDA_KOCOK;
                g.kocokan = if beruntun { g.kocokan + 1 } else { 1 };
                g.kocokan_terakhir = self.waktu;
            }
        }
        // Biarkan animasi baru diangkat selesai dulu.
        if nama == DIKOCOK || SAAT_DIANGKAT.contains(&nama) {
            return;
        }
        if g.kocokan >= KOCOKAN_PUSING {
            g.kocokan = 0;
            self.ganti(Keadaan::Diseret(DIKOCOK), Duration::from_millis(2_500));
        } else if g.vx.abs() > LAJU_AYUN {
            self.hadap_kiri = g.vx < 0.0;
            if nama == TERAYUN {
                self.sisa = Duration::from_millis(250);
            } else {
                self.ganti(Keadaan::Diseret(TERAYUN), Duration::from_millis(250));
            }
        }
    }

    /// Titik pada tubuh pet yang sedang dipegang, dari sudut kiri atasnya.
    #[cfg(test)]
    fn pegangan(&self) -> (f64, f64) {
        let (x, y) = &self.gerak.pegangan;
        (x.nilai, y.nilai)
    }

    /// Geser pegangan ke kepala, lalu letakkan pet di bawah kursor.
    fn menggelantung(&mut self, detik: f64) {
        let sisi = (
            f64::from(self.karakter.lebar),
            f64::from(self.karakter.tinggi),
        );
        let g = &mut self.gerak;
        g.pegangan.0.maju(sisi.0 * TENGKUK.0, 260.0, 21.0, detik);
        // Selama kursor lebih rendah daripada kepala, kaki tetap menapak dan badan tidak terbenam.
        let tengkuk = (sisi.1 * TENGKUK.1).max(sisi.1 - g.kursor.1);
        g.pegangan.1.maju(tengkuk, 260.0, 21.0, detik);
        self.x = (g.kursor.0 - g.pegangan.0.nilai).clamp(0.0, self.batas);
        let naik = g.kursor.1 - (sisi.1 - g.pegangan.1.nilai);
        self.naik = naik.clamp(0.0, self.langit);
        if self.waktu - g.terakhir > SERETAN_DIAM {
            let redam = (-12.0 * detik).exp();
            g.vx *= redam;
            g.vy *= redam;
        }
    }

    pub fn dilepas(&mut self) {
        if !matches!(self.keadaan, Keadaan::Diseret(_)) {
            return;
        }
        if self.naik < 2.0 {
            self.naik = 0.0;
            self.condong = Pegas::default();
            let nama = self.pilih(MENDARAT_PELAN);
            self.ganti(Keadaan::Mendarat(nama), self.lama_utuh(nama, 500));
            return;
        }
        let g = &mut self.gerak;
        // Kursor sudah berhenti sebelum dilepas: jatuh lurus, bukan terlempar.
        if self.waktu - g.terakhir > Duration::from_millis(100) {
            (g.vx, g.vy) = (0.0, 0.0);
        }
        g.vx = g.vx.clamp(-LAJU_LEMPAR_MAKS, LAJU_LEMPAR_MAKS);
        g.vy = g.vy.clamp(-LAJU_LEMPAR_MAKS, LAJU_LEMPAR_MAKS);
        g.puncak = self.naik;
        g.sudah_memantul = false;
        g.dari_pengguna = true;
        let nama = self.pilih(SAAT_JATUH);
        self.ganti(Keadaan::Jatuh(nama), SELAMANYA);
    }

    fn jatuh(&mut self, detik: f64) {
        let g = &mut self.gerak;
        g.vy = (g.vy - GRAVITASI * detik).max(-LAJU_JATUH_MAKS);
        self.x += g.vx * detik;
        let sebelum = self.naik;
        self.naik += g.vy * detik;
        if self.x < 0.0 || self.x > self.batas {
            self.x = self.x.clamp(0.0, self.batas);
            g.vx *= -0.5;
        }
        // Yang memang datang dari atas layar dibiarkan jatuh dari sana.
        if self.naik > self.langit && g.vy > 0.0 {
            self.naik = self.langit;
            g.vy = 0.0;
        }
        g.puncak = g.puncak.max(self.naik);
        if g.dari_pengguna && !self.sembunyi && self.mendarat_di_jendela(sebelum) {
            return;
        }
        let g = &mut self.gerak;
        if self.naik > 0.0 {
            return;
        }
        self.naik = 0.0;
        self.kenyal.laju = (g.vy / LAJU_BENTUR_KERAS).max(-1.0) * 6.0;
        if -g.vy > LAJU_PANTUL && !g.sudah_memantul {
            g.sudah_memantul = true;
            g.vy *= -0.35;
            g.vx *= 0.5;
            return;
        }
        let keras = g.puncak > TINGGI_KERAS;
        if self.sembunyi {
            self.condong = Pegas::default();
            self.menghilang();
            return;
        }
        self.condong = Pegas::default();
        let nama = self.pilih(if keras {
            MENDARAT_KERAS
        } else {
            MENDARAT_PELAN
        });
        self.ganti(Keadaan::Mendarat(nama), self.lama_utuh(nama, 900));
    }

    fn ganti_seretan(&mut self) {
        let nama = self.pilih(SAAT_DISERET);
        let lama = self.acak.lama(LAMA_SERET_MS);
        self.ganti(Keadaan::Diseret(nama), lama);
    }

    /// Pengguna tidak menyentuh PC untuk sementara: mengantuk, lalu tidur.
    pub fn pengguna_pergi(&mut self) {
        self.pengguna_pergi = true;
        if self.bisa_bereaksi() {
            self.bereaksi(SAAT_MENGANTUK, 2_600);
        }
    }

    /// `lama`: sejak kapan PC tidak disentuh.
    pub fn pengguna_kembali(&mut self, lama: Duration) {
        self.pengguna_pergi = false;
        // Sambutan yang terlambat tidak ada artinya.
        if lama >= LAMA_PERGI && !self.sembunyi && !self.dunia.layar_penuh {
            self.antre_lapor(Laporan::Sambutan);
        }
        if matches!(self.keadaan, Keadaan::Tidur(_)) {
            self.bereaksi(SAAT_BANGUN, 1_200);
        }
    }

    fn bereaksi(&mut self, pilihan: &[&'static str], ms: u64) {
        self.rencana = None;
        let nama = self.pilih(pilihan);
        self.berekspresi(nama, ms);
    }

    fn berekspresi(&mut self, nama: &'static str, ms: u64) {
        self.ganti(Keadaan::Ekspresi(nama), self.lama_utuh(nama, ms));
        // Mengeper sedikit, supaya pergantian pose tidak terasa patah.
        self.kenyal.laju -= 1.8;
    }

    /// Pilih satu animasi secara acak, tidak sama dengan yang terakhir dipilih bila ada yang lain.
    fn pilih(&mut self, pilihan: &[&'static str]) -> &'static str {
        let kelompok = (pilihan.first().copied().unwrap_or_default(), pilihan.len());
        let ada = |n: &&&'static str| self.karakter.punya(n);
        let mut calon: Vec<_> = pilihan.iter().filter(ada).copied().collect();
        if calon.len() > 1 {
            calon.retain(|n| self.varian_terakhir.get(&kelompok) != Some(n));
        }
        if calon.is_empty() {
            return "idle";
        }
        let nama = calon[self.acak.antara(0, calon.len() as u64 - 1) as usize];
        self.varian_terakhir.insert(kelompok, nama);
        nama
    }

    /// Paling sedikit `ms`, dibulatkan ke atas supaya animasinya tidak terpotong di tengah.
    fn lama_utuh(&self, nama: &str, ms: u64) -> Duration {
        let sekali: Duration = self.karakter.animasi(nama).iter().map(|f| f.durasi).sum();
        let kali = (ms as f64 / 1_000.0 / sekali.as_secs_f64()).ceil().max(1.0);
        sekali * kali as u32
    }

    /// Gambar saat ini, dan apakah harus dicerminkan. Sprite `walk` digambar menghadap kanan.
    pub fn gambar(&self) -> (&Frame, bool) {
        let menyamping = matches!(
            self.keadaan,
            Keadaan::Jalan { .. }
                | Keadaan::Mengejar
                | Keadaan::Mengintai(_)
                | Keadaan::DiTepi(_)
                | Keadaan::JalanDiTepi { .. }
                | Keadaan::Diseret(TERAYUN)
        );
        let di_dinding = matches!(
            self.keadaan,
            Keadaan::MainBar(_)
                | Keadaan::Memanjat { .. }
                | Keadaan::DiAtasBar(_)
                | Keadaan::Merosot
        );
        let cermin = (self.hadap_kiri && menyamping) || (self.dinding_kanan && di_dinding);
        (&self.animasi()[self.frame], cermin)
    }

    /// Bentuk tubuh saat ini.
    pub fn bentuk(&self) -> Bentuk {
        use Keadaan::*;
        let ayun = |tinggi: f64, periode: f64, t: f64| {
            -tinggi * (0.5 - 0.5 * (t / periode * std::f64::consts::TAU).cos())
        };
        let t = self.waktu.as_secs_f64();
        let dasar = match self.keadaan {
            Tidur(_) => ayun(0.05, 3.6, t),
            Ekspresi(nama) if let Some((regang, _)) = suasana::gerak(nama, self.lama) => regang,
            Diam | Ekspresi(_) | Mendarat(_) | Tampil(_) => ayun(0.03, 2.6, t),
            MainBar(_) | DiAtasBar(_) | Bertengger(_) | SelesaiGanggu(_) => ayun(0.03, 2.0, t),
            Mengganggu(nama) => self.regang_ganggu(nama),
            DiTepi(_) | Info(_) => ayun(0.03, 2.0, t),
            Memanjat { .. } => ayun(0.07, 0.3, self.lama),
            Merosot => 0.05,
            TurunKeTepi => (0.16 * (1.0 - self.lama)).max(0.0),
            // Paling rendah saat kedua kaki menapak, paling tinggi saat kaki berpapasan.
            Mengejar => -ayun(0.07, SATU_LANGKAH / 2.0, self.lama),
            Jalan { .. } if self.gaya_jalan == LARI => -ayun(0.06, SATU_LANGKAH / 2.0, self.lama),
            Jalan { .. } | JalanDiTepi { .. } => -ayun(0.045, SATU_LANGKAH, self.lama),
            Mengintai(_) => ayun(0.05, 0.5, self.lama),
            // Bobot badannya membuat pet yang digantung sedikit memanjang.
            Diseret(_) => 0.06 + (self.gerak.vy / 1_600.0).clamp(-0.08, 0.12),
            Jatuh(_) => (self.gerak.vy.abs() / LAJU_BENTUR_KERAS).min(1.0) * 0.2,
            Roket => (self.lama * 0.5).min(0.18),
            DariLangit => 0.16,
            Payung => ayun(0.03, 0.9, t),
            Sembunyi | Merunduk(_) | MunculLagi | Muncul(_) | Masuk(_) | Keluar(_) => 0.0,
        };
        Bentuk {
            regang: ((1.0 + dasar) * (1.0 + self.kenyal.nilai)).clamp(0.6, 1.3),
            sudut: (self.condong.nilai / f64::from(self.karakter.tinggi)).atan(),
            kunci_telapak: self.bergantung(),
            tumpuan: self.tumpuan(),
        }
    }

    fn tumpuan(&self) -> f64 {
        match self.keadaan {
            Keadaan::Diseret(_) => self.gerak.pegangan.1.nilai,
            Keadaan::Jatuh(_) | Keadaan::Payung => 0.0,
            _ if self.bergantung() => 1.0,
            _ => f64::from(self.karakter.tinggi),
        }
    }

    fn tujuan_condong(&self) -> f64 {
        match self.keadaan {
            // Kaki tertinggal di belakang gerakan.
            Keadaan::Diseret(_) => {
                let g = &self.gerak;
                // Termasuk gerak badan saat berayun menuju pegangan di kepala.
                (-(g.vx - g.pegangan.0.laju) * 0.045).clamp(-10.0, 10.0)
            }
            Keadaan::Jatuh(_) => (-self.gerak.vx * 0.03).clamp(-8.0, 8.0),
            Keadaan::Payung => (self.lama * 3.2).sin() * 4.0,
            Keadaan::Bertengger(_) if self.bergantung() => {
                // Seirama dengan ayunan kaki di gambar `gantung-*`.
                (self.lama / AYUNAN_GANTUNG * std::f64::consts::TAU).sin() * 3.5
            }
            Keadaan::Mengganggu(nama) => self.condong_ganggu(nama),
            // Nyaris jatuh, lalu menyeimbangkan diri.
            Keadaan::DiTepi("tepi-goyah") => (self.lama * 13.0).sin() * 4.5,
            Keadaan::JalanDiTepi { .. } => (self.lama * 4.4).sin() * 1.6,
            Keadaan::Ekspresi(nama) => suasana::gerak(nama, self.lama).map_or(0.0, |g| g.1),
            _ => 0.0,
        }
    }

    pub fn berjalan(&self) -> bool {
        matches!(self.keadaan, Keadaan::Jalan { .. } | Keadaan::Mengejar)
    }

    /// Apakah pet harus digambar ulang di tiap refresh layar.
    pub fn bergerak(&self) -> bool {
        use Keadaan::*;
        !matches!(
            self.keadaan,
            Diam | Ekspresi(_) | Tidur(_) | Mendarat(_) | Tampil(_) | Sembunyi | Info(_)
        ) || matches!(self.keadaan, Ekspresi(n) if suasana::gerak(n, 0.0).is_some())
            || self.tembus.is_some()
            || self.kenyal.bergerak(0.0)
            || self.condong.bergerak(self.tujuan_condong())
    }

    /// Dipanggil saat ukuran layar diketahui atau berubah. Keduanya dalam piksel sprite.
    pub fn atur_batas(&mut self, batas: f64, langit: f64) {
        self.langit = langit.max(0.0);
        self.naik = self.naik.min(self.langit);
        self.batas = batas.max(0.0);
        self.x = self.x.clamp(0.0, self.batas);
        if let Keadaan::Jalan { tujuan } = &mut self.keadaan {
            *tujuan = tujuan.clamp(0.0, self.batas);
        }
    }

    /// Waktu sampai gambar atau keadaannya berganti.
    pub fn berikutnya(&self) -> Duration {
        self.sisa.min(self.sisa_frame).max(Duration::from_micros(1))
    }

    /// Majukan waktu.
    pub fn maju(&mut self, mut lewat: Duration) {
        while !lewat.is_zero() {
            let potong = lewat.min(self.berikutnya()).min(POTONGAN);
            lewat -= potong;
            self.maju_sekali(potong);
        }
    }

    /// Gerak yang berlangsung terus, bukan yang terjadi di akhir sebuah keadaan.
    fn bergeser(&mut self, detik: f64) {
        self.lama += detik;
        self.tembus = self
            .tembus
            .map(|(cara, lama)| (cara, lama + detik))
            .filter(|(_, lama)| *lama < LAMA_TEMBUS && self.di_depan());
        self.kenyal.maju(0.0, 420.0, 13.0, detik);
        self.condong.maju(self.tujuan_condong(), 170.0, 9.0, detik);
        let tinggi = f64::from(self.karakter.tinggi);
        match self.keadaan {
            Keadaan::Jalan { tujuan } => {
                let kali = if self.gaya_jalan == LARI { 2.0 } else { 1.0 };
                let langkah = LAJU_JALAN * kali * detik;
                if (tujuan - self.x).abs() <= langkah {
                    self.x = tujuan;
                    if self.rencana.is_some() {
                        self.tiba_di_tempat_main();
                    } else {
                        self.diam();
                    }
                } else {
                    self.x += langkah.copysign(tujuan - self.x);
                }
            }
            Keadaan::Merunduk(_) => {
                // Ambil ancang-ancang dulu, lalu turun makin cepat.
                let t = (self.lama / LAMA_MERUNDUK.as_secs_f64()).min(1.0);
                self.turun = tinggi
                    * if t < 0.4 {
                        let u = t / 0.4;
                        0.1 * u * u * (3.0 - 2.0 * u)
                    } else {
                        0.1 + 0.9 * ((t - 0.4) / 0.6).powf(2.2)
                    };
            }
            Keadaan::MunculLagi => {
                let t = (self.lama / LAMA_MUNCUL_LAGI.as_secs_f64()).min(1.0);
                self.turun = tinggi * (1.0 - t).powi(3);
            }
            Keadaan::Roket => {
                self.naik = 0.5 * DORONGAN_ROKET * self.lama * self.lama;
                if self.naik >= self.di_luar_layar() {
                    self.naik = self.di_luar_layar();
                    if self.sembunyi {
                        self.lenyap();
                    } else {
                        self.ganti(Keadaan::DariLangit, SELAMANYA);
                    }
                }
            }
            Keadaan::DariLangit => {
                // Tertunda sebentar di atas sana, lalu jatuh.
                let t = (self.lama - 0.45).max(0.0);
                self.naik = self.di_luar_layar() - 0.5 * GRAVITASI * t * t;
                if self.naik <= 0.0 {
                    self.naik = 0.0;
                    if self.sembunyi {
                        self.menghilang();
                    } else {
                        self.bereaksi(MENDARAT_KERAS, 0);
                    }
                    self.kenyal.laju = -5.0;
                }
            }
            Keadaan::Payung => {
                self.naik -= LAJU_PAYUNG * detik;
                if self.naik <= 0.0 {
                    self.naik = 0.0;
                    self.condong = Pegas::default();
                    self.tampil();
                }
            }
            // Hanya bila ia menghilang sambil masih melompat.
            Keadaan::Masuk(_) => self.naik = (self.naik - LAJU_MENAPAK * detik).max(0.0),
            Keadaan::Mengejar => self.bergeser_mengejar(detik),
            Keadaan::Jatuh(_) => self.jatuh(detik),
            Keadaan::Diseret(_) => self.menggelantung(detik),
            Keadaan::Memanjat { .. } | Keadaan::Merosot | Keadaan::TurunKeTepi => {
                self.bergeser_bermain(detik);
            }
            Keadaan::Mengganggu(nama) => self.naik = self.lompatan_ganggu(nama),
            Keadaan::Bertengger(_) | Keadaan::DiTepi(_) | Keadaan::JalanDiTepi { .. } => {
                self.bergeser_di_tepi(detik);
            }
            _ => {}
        }
    }

    fn maju_sekali(&mut self, lewat: Duration) {
        self.waktu += lewat;
        self.bergeser(lewat.as_secs_f64());
        self.menuju_intip = self.menuju_intip.saturating_sub(lewat);
        self.menuju_main = self.menuju_main.saturating_sub(lewat);
        self.menuju_ganggu = self.menuju_ganggu.saturating_sub(lewat);
        self.menuju_kejar = self.menuju_kejar.saturating_sub(lewat);
        self.sisa_klik = self.sisa_klik.saturating_sub(lewat);
        if self.sisa_klik.is_zero() {
            self.akhiri_klik();
        }
        self.sisa_frame = self.sisa_frame.saturating_sub(lewat);
        if self.sisa_frame.is_zero() {
            self.frame = (self.frame + 1) % self.animasi().len();
            self.sisa_frame = self.animasi()[self.frame].durasi;
        }
        self.sisa = self.sisa.saturating_sub(lewat);
        if !self.sisa.is_zero() {
            return;
        }
        match self.keadaan {
            Keadaan::Diam => self.pilih_kegiatan(),
            Keadaan::Ekspresi(nama) => {
                let lanjut = self.lanjut_klik(nama)
                    || self.lanjut_digulir(nama)
                    || self.lanjut_makan(nama)
                    || self.lanjut_tertunda()
                    || self.lanjut_joget(nama);
                if !lanjut {
                    self.diam();
                }
            }
            // Keduanya berakhir tanpa ada yang terlihat.
            Keadaan::Merunduk(_) | Keadaan::Muncul("intip") if self.sembunyi => self.lenyap(),
            Keadaan::Merunduk("payung") => {
                self.turun = 0.0;
                self.naik = self.di_luar_layar();
                if self.rencana.is_some() {
                    self.mulai_bermain();
                } else {
                    self.ganti(Keadaan::Payung, SELAMANYA);
                }
            }
            Keadaan::Merunduk(nama) => {
                self.turun = 0.0;
                self.kenyal = Pegas::default();
                self.ganti(Keadaan::Muncul(nama), self.lama_utuh(nama, 0));
            }
            Keadaan::Muncul("intip") => self.muncul_lagi(),
            Keadaan::Muncul(_) => self.tampil(),
            Keadaan::Info(_) => self.diam(),
            Keadaan::Mengintai(_) => self.selesai_mengintai(),
            Keadaan::Tampil(_) => self.pulang(),
            Keadaan::Masuk("roket-masuk") => self.ganti(Keadaan::Roket, SELAMANYA),
            Keadaan::Masuk(_) if self.sembunyi => self.lenyap(),
            Keadaan::Masuk(nama) => {
                let nama = pasangan(nama);
                self.pakai_dandanan();
                if std::mem::take(&mut self.tetap_di_belakang) {
                    self.ke_depan = false;
                }
                if let Some(x) = self.pindah.take() {
                    self.x = x.clamp(0.0, self.batas);
                }
                self.kenyal = Pegas::default();
                self.ganti(Keadaan::Keluar(nama), self.lama_utuh(nama, 0));
            }
            Keadaan::Keluar(_) if self.sembunyi => self.menghilang(),
            Keadaan::Keluar(_) if self.ke_depan => self.mulai_bermain(),
            Keadaan::MainBar(_)
            | Keadaan::DiAtasBar(_)
            | Keadaan::TurunKeTepi
            | Keadaan::DiTepi(_)
            | Keadaan::Bertengger(_) => self.lanjut_bermain(),
            Keadaan::Mengganggu(_) | Keadaan::SelesaiGanggu(_) => self.lanjut_mengganggu(),
            Keadaan::Keluar(_) => {
                self.menuju_intip = self.menuju_intip.max(self.acak.sekitar(self.jeda_intip));
                self.diam();
                self.kenyal.laju = -2.5;
            }
            Keadaan::MunculLagi => {
                self.turun = 0.0;
                self.menuju_intip = self.acak.sekitar(self.jeda_intip);
                self.diam();
            }
            Keadaan::Tidur(_) => {
                let nama = self.pilih(SAAT_TIDUR);
                self.ganti(Keadaan::Tidur(nama), LAMA_TIDUR);
            }
            Keadaan::Diseret(_) => self.ganti_seretan(),
            Keadaan::Mendarat(_) => {
                self.menunggu_putusan = true;
                self.sisa = SELAMANYA;
            }
            Keadaan::Jalan { .. }
            | Keadaan::Mengejar
            | Keadaan::Jatuh(_)
            | Keadaan::Roket
            | Keadaan::DariLangit
            | Keadaan::Memanjat { .. }
            | Keadaan::Merosot
            | Keadaan::Sembunyi
            | Keadaan::JalanDiTepi { .. }
            | Keadaan::Payung => self.sisa = SELAMANYA,
        }
    }

    /// Sudah berdiri di depan jendela: sapa pengguna dulu sebelum pulang.
    fn tampil(&mut self) {
        if self.sembunyi {
            self.menghilang();
            return;
        }
        let nama = self.pilih(DI_DEPAN);
        self.ganti(Keadaan::Tampil(nama), self.lama_utuh(nama, 1_400));
        self.kenyal.laju = -2.5;
    }

    /// Naik lagi di belakang jendela, dari bawah tepi layar.
    fn muncul_lagi(&mut self) {
        self.naik = 0.0;
        self.turun = f64::from(self.karakter.tinggi);
        self.ganti(Keadaan::MunculLagi, LAMA_MUNCUL_LAGI);
        self.kenyal.laju = 3.5;
    }

    fn pilih_kegiatan(&mut self) {
        if self.coba_lapor()
            || self.coba_mengejar()
            || self.coba_bermain()
            || self.coba_mengganggu()
            || self.coba_suasana()
        {
            return;
        }
        if !self.jeda_intip.is_zero()
            && self.menuju_intip.is_zero()
            && KE_DEPAN.iter().any(|n| self.karakter.punya(n))
        {
            // Diatur ulang saat sudah pulang; ini supaya tidak langsung berangkat lagi.
            self.menuju_intip = self.acak.sekitar(self.jeda_intip);
            let nama = self.pilih(KE_DEPAN);
            if matches!(nama, "pintu-masuk" | "portal-masuk") {
                self.masuk(nama, true);
            } else {
                self.ganti(Keadaan::Merunduk(nama), LAMA_MERUNDUK);
            }
            return;
        }
        let undian = self.acak.antara(0, 99);
        if undian < 25 {
            self.bereaksi(KEGIATAN_SANTAI, 0);
            return;
        }
        if undian < 60 {
            let ms = self.acak.lama(LAMA_EKSPRESI_MS).as_millis() as u64;
            self.bereaksi(&EKSPRESI_SANTAI, ms);
            return;
        }
        let tujuan = self.acak.antara(0, self.batas as u64) as f64;
        // Terlalu dekat, atau karakter tidak bisa berjalan: diam lagi.
        if (tujuan - self.x).abs() < JARAK_MIN || !self.karakter.punya("walk") {
            self.sisa = self.acak.lama(LAMA_DIAM_MS);
            return;
        }
        self.jalan_ke(tujuan);
    }

    fn jalan_ke(&mut self, tujuan: f64) {
        self.hadap_kiri = tujuan < self.x;
        let lesu = [Suasana::BateraiLemah, Suasana::Larut, Suasana::Kenyang];
        let lesu = self.suasana.iter().any(|s| lesu.contains(s));
        let jauh = (tujuan - self.x).abs() > JARAK_LARI;
        self.gaya_jalan = if lesu && self.karakter.punya("jalan-malas") {
            "jalan-malas"
        } else if jauh && self.karakter.punya(LARI) && self.acak.antara(0, 99) < 60 {
            LARI
        } else {
            self.pilih(GAYA_JALAN)
        };
        self.ganti(Keadaan::Jalan { tujuan }, SELAMANYA);
    }

    fn diam(&mut self) {
        self.rencana = None;
        self.reaksi_tertunda = None;
        if self.sembunyi {
            self.menghilang();
            return;
        }
        if self.warna_baru.is_some() || self.aksesori_baru.is_some() {
            self.berdandan();
            return;
        }
        if self.pengguna_pergi {
            let nama = self.pilih(SAAT_TIDUR);
            self.ganti(Keadaan::Tidur(nama), LAMA_TIDUR);
            return;
        }
        let rentang = if !self.laporan.is_empty() {
            LAMA_DIAM_KABAR_MS
        } else if self.suasana.iter().any(Suasana::mendesak) {
            LAMA_DIAM_SUASANA_MS
        } else {
            LAMA_DIAM_MS
        };
        let lama = self.acak.lama(rentang);
        self.ganti(Keadaan::Diam, lama);
    }

    fn ganti(&mut self, keadaan: Keadaan, sisa: Duration) {
        self.keadaan = keadaan;
        self.menunggu_putusan = false;
        self.tingkat_klik = None;
        self.makan = None;
        self.digulir_terus = false;
        self.sisa = sisa;
        self.lama = 0.0;
        self.lirik = None;
        self.ulang_animasi();
    }

    fn ulang_animasi(&mut self) {
        self.frame = 0;
        self.sisa_frame = self.animasi()[0].durasi;
    }

    fn animasi(&self) -> &[Frame] {
        if matches!(self.keadaan, Keadaan::Info(_)) || self.menghitung_mundur() {
            return &self.layar_info;
        }
        self.karakter.animasi(match self.keadaan {
            Keadaan::Diam => self.lirik.map_or("idle", Arah::animasi),
            Keadaan::Ekspresi(nama)
            | Keadaan::Tidur(nama)
            | Keadaan::Diseret(nama)
            | Keadaan::Jatuh(nama)
            | Keadaan::Mendarat(nama)
            | Keadaan::Muncul(nama)
            | Keadaan::Tampil(nama)
            | Keadaan::Masuk(nama)
            | Keadaan::Keluar(nama)
            | Keadaan::MainBar(nama)
            | Keadaan::DiAtasBar(nama)
            | Keadaan::Bertengger(nama)
            | Keadaan::DiTepi(nama)
            | Keadaan::JalanDiTepi { nama, .. }
            | Keadaan::Mengganggu(nama)
            | Keadaan::Info(nama)
            | Keadaan::SelesaiGanggu(nama) => nama,
            Keadaan::Jalan { .. } | Keadaan::Mengejar => self.gaya_jalan,
            Keadaan::Mengintai(nama) => nama,
            Keadaan::Roket => "roket-terbang",
            Keadaan::DariLangit => "jatuh-panik",
            Keadaan::Payung => "payung",
            Keadaan::Memanjat { .. } => "bar-panjat",
            Keadaan::Merosot => "bar-merosot",
            Keadaan::TurunKeTepi if self.bergantung() => "gantung-lihat-bawah",
            Keadaan::TurunKeTepi => "payung",
            Keadaan::Merunduk(_) | Keadaan::MunculLagi | Keadaan::Sembunyi => "idle",
        })
    }
}

/// Pengacak xorshift; cukup untuk perilaku pet.
struct Acak(u64);

impl Acak {
    fn antara(&mut self, min: u64, max: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        match (max - min).checked_add(1) {
            Some(n) => min + (self.0 >> 16) % n,
            None => self.0,
        }
    }

    fn lama(&mut self, rentang_ms: RangeInclusive<u64>) -> Duration {
        Duration::from_millis(self.antara(*rentang_ms.start(), *rentang_ms.end()))
    }

    /// Setengah sampai satu setengah kali `rata`.
    fn sekitar(&mut self, rata: Duration) -> Duration {
        rata.mul_f64(self.antara(50, 150) as f64 / 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BATAS: f64 = 448.0;

    fn pet(jeda_intip: u64) -> Pet {
        let jeda = Duration::from_secs(jeda_intip);
        let mut p = Pet::dengan_benih(Karakter::bawaan().unwrap(), jeda, 7);
        p.atur_batas(BATAS, 200.0);
        p
    }

    #[test]
    fn berjalan_dua_arah_dan_tetap_di_layar() {
        let mut p = pet(0);
        assert_eq!(p.x(), BATAS, "mulai di kanan");
        let (mut kiri, mut kanan) = (false, false);
        for _ in 0..100_000 {
            let sebelum = p.x();
            p.maju(POTONGAN);
            assert!((0.0..=BATAS).contains(&p.x()));
            assert!((p.x() - sebelum).abs() <= 0.4, "pet tidak boleh melompat");
            assert_eq!(p.turun(), 0.0);
            assert!(!p.di_depan(), "jeda nol berarti tidak pernah mengintip");
            kiri |= p.x() < sebelum;
            kanan |= p.x() > sebelum;
        }
        assert!(kiri && kanan);
    }

    #[test]
    fn mengintip_sebentar_lalu_kembali_ke_belakang() {
        let mut p = pet(60);
        let kosong = |p: &Pet| {
            p.turun() > 28.0
                || p.naik() > p.langit + 28.0
                || p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count() < 40
        };
        let (mut di_depan, mut kali) = (Duration::ZERO, 0);
        for _ in 0..80_000 {
            let depan = p.di_depan();
            let hampir_kosong = kosong(&p);
            let jeda = POTONGAN;
            p.maju(jeda);
            if depan {
                di_depan += jeda;
                assert!(!p.bisa_disentuh() || !p.di_depan());
            }
            match (depan, p.di_depan()) {
                (false, true) => {
                    assert!(
                        hampir_kosong,
                        "sudah tidak terlihat sebelum pindah ke depan"
                    );
                    assert!(kosong(&p));
                }
                (true, false) => {
                    kali += 1;
                    assert!(hampir_kosong && kosong(&p));
                    assert!(
                        di_depan < Duration::from_secs(12),
                        "terlalu lama: {di_depan:?}"
                    );
                    di_depan = Duration::ZERO;
                }
                _ => {}
            }
        }
        assert!(kali > 3);
    }

    fn ekspresi(p: &Pet) -> &'static str {
        match p.keadaan {
            Keadaan::Ekspresi(n) => n,
            lain => panic!("bukan ekspresi: {lain:?}"),
        }
    }

    /// Klik tiap `jeda` ms selama `lama` detik. Mengembalikan animasi yang tampil, tanpa pengulangan
    /// berturut-turut.
    fn spam(p: &mut Pet, jeda: u64, lama: u64) -> Vec<&'static str> {
        let mut tampil: Vec<&str> = Vec::new();
        for _ in 0..lama * 1_000 / jeda {
            p.diklik();
            for _ in 0..jeda / 5 {
                // `ekspresi` juga memastikan pet tidak sempat diam di antaranya.
                let nama = ekspresi(p);
                p.jendela_dibuka();
                if tampil.last() != Some(&nama) {
                    tampil.push(nama);
                }
                p.maju(Duration::from_millis(5));
            }
        }
        tampil
    }

    #[test]
    fn spam_pertama_marah_terus_dan_spam_kedua_pusing_terus() {
        for jeda in [40, 90, 150, 250, 400, 700, 900, 1_150] {
            let mut p = pet(0);
            for (ke, terus) in [SAAT_KESAL, SAAT_PUSING, SAAT_PUSING].iter().enumerate() {
                let tampil = spam(&mut p, jeda, 20);
                assert_eq!(tampil.len(), 2, "spam ke-{ke}, jeda {jeda}: {tampil:?}");
                assert!(SAAT_DIKLIK.contains(&tampil[0]));
                assert!(terus.contains(&tampil[1]), "spam ke-{ke}: {tampil:?}");
                p.maju(Duration::from_secs(6));
                assert_eq!(p.tingkat_klik, None, "tenang setelah klik berhenti");
                p.diam();
            }
            // Setelah lama dibiarkan, pet sudah memaafkan.
            p.maju(INGAT_SPAM);
            p.diam();
            assert!(SAAT_KESAL.contains(&spam(&mut p, jeda, 10)[1]));
        }
    }

    #[test]
    fn jeda_singkat_di_tengah_spam_tidak_mengganti_animasi() {
        let mut p = pet(0);
        let marah = spam(&mut p, 100, 8)[1];
        for _ in 0..5 {
            // `spam` sudah menunggu 100 ms setelah klik terakhirnya.
            p.maju(Duration::from_millis(1_050));
            p.diklik();
            assert_eq!(ekspresi(&p), marah);
        }
    }

    #[test]
    fn klik_yang_jarang_tidak_membuat_kesal() {
        for jeda in [1_300, 2_000, 3_000] {
            let mut p = pet(0);
            for _ in 0..12 {
                p.diklik();
                assert!(p.tingkat_klik <= Some(TingkatKlik::Senang));
                p.maju(Duration::from_millis(jeda));
            }
        }
    }

    #[test]
    fn diusap_membuat_jatuh_cinta() {
        let mut p = pet(0);
        p.diusap(USAPAN_CINTA / 2.0);
        assert_eq!(p.keadaan, Keadaan::Diam);
        p.diusap(USAPAN_CINTA / 2.0);
        assert!(SAAT_CINTA.contains(&ekspresi(&p)));
    }

    #[test]
    fn tidur_saat_ditinggal_dan_bangun_saat_kembali() {
        let mut p = pet(1);
        p.pengguna_pergi();
        assert!(SAAT_MENGANTUK.contains(&ekspresi(&p)));
        p.maju(Duration::from_secs(6));
        for _ in 0..100 {
            assert!(
                matches!(p.keadaan, Keadaan::Tidur(_)),
                "tidak mengintip atau berjalan"
            );
            p.maju(Duration::from_secs(7));
        }
        p.pengguna_kembali(Duration::ZERO);
        assert!(SAAT_BANGUN.contains(&ekspresi(&p)));
        p.maju(Duration::from_millis(2_500));
        assert_eq!(p.keadaan, Keadaan::Diam);
    }

    /// Seret pet mengikuti titik-titik, satu titik tiap 16 ms. Pet dipegang tepat di kepalanya, jadi
    /// `x` dan `naik` adalah letak pet.
    fn seret(p: &mut Pet, titik: impl IntoIterator<Item = (f64, f64)>) {
        let (px, py) = (32.0 * TENGKUK.0, 32.0 * TENGKUK.1);
        let mut titik = titik
            .into_iter()
            .map(|(x, naik)| (x + px, naik + 32.0 - py));
        p.mulai_diseret((px, py), titik.next().unwrap());
        // Lewati animasi baru diangkat.
        p.maju(Duration::from_millis(700));
        for kursor in titik {
            p.maju(Duration::from_millis(16));
            p.diseret_ke(kursor);
        }
        p.maju(Duration::from_millis(1));
    }

    #[test]
    fn dipegang_di_mana_pun_kursor_berakhir_di_kepala() {
        let kursor = (200.0, 120.0);
        for pegangan in [
            (12.0, 30.0),
            (6.0, 24.0),
            (16.0, 24.0),
            (16.0, 10.0),
            (26.0, 3.0),
        ] {
            let mut p = pet(0);
            p.mulai_diseret(pegangan, kursor);
            p.maju(Duration::from_millis(1));
            let (x, y) = p.pegangan();
            assert!(
                (x - pegangan.0).hypot(y - pegangan.1) < 0.5,
                "tidak boleh melompat"
            );
            let mut lalu = (p.x(), p.naik());
            for _ in 0..100 {
                p.maju(POTONGAN);
                assert!(
                    (p.x() - lalu.0).hypot(p.naik() - lalu.1) < 3.0,
                    "reposisi harus halus"
                );
                lalu = (p.x(), p.naik());
            }
            let (dx, dy) = (kursor.0 - p.x(), 32.0 + p.naik() - kursor.1);
            assert!(
                (dx - 16.0).abs() < 0.3 && (dy - 32.0 * TENGKUK.1).abs() < 0.3,
                "{dx} {dy}"
            );
        }
    }

    #[test]
    fn menembus_jendela_selesai_sendiri_dan_berganti_cara() {
        let mut p = pet(0);
        let mut lalu = None;
        for _ in 0..12 {
            p.mulai_diseret((16.0, 30.0), (200.0, 40.0));
            p.mulai_menembus();
            let (cara, awal) = p.menembus().unwrap();
            assert_eq!(awal, 0.0);
            assert_ne!(Some(cara), lalu);
            lalu = Some(cara);
            let mut maju = 0.0;
            while let Some((_, m)) = p.menembus() {
                assert!((maju..=1.0).contains(&m));
                maju = m;
                p.maju(POTONGAN);
            }
            assert!(maju > 0.9);
        }
    }

    #[test]
    fn dipegang_di_kaki_tetap_menapak_sampai_diangkat() {
        let mut p = pet(0);
        p.mulai_diseret((12.0, 30.0), (200.0, 2.0));
        for _ in 0..100 {
            p.maju(POTONGAN);
            assert!(p.naik() < 0.5, "belum diangkat");
        }
        for tinggi in 0..60 {
            p.maju(Duration::from_millis(16));
            p.diseret_ke((200.0, 2.0 + f64::from(tinggi)));
        }
        p.maju(Duration::from_millis(400));
        assert!((61.0 - (32.0 + p.naik()) + 32.0 * TENGKUK.1).abs() < 0.3);
        assert!((p.x() - 184.0).abs() < 0.3);
    }

    #[test]
    fn diangkat_lalu_dilepas_jatuh_dan_mendarat() {
        let mut p = pet(0);
        seret(&mut p, (0..60).map(|i| (300.0, f64::from(i) * 2.0)));
        assert!(p.di_depan() && p.naik() > 100.0);
        p.maju(Duration::from_millis(300));
        p.dilepas();
        assert!(matches!(p.keadaan, Keadaan::Jatuh(n) if SAAT_JATUH.contains(&n)));
        p.diklik();
        assert!(
            matches!(p.keadaan, Keadaan::Jatuh(_)),
            "klik tidak menghentikan jatuh"
        );
        let mulai = p.waktu;
        while matches!(p.keadaan, Keadaan::Jatuh(_)) {
            p.maju(POTONGAN);
            assert!(p.waktu - mulai < Duration::from_secs(3));
        }
        assert_eq!(
            (p.naik(), p.x()),
            (0.0, 300.0),
            "jatuh lurus bila tidak dilempar"
        );
        assert!(matches!(p.keadaan, Keadaan::Mendarat(n) if MENDARAT_KERAS.contains(&n)));
        while !p.perlu_tahu_tertutup() {
            p.maju(POTONGAN);
        }
        // Pertanyaannya baru muncul setelah animasi mendarat selesai, dan pet menunggu jawabannya.
        p.maju(Duration::from_secs(1));
        assert!(matches!(p.keadaan, Keadaan::Mendarat(_)) && p.di_depan());
        p.beri_tahu_tertutup(true);
        assert!(matches!(p.keadaan, Keadaan::Masuk(_)));
        assert!(
            p.di_depan(),
            "belum tahu tertutup atau tidak, jadi pulang dengan animasi"
        );
        let lama = p.waktu;
        while p.keadaan != Keadaan::Diam {
            p.maju(POTONGAN);
            assert!(p.waktu - lama < Duration::from_secs(12));
        }
        assert!(!p.di_depan());
        assert_eq!((p.turun(), p.naik()), (0.0, 0.0));
    }

    /// Tiap cara pindah lapisan harus selesai, dan lapisannya hanya berganti saat pet tidak terlihat.
    #[test]
    fn semua_cara_pindah_lapisan_mulus() {
        let terlihat = |p: &Pet| {
            let isi = p.gambar().0.piksel.chunks(4).filter(|p| p[3] > 0).count();
            isi >= 40 && p.turun() < 28.0 && p.naik() < p.langit + 28.0
        };
        let mulai: [fn(&mut Pet); 9] = [
            |p| p.masuk("roket-masuk", false),
            |p| p.masuk("pintu-masuk", false),
            |p| p.masuk("portal-masuk", false),
            |p| p.masuk("asap-masuk", false),
            |p| p.masuk("pintu-masuk", true),
            |p| p.masuk("portal-masuk", true),
            |p| p.ganti(Keadaan::Merunduk("payung"), LAMA_MERUNDUK),
            |p| p.ganti(Keadaan::Merunduk("intip"), LAMA_MERUNDUK),
            |p| p.ganti(Keadaan::Merunduk("muncul-panjat"), LAMA_MERUNDUK),
        ];
        for (i, mulai) in mulai.into_iter().enumerate() {
            let mut p = pet(0);
            mulai(&mut p);
            let mut pindah = 0;
            while p.keadaan != Keadaan::Diam {
                let (depan, tadi) = (p.di_depan(), terlihat(&p));
                p.maju(POTONGAN);
                if depan != p.di_depan() {
                    pindah += 1;
                    assert!(
                        !tadi && !terlihat(&p),
                        "cara {i} pindah lapisan saat terlihat"
                    );
                }
                assert!(p.waktu < Duration::from_secs(25), "cara {i} tidak selesai");
            }
            assert_eq!(pindah, if i < 4 { 1 } else { 2 }, "cara {i}");
            assert_eq!((p.turun(), p.naik()), (0.0, 0.0));
        }
    }

    #[test]
    fn mendarat_di_tempat_terbuka_tidak_perlu_pulang() {
        let mut p = pet(0);
        seret(&mut p, (0..60).map(|i| (300.0, f64::from(i) * 2.0)));
        p.dilepas();
        while !p.perlu_tahu_tertutup() {
            p.maju(POTONGAN);
        }
        assert!(p.di_depan());
        p.beri_tahu_tertutup(false);
        assert_eq!((p.keadaan, p.turun()), (Keadaan::Diam, 0.0));
    }

    #[test]
    fn jatuh_dari_atas_layar_terasa_cepat() {
        let mut p = pet(0);
        seret(&mut p, (0..100).map(|i| (300.0, f64::from(i) * 2.0)));
        p.maju(Duration::from_millis(300));
        p.dilepas();
        let mulai = p.waktu;
        while p.naik() > 0.0 {
            p.maju(POTONGAN);
        }
        assert!(
            p.waktu - mulai < Duration::from_millis(550),
            "{:?}",
            p.waktu - mulai
        );
    }

    #[test]
    fn dilempar_tetap_di_layar() {
        for arah in [-1.0, 1.0] {
            let mut p = pet(0);
            seret(
                &mut p,
                (0..20).map(|i| (224.0 + arah * f64::from(i) * 10.0, f64::from(i) * 9.0)),
            );
            assert_eq!(p.keadaan, Keadaan::Diseret(TERAYUN));
            assert_eq!(p.gambar().1, arah < 0.0);
            let awal = p.x();
            p.dilepas();
            p.maju(Duration::from_millis(100));
            assert!((p.x() - awal) * arah > 0.0, "terlempar searah seretan");
            for _ in 0..300 {
                p.maju(POTONGAN);
                assert!((0.0..=BATAS).contains(&p.x()) && (0.0..=200.0).contains(&p.naik()));
            }
        }
    }

    #[test]
    fn dikocok_membuat_pusing() {
        let mut p = pet(0);
        let kocok =
            |i: i32| 200.0 + if i / 5 % 2 == 0 { 1.0 } else { -1.0 } * f64::from(i % 5) * 8.0;
        seret(&mut p, (0..80).map(|i| (kocok(i), 50.0)));
        assert_eq!(p.keadaan, Keadaan::Diseret(DIKOCOK));
    }

    #[test]
    fn tidak_mengulang_animasi_yang_sama_berturut_turut() {
        let mut p = pet(0);
        let mut muncul = std::collections::HashSet::new();
        let mut lalu = "";
        for _ in 0..60 {
            let nama = p.pilih(SAAT_JATUH);
            // Kelompok lain di antaranya tidak boleh membuat pengulangan lolos.
            p.pilih(MENDARAT_KERAS);
            assert_ne!(nama, lalu);
            muncul.insert(nama);
            lalu = nama;
        }
        assert_eq!(muncul.len(), SAAT_JATUH.len());
    }

    #[test]
    fn mata_mengikuti_kursor_hanya_saat_diam() {
        assert_eq!(Arah::dari(10, -20, 128), None);
        assert_eq!(Arah::dari(-500, -300, 128), Some(Arah::Kiri));
        assert_eq!(Arah::dari(500, 0, 128), Some(Arah::Kanan));
        assert_eq!(Arah::dari(100, -600, 128), Some(Arah::Atas));
        let mut p = pet(0);
        p.lirik(Some(Arah::Kiri));
        assert_eq!(p.lirik, Some(Arah::Kiri));
        p.diklik();
        p.lirik(Some(Arah::Kanan));
        assert_eq!(p.lirik, None);
    }

    /// Tidak boleh ada bagian tubuh yang melompat jauh di antara dua refresh layar.
    #[test]
    fn bentuk_tubuh_berubah_halus() {
        let mut p = pet(20);
        for i in 0..60_000 {
            if i % 700 == 0 {
                p.diklik();
            }
            let (lama, turun, depan) = (p.bentuk(), p.turun(), p.di_depan());
            let keadaan = p.keadaan;
            p.maju(POTONGAN);
            let baru = p.bentuk();
            assert!((baru.sudut - lama.sudut).abs() < 0.02 || p.keadaan != keadaan);
            assert!((0.6..=1.3).contains(&baru.regang));
            let ganti = std::mem::discriminant(&keadaan) != std::mem::discriminant(&p.keadaan);
            if depan == p.di_depan() && !ganti {
                assert!((baru.regang - lama.regang).abs() < 0.06, "{:?}", p.keadaan);
                assert!((p.turun() - turun).abs() < 3.0, "{:?}", p.keadaan);
            }
        }
    }

    #[test]
    fn berhenti_menggambar_terus_saat_diam() {
        let mut p = pet(0);
        p.diklik();
        assert!(p.bergerak());
        p.maju(Duration::from_millis(1_200));
        assert!(!p.bergerak());
    }

    /// Aturan di CLAUDE.md: tiap interaksi punya paling sedikit tiga animasi.
    #[test]
    fn tiap_interaksi_punya_banyak_animasi() {
        let p = pet(0);
        for pilihan in [
            &EKSPRESI_SANTAI[..],
            KEGIATAN_SANTAI,
            GAYA_JALAN,
            kejar::MENGINTAI,
            kejar::TERTANGKAP,
            kejar::LOLOS,
            bermain::MENDARAT_DI_TEPI,
            SAAT_DIKLIK,
            SAAT_DISENTUH,
            SAAT_KESAL,
            SAAT_PUSING,
            SAAT_CINTA,
            SAAT_MENGANTUK,
            SAAT_TIDUR,
            SAAT_BANGUN,
            SAAT_DIANGKAT,
            SAAT_DISERET,
            SAAT_JATUH,
            MENDARAT_PELAN,
            MENDARAT_KERAS,
            KE_DEPAN,
            DI_DEPAN,
            KE_BELAKANG,
            bermain::MAIN_BAR,
            bermain::DI_ATAS_BAR,
            bermain::TURUN_DARI_BAR,
            bermain::GANTUNG,
            bermain::DUDUK,
            bermain::BERDIRI,
            bermain::JALAN_DI_TEPI,
            bermain::DI_UJUNG,
            bermain::SAAT_DIBUKA,
            bermain::SAAT_DITUTUP,
            bermain::MUNCUL_DI_BAR,
            ganggu::SAAT_MENGGANGGU,
            ganggu::SAAT_DITANGGAPI,
            ganggu::SAAT_DICUEKIN,
            suasana::SAAT_DICAS,
            suasana::SAAT_DITERANGKAN,
            suasana::SAAT_DIREDUPKAN,
            lapor::SAAT_MENCATAT,
            info::SAAT_INFO,
            makan::FILE_DATANG,
            makan::FILE_BATAL,
            makan::FILE_DIMAKAN,
            makan::SESUDAH_MAKAN,
            makan::SAAT_DIGULIR,
            suasana::SAAT_DICABUT,
        ]
        .into_iter()
        .chain(Laporan::SEMUA.map(Laporan::animasi))
        .chain(
            Suasana::SEMUA
                .iter()
                .flat_map(|s| [s.mulai(), s.selama(), s.selesai()]),
        ) {
            assert!(pilihan.len() >= 3, "{pilihan:?}");
            for nama in pilihan {
                assert!(p.karakter().punya(nama), "{nama}");
            }
        }
        for nama in [
            LARI,
            "intip",
            "pintu-keluar",
            "portal-keluar",
            "asap-keluar",
            "roket-terbang",
            TERAYUN,
            DIKOCOK,
        ] {
            assert!(p.karakter().punya(nama), "{nama}");
        }
    }

    #[test]
    fn layar_mengecil_menarik_pet_ke_dalam() {
        let mut p = pet(0);
        p.atur_batas(100.0, 200.0);
        assert_eq!(p.x(), 100.0);
        p.atur_batas(-5.0, 200.0);
        assert_eq!(p.x(), 0.0);
        p.maju(Duration::from_secs(60));
        assert_eq!(p.x(), 0.0);
    }
}
