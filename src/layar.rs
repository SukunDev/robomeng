//! Menampilkan pet di atas wallpaper lewat layer-shell: di belakang semua jendela dan tanpa fokus
//! keyboard. Hanya kotak pet yang menerima klik. Saat mengintip, pet pindah sebentar ke depan
//! jendela (`Layer::Top`), tetap di bawah aplikasi layar penuh, dan klik tembus seluruhnya.
//!
//! Hyprland menggambar ulang seluruh area permukaan utama, dan menghitung ulang blur satu layar,
//! tiap kali permukaan itu di-commit. Karena itu permukaan utama hanya di-commit bila letak, lapisan,
//! atau area kliknya berubah. Selebihnya cukup subsurface pet, yang areanya kecil.
//!
//! Permukaan utama transparan seukuran layar: satu piksel yang diregangkan, dan hanya mengurus input.
//! Pet digambar di subsurface kecil yang dipindah-pindah di atasnya, jadi hemat memori walau pet
//! diangkat tinggi.

use std::{
    cell::Cell,
    error::Error,
    io::{ErrorKind, Read},
    os::unix::net::UnixStream,
    path::PathBuf,
    thread,
    time::{Duration, Instant, SystemTime},
};

use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, FrameCallbackData, Region},
    data_device_manager::{
        DataDeviceManagerState,
        data_device::{DataDevice, DataDeviceHandler},
        data_offer::{DataOfferHandler, DragOffer},
    },
    delegate_dispatch2, delegate_registry,
    dispatch2::Dispatch2,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{
            EventLoop, Interest, LoopHandle, Mode, PostAction, channel,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        calloop_wayland_source::WaylandSource,
        client::{
            Connection, QueueHandle,
            globals::registry_queue_init,
            protocol::{
                wl_data_device::WlDataDevice, wl_data_device_manager::DndAction, wl_output,
                wl_pointer, wl_seat, wl_shm, wl_subsurface, wl_surface,
            },
        },
        protocols::{
            ext::idle_notify::v1::client::{
                ext_idle_notification_v1::{self, ExtIdleNotificationV1},
                ext_idle_notifier_v1::{self, ExtIdleNotifierV1},
            },
            wp::{
                cursor_shape::v1::client::wp_cursor_shape_device_v1::{
                    Shape, WpCursorShapeDeviceV1,
                },
                viewporter::client::{
                    wp_viewport::{self, WpViewport},
                    wp_viewporter::{self, WpViewporter},
                },
            },
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        pointer::{
            BTN_LEFT, BTN_RIGHT, PointerEvent, PointerEventKind, PointerHandler,
            cursor_shape::CursorShapeManager,
        },
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
    },
    shm::{Shm, ShmHandler, slot::SlotPool},
    subcompositor::SubcompositorState,
};

use crate::{
    aplikasi::{self, Kegiatan},
    dunia::{Dunia, Jendela},
    hyprland,
    kendali::{self, Penerima, Perintah},
    musik,
    opsi::{self, Fitur, Opsi},
    pc,
    pet::{Arah, Laporan, Pet, Tembus},
    sprite::{Letak, SudutBulat, Tirai, lukis, tembuskan},
    waktu::Waktu,
};

/// Seberapa sering posisi kursor ditanyakan selagi pet bisa melirik.
const JEDA_KURSOR: Duration = Duration::from_millis(200);
/// Seberapa sering dunia pet diperiksa bila ada yang berubah.
const JEDA_DUNIA: Duration = Duration::from_millis(150);
const JEDA_PENGINGAT: Duration = Duration::from_secs(1);
/// Tepi yang terpakai lebih dari ini (piksel layar) dianggap bar.
const TEBAL_BAR: i32 = 8;
/// Pet berhenti melirik bila kursor diam selama ini.
const KURSOR_DIAM: Duration = Duration::from_secs(2);
/// Tipe data yang dikirim pengelola file saat menyeret file.
const TIPE_FILE: &str = "text/uri-list";
/// Jarak gulir panel sentuh yang setara dengan satu putaran roda.
const JARAK_GULIR: f64 = 15.0;
/// Kursor harus bergeser sejauh ini (piksel layar) supaya tekanan dianggap seretan, bukan klik.
const JARAK_SERET: f64 = 6.0;
/// Ditahan selama ini juga mengangkat pet, walau kursornya tidak bergeser.
const LAMA_TAHAN: Duration = Duration::from_millis(260);
/// Lepaskan pet bila tidak ada kabar dari kursor selama ini, supaya klik ke jendela tidak tertahan.
const SERETAN_MACET: Duration = Duration::from_secs(20);
/// Batas waktu yang dikejar sekaligus, misalnya setelah laptop bangun dari suspend.
const JEDA_MAKS: Duration = Duration::from_secs(1);
/// Saat pet hanya bernapas, cukup diperiksa sesering ini.
const JEDA_NAPAS: Duration = Duration::from_millis(40);
/// Compositor tidak meminta gambar baru selama pet tertutup; pet tetap hidup, tetapi lebih hemat.
const JEDA_TERTUTUP: Duration = Duration::from_millis(100);
/// Selama animasi ganti workspace, pembaruan permukaan utama yang bisa menunggu ditunda, supaya
/// compositor tidak menggambar ulang satu layar. Pet sendiri tetap bergerak.
const JEDA_TRANSISI: Duration = Duration::from_millis(700);
/// Selama berjalan, area klik cukup disusulkan sesering ini.
const JEDA_AREA_KLIK: Duration = Duration::from_millis(400);
/// Ruang di sekeliling sprite untuk meregang dan mencondong, dalam piksel sprite.
const PINGGIR_X: i32 = 7;
const PINGGIR_ATAS: i32 = 9;
const PINGGIR_BAWAH: i32 = 9;

/// Yang terlihat di layar; dipakai untuk melewati gambar ulang yang tidak perlu.
#[derive(Clone, Copy, PartialEq)]
struct Tampilan {
    gambar: *const u8,
    letak: Letak,
    /// Sudut kiri atas kanvas pet di layar, dan ukurannya.
    kanvas: (i32, i32),
    ukuran_kanvas: (i32, i32),
    /// Sudut kiri atas pet di layar.
    posisi: (i32, i32),
    di_depan: bool,
    bisa_disentuh: bool,
    ditekan: bool,
    ukuran: (u32, u32),
    /// Cara menembus jendela dan kemajuannya.
    tembus: Option<(Tembus, f64)>,
}

struct Penunjuk {
    pointer: wl_pointer::WlPointer,
    bentuk: Option<WpCursorShapeDeviceV1>,
    serial: u32,
}

impl Penunjuk {
    fn ubah_bentuk(&self, bentuk: Shape) {
        if let Some(b) = &self.bentuk {
            b.set_shape(self.serial, bentuk);
        }
    }
}

/// Tombol kiri sedang ditahan di atas pet.
struct Tekanan {
    awal: (f64, f64),
    mulai: Instant,
    diseret: bool,
    kabar_terakhir: Instant,
}

struct Layar {
    registry: RegistryState,
    compositor: CompositorState,
    seat: SeatState,
    bentuk_kursor: Option<CursorShapeManager>,
    penunjuk: Option<Penunjuk>,
    /// Untuk file yang diseret ke pet; tidak ada bila compositor tidak mendukungnya.
    pengelola_seret: Option<DataDeviceManagerState>,
    penerima_seret: Option<DataDevice>,
    /// Posisi kursor terakhir di atas pet.
    sentuhan: Option<(f64, f64)>,
    tekanan: Option<Tekanan>,
    /// Jendela yang menutupi pet saat ia dipegang, dalam koordinat permukaan utama.
    penutup: Vec<hyprland::Kotak>,
    /// Bagian tubuh yang pertama dipegang, dari sudut kiri atas pet. Efek menembus berpusat di sini,
    /// bukan di kursor, supaya bagian yang sudah muncul tidak hilang lagi saat kursor pindah.
    pusat_tembus: (f64, f64),
    /// Jendela atau workspace berubah sejak dunia pet terakhir diperbarui.
    dunia_usang: bool,
    jendela_dibuka: bool,
    jendela_ditutup: bool,
    /// Letak permukaan utama; ditanyakan lagi setelah ukurannya berubah.
    asal: Cell<Option<(i32, i32)>>,
    output: OutputState,
    shm: Shm,
    pool: SlotPool,
    permukaan: LayerSurface,
    viewport: WpViewport,
    gambar_pet: wl_surface::WlSurface,
    letak_pet: wl_subsurface::WlSubsurface,
    pet: Pet,
    /// Kapan saja pengguna minta diingatkan. Memakai jam dinding, supaya tetap benar setelah
    /// laptop tidur.
    pengingat: Vec<SystemTime>,
    pergi_sejak: Option<SystemTime>,
    jeda_tidur: Duration,
    /// Lama PC menyala saat terakhir diperiksa, untuk mengetahui bahwa laptop baru bangun.
    menyala: Option<Duration>,
    skala: u32,
    /// Ukuran permukaan utama; nol sampai compositor memberitahukannya.
    ukuran: (u32, u32),
    tampilan: Option<Tampilan>,
    /// Gambar terakhir belum ditampilkan compositor.
    menunggu_layar: bool,
    /// Area klik yang terakhir dipasang, dan kapan.
    area_klik: Option<(hyprland::Kotak, Instant)>,
    /// Animasi ganti workspace berlangsung sampai saat ini.
    transisi_sampai: Option<Instant>,
    gambar_terakhir: Instant,
    qh: QueueHandle<Layar>,
    terakhir: Instant,
    selesai: bool,
}

pub fn jalankan(pet: Pet, skala: u32, opsi: &Opsi) -> Result<(), Box<dyn Error>> {
    let koneksi = Connection::connect_to_env()?;
    let (global, antrean) = registry_queue_init(&koneksi)?;
    let qh = antrean.handle();
    let mut event_loop: EventLoop<Layar> = EventLoop::try_new()?;
    WaylandSource::new(koneksi, antrean).insert(event_loop.handle())?;

    let compositor = CompositorState::bind(&global, &qh)?;
    let layer_shell = LayerShell::bind(&global, &qh)
        .map_err(|e| format!("compositor ini tidak mendukung layer-shell: {e}"))?;
    let shm = Shm::bind(&global, &qh)?;

    let permukaan = layer_shell.create_layer_surface(
        &qh,
        compositor.create_surface(&qh),
        Layer::Bottom,
        Some("robomeng"),
        None,
    );
    permukaan.set_anchor(Anchor::all());
    permukaan.set_size(0, 0);
    permukaan.set_keyboard_interactivity(KeyboardInteractivity::None);
    permukaan.commit();

    let peregang: WpViewporter = global
        .bind(&qh, 1..=1, TanpaKejadian)
        .map_err(|e| format!("compositor ini tidak mendukung viewporter: {e}"))?;
    let viewport = peregang.get_viewport(permukaan.wl_surface(), &qh, TanpaKejadian);
    let subcompositor = SubcompositorState::bind(compositor.wl_compositor().clone(), &global, &qh)?;
    let (letak_pet, gambar_pet) =
        subcompositor.create_subsurface(permukaan.wl_surface().clone(), &qh);
    // Input diurus permukaan utama, supaya koordinatnya tetap selagi pet dipindah-pindah.
    gambar_pet.set_input_region(Some(Region::new(&compositor)?.wl_region()));
    let (w, h) = ukuran_kanvas(&pet, skala);
    let byte_gambar = (w * h * 4) as usize;

    let mut layar = Layar {
        registry: RegistryState::new(&global),
        compositor,
        seat: SeatState::new(&global, &qh),
        bentuk_kursor: CursorShapeManager::bind(&global, &qh).ok(),
        penunjuk: None,
        pengelola_seret: DataDeviceManagerState::bind(&global, &qh).ok(),
        penerima_seret: None,
        sentuhan: None,
        tekanan: None,
        penutup: Vec::new(),
        pusat_tembus: (0.0, 0.0),
        dunia_usang: true,
        jendela_dibuka: false,
        jendela_ditutup: false,
        asal: Cell::new(None),
        output: OutputState::new(&global, &qh),
        pool: SlotPool::new(byte_gambar * 3, &shm)?,
        shm,
        permukaan,
        viewport,
        gambar_pet,
        letak_pet,
        pet,
        pengingat: Vec::new(),
        pergi_sejak: None,
        jeda_tidur: opsi.tidur,
        menyala: pc::lama_menyala(),
        skala,
        ukuran: (0, 0),
        tampilan: None,
        menunggu_layar: false,
        area_klik: None,
        transisi_sampai: None,
        gambar_terakhir: Instant::now(),
        qh: qh.clone(),
        terakhir: Instant::now(),
        selesai: false,
    };

    // Pemberitahuan idle berlaku selama objeknya hidup, jadi disimpan sampai program selesai.
    let _idle = (!opsi.tidur.is_zero())
        .then(|| {
            let pemberi: ExtIdleNotifierV1 = global.bind(&qh, 1..=2, TanpaKejadian).ok()?;
            let ms = opsi.tidur.as_millis().try_into().unwrap_or(u32::MAX);
            let seat = layar.seat.seats().next()?;
            Some(pemberi.get_idle_notification(ms, &seat, &qh, DataIdle))
        })
        .flatten();
    pantau_kursor(&event_loop.handle())?;
    pantau_jendela(&event_loop.handle())?;
    pantau_pengingat(&event_loop.handle())?;
    for (fitur, pantau) in [
        (Fitur::Pc, pantau_pc as fn(&LoopHandle<Layar>) -> _),
        (Fitur::Musik, pantau_musik),
        (Fitur::Kerja, pantau_aplikasi),
        (Fitur::Waktu, pantau_waktu),
    ] {
        if opsi.aktif(fitur) {
            pantau(&event_loop.handle())?;
        }
    }
    // Soketnya dihapus saat program selesai.
    let _penerima = terima_perintah(&event_loop.handle())?;

    while !layar.selesai {
        event_loop.dispatch(layar.tunggu(), &mut layar)?;
        layar.maju();
        if layar.pet.perlu_tahu_tertutup() {
            // Bila tidak bisa dipastikan, anggap tertutup supaya pet pulang dengan animasi.
            let tertutup = layar.jendela_penutup().is_none_or(|j| !j.is_empty());
            layar.pet.beri_tahu_tertutup(tertutup);
        }
        let ditahan = |t: &Tekanan| !t.diseret && t.mulai.elapsed() >= LAMA_TAHAN;
        if layar.tekanan.as_ref().is_some_and(ditahan) {
            layar.angkat();
        }
        let macet = |t: &Tekanan| t.kabar_terakhir.elapsed() > SERETAN_MACET;
        if layar.tekanan.as_ref().is_some_and(macet) {
            layar.lepaskan(false);
        }
        let siap = !layar.menunggu_layar || layar.gambar_terakhir.elapsed() >= JEDA_TERTUTUP;
        if siap {
            layar.gambar();
        }
    }
    Ok(())
}

/// Tanyakan posisi kursor secara berkala supaya mata pet bisa mengikutinya.
fn pantau_kursor(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    let Some(socket) = hyprland::socket() else {
        return Ok(());
    };
    let (mut posisi, mut bergerak) = (None, None::<Instant>);
    handle.insert_source(Timer::from_duration(JEDA_KURSOR), move |_, _, layar| {
        if layar.pet.mengganggu() {
            if let Some((x, naik)) = hyprland::kursor(&socket).and_then(|p| layar.kursor_pet(p)) {
                layar.maju();
                layar.pet.kursor_mendekat(x, naik);
            }
        } else if layar.pet.mengejar() {
            layar.maju();
            layar.segarkan_kursor();
        } else if layar.pet.bisa_melirik() {
            let baru = hyprland::kursor(&socket);
            if let Some((x, naik)) = baru.and_then(|p| layar.kursor_pet(p)) {
                layar.pet.catat_kursor(x, naik);
            }
            if posisi.is_some() && baru != posisi {
                bergerak = Some(Instant::now());
            }
            posisi = baru;
            let baru_saja = bergerak.is_some_and(|t| t.elapsed() < KURSOR_DIAM);
            let arah = baru.filter(|_| baru_saja).and_then(|p| layar.arah(p));
            layar.maju();
            layar.pet.lirik(arah);
        }
        TimeoutAction::ToDuration(JEDA_KURSOR)
    })?;
    Ok(())
}

/// Dengarkan jendela dan workspace yang berubah, lalu perbarui dunia pet.
fn pantau_jendela(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    let (Some(socket), Some(kejadian)) = (hyprland::socket(), hyprland::socket_kejadian()) else {
        return Ok(());
    };
    // Tanpa kabar kejadian pet tetap jalan, hanya tidak bereaksi pada jendela.
    if let Ok(aliran) = UnixStream::connect(kejadian) {
        aliran.set_nonblocking(true)?;
        let mut sisa = Vec::new();
        let sumber = Generic::new(aliran, Interest::READ, Mode::Level);
        handle.insert_source(sumber, move |_, aliran, layar| {
            let mut potongan = [0; 4096];
            loop {
                match (&**aliran).read(&mut potongan) {
                    Ok(0) => return Ok(PostAction::Remove),
                    Ok(n) => sisa.extend_from_slice(&potongan[..n]),
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(_) => return Ok(PostAction::Remove),
                }
            }
            while let Some(akhir) = sisa.iter().position(|b| *b == b'\n') {
                let baris: Vec<u8> = sisa.drain(..=akhir).collect();
                layar.catat_kejadian(&baris);
            }
            Ok(PostAction::Continue)
        })?;
    }
    handle.insert_source(Timer::from_duration(JEDA_DUNIA), move |_, _, layar| {
        if (layar.dunia_usang || layar.pet.bertumpu() || layar.pet.bisa_mendarat())
            && let Some(dunia) = layar.lihat_dunia(&socket)
        {
            layar.dunia_usang = false;
            layar.maju();
            layar.pet.perbarui_dunia(dunia);
            if std::mem::take(&mut layar.jendela_dibuka) {
                layar.pet.jendela_dibuka();
            }
            if std::mem::take(&mut layar.jendela_ditutup) {
                layar.pet.jendela_ditutup();
            }
        }
        TimeoutAction::ToDuration(JEDA_DUNIA)
    })?;
    Ok(())
}

/// Periksa CPU, RAM, dan baterai secara berkala.
fn pantau_pc(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    let mut pemantau = pc::Pemantau::baru();
    handle.insert_source(Timer::immediate(), move |_, _, layar| {
        let kondisi = pemantau.periksa();
        layar.maju();
        layar.pet.catat_angka(pemantau.angka);
        layar.pet.perbarui_kondisi(kondisi);
        if let Some(lebih_terang) = pemantau.kecerahan_berubah() {
            layar.pet.kecerahan_berubah(lebih_terang);
        }
        TimeoutAction::ToDuration(pc::JEDA_PERIKSA)
    })?;
    Ok(())
}

/// Lihat aplikasi apa yang sedang dipakai, supaya pet bisa ikut-ikutan.
fn pantau_aplikasi(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    let Some(socket) = hyprland::socket() else {
        return Ok(());
    };
    let mut pemantau = aplikasi::Pemantau::default();
    handle.insert_source(Timer::immediate(), move |_, _, layar| {
        let aktif = hyprland::aplikasi_aktif(&socket);
        let kegiatan = pemantau.olah(aktif.as_deref().and_then(Kegiatan::dari_aplikasi));
        layar.maju();
        layar.pet.atur_kegiatan(kegiatan);
        TimeoutAction::ToDuration(aplikasi::JEDA_PERIKSA)
    })?;
    Ok(())
}

fn pantau_pengingat(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    handle.insert_source(Timer::from_duration(JEDA_PENGINGAT), |_, _, layar| {
        let sekarang = SystemTime::now();
        // Laptop yang ditidurkan sebelum sempat dianggap ditinggal.
        let menyala = pc::lama_menyala();
        let lalu = std::mem::replace(&mut layar.menyala, menyala);
        let lompat = match (menyala, lalu) {
            (Some(kini), Some(lalu)) => kini.saturating_sub(lalu),
            _ => Duration::ZERO,
        };
        if lompat > JEDA_PENGINGAT * 60 && layar.pergi_sejak.is_none() {
            layar.maju();
            layar.pet.pengguna_kembali(lompat);
        }
        let semula = layar.pengingat.len();
        layar.pengingat.retain(|t| *t > sekarang);
        if layar.pengingat.len() < semula {
            layar.maju();
            layar.segarkan_kursor();
            layar.pet.kabari(Laporan::Pengingat);
        }
        TimeoutAction::ToDuration(JEDA_PENGINGAT)
    })?;
    Ok(())
}

fn pantau_waktu(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    handle.insert_source(Timer::immediate(), |_, _, layar| {
        layar.maju();
        layar.segarkan_kursor();
        let w = Waktu::sekarang();
        layar.pet.atur_waktu(w);
        TimeoutAction::ToDuration(w.jeda())
    })?;
    Ok(())
}

/// Tanyakan dari utas lain apakah ada musik, karena pemutarnya bisa lambat menjawab.
fn pantau_musik(handle: &LoopHandle<Layar>) -> Result<(), Box<dyn Error>> {
    let (kirim, terima) = channel::channel();
    handle.insert_source(terima, |kabar, _, layar| {
        if let channel::Event::Msg(main) = kabar {
            layar.maju();
            layar.pet.atur_musik(main);
        }
    })?;
    thread::Builder::new()
        .name("musik".into())
        .stack_size(128 * 1024)
        .spawn(move || {
            let (mut pemantau, mut lalu) = (musik::Pemantau::default(), false);
            loop {
                let main = pemantau.periksa();
                if main != lalu && kirim.send(main).is_err() {
                    return;
                }
                lalu = main;
                thread::sleep(musik::JEDA_PERIKSA);
            }
        })?;
    Ok(())
}

/// Baca satu perintah tanpa menahan gerakan pet, lalu jalankan.
fn layani_pengirim<'l>(
    handle: &LoopHandle<'l, Layar>,
    aliran: UnixStream,
) -> Result<(), Box<dyn Error + 'l>> {
    aliran.set_nonblocking(true)?;
    let mut masukan = kendali::Masukan::default();
    let sumber = Generic::new(aliran, Interest::READ, Mode::Level);
    let tanda = handle.insert_source(sumber, move |_, aliran, layar| {
        let Some(perintah) = masukan.baca(&**aliran) else {
            return Ok(PostAction::Continue);
        };
        if let Some(p) = perintah {
            layar.perintah(p);
        }
        Ok(PostAction::Remove)
    })?;
    let pengatur = handle.clone();
    handle.insert_source(
        Timer::from_duration(kendali::BATAS_TUNGGU),
        move |_, _, _| {
            pengatur.remove(tanda);
            TimeoutAction::Drop
        },
    )?;
    Ok(())
}

/// Jalankan perintah yang dikirim lewat `--kirim`.
fn terima_perintah<'l>(
    handle: &LoopHandle<'l, Layar>,
) -> Result<Option<Penerima>, Box<dyn Error + 'l>> {
    let Some(penerima) = Penerima::buka() else {
        eprintln!("robomeng: pet ini tidak menerima perintah; mungkin sudah ada pet lain");
        return Ok(None);
    };
    let sumber = Generic::new(penerima.soket.try_clone()?, Interest::READ, Mode::Level);
    let pengatur = handle.clone();
    handle.insert_source(sumber, move |_, soket, _| {
        if let Ok((aliran, _)) = soket.accept() {
            // Satu pengirim yang gagal tidak boleh menghentikan pet.
            let _ = layani_pengirim(&pengatur, aliran);
        }
        Ok(PostAction::Continue)
    })?;
    Ok(Some(penerima))
}

/// Ukuran kanvas pet di layar, termasuk pinggirnya.
fn ukuran_kanvas(pet: &Pet, skala: u32) -> (i32, i32) {
    let (k, skala) = (pet.karakter(), skala as i32);
    let w = (k.lebar as i32 + PINGGIR_X * 2) * skala;
    let h = (k.tinggi as i32 + PINGGIR_ATAS + PINGGIR_BAWAH) * skala;
    (w, h)
}

impl Layar {
    fn perintah(&mut self, perintah: Perintah) {
        self.maju();
        self.segarkan_kursor();
        let pet = &mut self.pet;
        match perintah {
            Perintah::Ganti if pet.tersembunyi() => pet.munculkan(),
            Perintah::Sembunyi | Perintah::Ganti => pet.sembunyikan(),
            Perintah::Tampil => pet.munculkan(),
            Perintah::Coba(apa) => pet.coba(apa),
            Perintah::Kabar(l) => pet.kabari(l),
            Perintah::Warna(w) => {
                pet.ganti_warna(w);
                opsi::ingat("warna", w.nama());
            }
            Perintah::Aksesori(a) => {
                pet.ganti_aksesori(a);
                opsi::ingat("aksesori", a.nama());
            }
            Perintah::Ingatkan(lama) => {
                self.pengingat.push(SystemTime::now() + lama);
                pet.mencatat();
            }
            Perintah::BatalIngatkan => {
                self.pengingat.clear();
                pet.batal_lapor(Laporan::Pengingat);
            }
            Perintah::Info => self.tunjukkan_info(),
        }
    }

    fn tunjukkan_info(&mut self) {
        let w = Waktu::sekarang();
        self.pet.tunjukkan_info(w.jam, w.menit);
    }

    /// Letak kursor hanya dipantau saat pet diam, jadi bisa usang saat ada yang perlu dikabarkan.
    fn segarkan_kursor(&mut self) {
        let kursor = hyprland::socket().and_then(|s| hyprland::kursor(&s));
        if let Some((x, naik)) = kursor.and_then(|k| self.kursor_pet(k)) {
            self.pet.catat_kursor(x, naik);
        }
    }

    /// Berapa lama boleh menunggu sebelum memeriksa pet lagi.
    fn tunggu(&self) -> Duration {
        if self.menunggu_layar {
            JEDA_TERTUTUP.saturating_sub(self.gambar_terakhir.elapsed())
        } else if self.pet.bergerak() {
            Duration::from_millis(4)
        } else {
            let berikutnya = self.pet.berikutnya().min(JEDA_NAPAS);
            berikutnya.saturating_sub(self.terakhir.elapsed())
        }
    }

    fn sedang_transisi(&self) -> bool {
        self.transisi_sampai.is_some_and(|t| Instant::now() < t)
    }

    /// Samakan waktu pet dengan waktu sebenarnya. Dipanggil sebelum pet diberi kejadian baru.
    fn maju(&mut self) {
        let lewat = self.terakhir.elapsed();
        self.terakhir += lewat;
        self.pet.maju(lewat.min(JEDA_MAKS));
    }

    /// Sisi pet di layar.
    fn sisi(&self) -> (i32, i32) {
        let k = self.pet.karakter();
        (
            (k.lebar * self.skala) as i32,
            (k.tinggi * self.skala) as i32,
        )
    }

    /// Sudut kiri atas pet di permukaan utama.
    fn posisi(&self) -> (i32, i32) {
        let ke_layar = |v: f64| (v * f64::from(self.skala)).round() as i32;
        let (x, naik) = (ke_layar(self.pet.x()), ke_layar(self.pet.naik()));
        (x, self.ukuran.1 as i32 - self.sisi().1 - naik)
    }

    /// Sudut kiri atas permukaan utama dalam koordinat global.
    fn asal(&self) -> Option<(i32, i32)> {
        if self.asal.get().is_none() {
            self.asal
                .set(hyprland::asal_permukaan(&hyprland::socket()?));
        }
        self.asal.get()
    }

    /// Hanya nama kejadiannya yang dipakai; judul jendela tidak dibaca.
    fn catat_kejadian(&mut self, baris: &[u8]) {
        let nama = baris.split(|b| *b == b'>').next().unwrap_or_default();
        match nama {
            b"openwindow" => self.jendela_dibuka = true,
            b"closewindow" => self.jendela_ditutup = true,
            b"workspace" | b"activespecial" => {
                self.transisi_sampai = Some(Instant::now() + JEDA_TRANSISI);
            }
            b"movewindow"
            | b"fullscreen"
            | b"changefloatingmode"
            | b"focusedmon"
            | b"openlayer"
            | b"closelayer" => {}
            _ => return,
        }
        self.dunia_usang = true;
    }

    /// Susun jendela dan bar di sekitar pet, dalam piksel sprite.
    fn lihat_dunia(&self, socket: &PathBuf) -> Option<Dunia> {
        let (kiri, atas) = self.asal()?;
        let p = hyprland::pemandangan(socket)?;
        let (lebar, tinggi) = (self.ukuran.0 as i32, self.ukuran.1 as i32);
        let di_sini = |m: &&hyprland::Kotak| {
            (m.0..m.0 + m.2).contains(&kiri) && (m.1..m.1 + m.3).contains(&atas)
        };
        let monitor = p.monitor.iter().find(di_sini)?;
        let ke_sprite = |v: i32| f64::from(v) / f64::from(self.skala);
        Some(Dunia {
            jendela: p
                .jendela
                .iter()
                .filter(|(_, k)| k.0 < kiri + lebar && k.0 + k.2 > kiri)
                .map(|(id, k)| Jendela {
                    id: *id,
                    kiri: ke_sprite(k.0 - kiri),
                    lebar: ke_sprite(k.2),
                    atas: ke_sprite(atas + tinggi - k.1),
                    bawah: ke_sprite(atas + tinggi - k.1 - k.3),
                })
                .collect(),
            // Permukaan pet tidak sampai ke tepi monitor berarti tepi itu dipakai bar.
            bar_kiri: kiri - monitor.0 > TEBAL_BAR,
            bar_kanan: monitor.0 + monitor.2 - (kiri + lebar) > TEBAL_BAR,
            layar_penuh: p.layar_penuh,
        })
    }

    /// Jendela yang menutupi pet sekarang, dalam koordinat permukaan utama. `None` bila tidak bisa
    /// dipastikan.
    fn jendela_penutup(&self) -> Option<Vec<hyprland::Kotak>> {
        let (kiri, atas) = self.asal()?;
        let ((x, y), (w, h)) = (self.posisi(), self.sisi());
        let mut jendela = hyprland::penutup(&hyprland::socket()?, (kiri + x, atas + y, w, h))?;
        for j in &mut jendela {
            (j.0, j.1) = (j.0 - kiri, j.1 - atas);
        }
        Some(jendela)
    }

    /// Letak kursor (koordinat global) dari kiri permukaan dan dari lantai, dalam piksel sprite.
    /// `None` bila kursor di luar permukaan, misalnya di monitor lain.
    fn kursor_pet(&self, kursor: (i32, i32)) -> Option<(f64, f64)> {
        let (kiri, atas) = self.asal()?;
        let (x, y) = (kursor.0 - kiri, kursor.1 - atas);
        let (lebar, tinggi) = (self.ukuran.0 as i32, self.ukuran.1 as i32);
        let di_sini = (0..lebar).contains(&x) && (0..tinggi).contains(&y);
        let ke_sprite = |v: i32| f64::from(v) / f64::from(self.skala);
        di_sini.then(|| (ke_sprite(x), ke_sprite(tinggi - y)))
    }

    /// Arah kursor (koordinat global) dilihat dari pet.
    fn arah(&self, kursor: (i32, i32)) -> Option<Arah> {
        let (kiri, atas) = self.asal()?;
        let ((x, y), (w, h)) = (self.posisi(), self.sisi());
        let tengah = (kiri + x + w / 2, atas + y + h / 2);
        Arah::dari(kursor.0 - tengah.0, kursor.1 - tengah.1, w)
    }

    /// Kursor bergerak ke `(x, y)` di permukaan utama.
    fn kursor_bergerak(&mut self, (x, y): (f64, f64)) {
        let skala = f64::from(self.skala);
        let sebelumnya = self.sentuhan.replace((x, y));
        let Some(t) = &mut self.tekanan else {
            if let Some((px, py)) = sebelumnya {
                self.pet.diusap((x - px).hypot(y - py) / skala);
            }
            return;
        };
        t.kabar_terakhir = Instant::now();
        if t.diseret {
            let lantai = f64::from(self.ukuran.1);
            self.pet.diseret_ke((x / skala, (lantai - y) / skala));
        } else if (x - t.awal.0).hypot(y - t.awal.1) > JARAK_SERET {
            self.angkat();
        }
    }

    /// Mulai menyeret pet dari titik yang sedang dipegang kursor.
    fn angkat(&mut self) {
        // Hanya bila pet masih di belakang; yang ditangkap di udara sudah ada di depan.
        let di_belakang = !self.pet.di_depan();
        let seluruh_layar = (0, 0, self.ukuran.0 as i32, self.ukuran.1 as i32);
        let penutup = di_belakang.then(|| self.jendela_penutup().unwrap_or(vec![seluruh_layar]));
        let (Some(t), Some((x, y))) = (&mut self.tekanan, self.sentuhan) else {
            return;
        };
        t.diseret = true;
        let skala = f64::from(self.skala);
        let (kiri, atas) = self.posisi();
        let lantai = f64::from(self.ukuran.1);
        self.pet.mulai_diseret(
            ((x - f64::from(kiri)) / skala, (y - f64::from(atas)) / skala),
            (x / skala, (lantai - y) / skala),
        );
        self.pusat_tembus = (x - f64::from(kiri), y - f64::from(atas));
        self.penutup = penutup.unwrap_or_default();
        if !self.penutup.is_empty() {
            self.pet.mulai_menembus();
        }
        if let Some(p) = &self.penunjuk {
            p.ubah_bentuk(Shape::Grabbing);
        }
    }

    /// Tombol dilepas. Tekanan yang tidak bergeser adalah klik, kecuali terputus di tengah jalan.
    fn lepaskan(&mut self, boleh_klik: bool) {
        let Some(t) = self.tekanan.take() else {
            return;
        };
        if t.diseret {
            self.pet.dilepas();
            if let Some(p) = &self.penunjuk {
                p.ubah_bentuk(Shape::Grab);
            }
        } else if boleh_klik {
            self.pet.diklik();
        }
    }

    fn gambar(&mut self) {
        if self.ukuran.0 == 0 || self.ukuran.1 == 0 {
            return;
        }
        let (frame, cermin) = self.pet.gambar();
        let bentuk = self.pet.bentuk();
        let skala = self.skala as i32;
        let ke_layar = |v: f64| (v * f64::from(skala)).round() as i32;
        let posisi = self.posisi();
        // Kanvas tidak boleh keluar dari layar: sebagian compositor menggepengkan subsurface
        // yang melewati tepi. Selisihnya diganti dengan menggeser gambar di dalam kanvas.
        let mut kanvas = ukuran_kanvas(&self.pet, self.skala);
        // Berjalan di dalam strip selebar layar, supaya letak subsurface tidak perlu berubah.
        if self.pet.berjalan() {
            kanvas.0 = self.ukuran.0 as i32;
        }
        let jepit = |v: i32, layar: u32, sisi: i32| v.clamp(0, (layar as i32 - sisi).max(0));
        let kiri = jepit(posisi.0 - PINGGIR_X * skala, self.ukuran.0, kanvas.0);
        let atas = jepit(posisi.1 - PINGGIR_ATAS * skala, self.ukuran.1, kanvas.1);
        let baru = Tampilan {
            gambar: frame.piksel.as_ptr(),
            letak: Letak {
                x: posisi.0 - kiri,
                y: posisi.1 - atas + ke_layar(self.pet.turun()),
                skala,
                cermin,
                tinggi: ke_layar(bentuk.regang * f64::from(self.pet.karakter().tinggi)),
                sudut: SudutBulat::dari(bentuk.sudut),
                kunci_telapak: bentuk.kunci_telapak,
                tumpuan: ke_layar(bentuk.tumpuan),
            },
            kanvas: (kiri, atas),
            ukuran_kanvas: kanvas,
            posisi,
            di_depan: self.pet.di_depan(),
            bisa_disentuh: self.pet.bisa_disentuh(),
            ditekan: self.tekanan.is_some(),
            ukuran: self.ukuran,
            tembus: self.pet.menembus(),
        };
        let lama = self.tampilan.replace(baru);
        if lama == Some(baru) {
            return;
        }
        if let Err(e) = self.tampilkan(lama, baru) {
            return self.gagal(e.as_ref());
        }
        self.menunggu_layar = true;
        self.gambar_terakhir = Instant::now();
    }

    fn tampilkan(&mut self, lama: Option<Tampilan>, baru: Tampilan) -> Result<(), Box<dyn Error>> {
        let gambar_berubah = lama.is_none_or(|l| {
            (l.gambar, l.letak, l.tembus, l.ukuran_kanvas)
                != (baru.gambar, baru.letak, baru.tembus, baru.ukuran_kanvas)
        });
        let area = self.area_klik_baru(baru);
        let susul_area = self.area_klik.is_none_or(|(a, kapan)| {
            let boleh_ditunda = self.pet.berjalan() && !baru.ditekan;
            let ditunda = self.sedang_transisi() || kapan.elapsed() < JEDA_AREA_KLIK;
            a != area && !(boleh_ditunda && ditunda)
        });
        let letak_berubah = lama.is_none_or(|l| {
            (l.kanvas, l.ukuran, l.di_depan) != (baru.kanvas, baru.ukuran, baru.di_depan)
        });

        if !letak_berubah && !susul_area {
            // Minta kabar saat gambar ini tampil, supaya gambar berikutnya pas dengan refresh layar.
            let pet = &self.gambar_pet;
            pet.frame(&self.qh, FrameCallbackData(pet.clone()));
            if gambar_berubah {
                self.gambar_pet(lama, baru)?;
            } else {
                self.gambar_pet.commit();
            }
            return Ok(());
        }

        // Gambar, letak, dan lapisan harus berganti bersamaan.
        self.letak_pet.set_sync();
        if lama.is_none_or(|l| l.ukuran != baru.ukuran) {
            self.siapkan_dasar()?;
        }
        if gambar_berubah {
            self.gambar_pet(lama, baru)?;
        }
        if lama.is_none_or(|l| l.kanvas != baru.kanvas) {
            self.letak_pet.set_position(baru.kanvas.0, baru.kanvas.1);
        }
        if lama.is_some_and(|l| l.di_depan != baru.di_depan) {
            self.permukaan.set_layer(if baru.di_depan {
                Layer::Top
            } else {
                Layer::Bottom
            });
        }
        if susul_area {
            self.pasang_area_klik(area)?;
        }
        let permukaan = self.permukaan.wl_surface();
        permukaan.frame(&self.qh, FrameCallbackData(permukaan.clone()));
        self.permukaan.commit();
        self.letak_pet.set_desync();
        Ok(())
    }

    fn gagal(&mut self, e: &dyn Error) {
        eprintln!("robomeng: gagal menggambar: {e}");
        self.selesai = true;
    }

    /// Satu piksel transparan yang diregangkan seukuran layar.
    fn siapkan_dasar(&mut self) -> Result<(), Box<dyn Error>> {
        let format = wl_shm::Format::Argb8888;
        let (buffer, kanvas) = self.pool.create_buffer(1, 1, 4, format)?;
        kanvas.fill(0);
        buffer.attach_to(self.permukaan.wl_surface())?;
        self.permukaan.wl_surface().damage_buffer(0, 0, 1, 1);
        let (w, h) = (self.ukuran.0 as i32, self.ukuran.1 as i32);
        self.viewport.set_destination(w, h);
        Ok(())
    }

    fn gambar_pet(&mut self, lama: Option<Tampilan>, t: Tampilan) -> Result<(), Box<dyn Error>> {
        let (w, h) = t.ukuran_kanvas;
        let format = wl_shm::Format::Argb8888;
        let (buffer, kanvas) = self.pool.create_buffer(w, h, w * 4, format)?;
        kanvas.fill(0);
        let k = self.pet.karakter();
        let sisi = (k.lebar as i32, k.tinggi as i32);
        lukis(
            &self.pet.gambar().0.piksel,
            sisi,
            kanvas,
            w as usize,
            t.letak,
        );
        if let Some((cara, maju)) = t.tembus {
            let (kiri, atas) = t.kanvas;
            let ke_kanvas = |j: &hyprland::Kotak| (j.0 - kiri, j.1 - atas, j.2, j.3);
            let jendela: Vec<_> = self.penutup.iter().map(ke_kanvas).collect();
            let tirai = Tirai {
                cara,
                maju,
                pusat: (
                    f64::from(t.letak.x) + self.pusat_tembus.0,
                    f64::from(t.letak.y) + self.pusat_tembus.1,
                ),
                jendela: &jendela,
            };
            tembuskan(kanvas, w as usize, t.letak, &tirai);
        }
        buffer.attach_to(&self.gambar_pet)?;
        // Di strip yang lebar, cukup sekitar letak pet yang lama dan yang baru.
        let sekitar = ukuran_kanvas(&self.pet, self.skala).0;
        let pinggir = PINGGIR_X * self.skala as i32;
        match lama.filter(|l| l.ukuran_kanvas == t.ukuran_kanvas) {
            Some(l) => {
                let kiri = l.letak.x.min(t.letak.x) - pinggir;
                let kanan = l.letak.x.max(t.letak.x) - pinggir + sekitar;
                self.gambar_pet.damage_buffer(kiri, 0, kanan - kiri, h);
            }
            None => self.gambar_pet.damage_buffer(0, 0, w, h),
        }
        self.gambar_pet.commit();
        Ok(())
    }

    /// Hanya kotak pet yang menerima klik, dan tidak ada sama sekali selama mengintip. Selama tombol
    /// ditahan seluruh layar dipakai, supaya seretan tidak putus saat kursor mendahului pet.
    fn area_klik_baru(&self, t: Tampilan) -> hyprland::Kotak {
        if t.ditekan {
            (0, 0, self.ukuran.0 as i32, self.ukuran.1 as i32)
        } else if t.bisa_disentuh {
            let (w, h) = self.sisi();
            (t.posisi.0, t.posisi.1, w, h)
        } else {
            (0, 0, 0, 0)
        }
    }

    fn pasang_area_klik(&mut self, a: hyprland::Kotak) -> Result<(), Box<dyn Error>> {
        let area = Region::new(&self.compositor)?;
        if a.2 > 0 {
            area.add(a.0, a.1, a.2, a.3);
        }
        let permukaan = self.permukaan.wl_surface();
        permukaan.set_input_region(Some(area.wl_region()));
        self.area_klik = Some((a, Instant::now()));
        Ok(())
    }
}

impl LayerShellHandler for Layar {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.selesai = true;
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        ukuran: LayerSurfaceConfigure,
        _: u32,
    ) {
        self.ukuran = ukuran.new_size;
        self.asal.set(None);
        self.dunia_usang = true;
        let (w, h) = self.sisi();
        let batas = f64::from(self.ukuran.0 as i32 - w) / f64::from(self.skala);
        let langit = f64::from(self.ukuran.1 as i32 - h) / f64::from(self.skala);
        self.pet.atur_batas(batas, langit);
    }
}

impl CompositorHandler for Layar {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {
        self.menunggu_layar = false;
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
        self.asal.set(None);
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for Layar {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl SeatHandler for Layar {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        kemampuan: Capability,
    ) {
        if kemampuan != Capability::Pointer || self.penunjuk.is_some() {
            return;
        }
        if let Ok(pointer) = self.seat.get_pointer(qh, &seat) {
            let pengelola = self.pengelola_seret.as_ref();
            self.penerima_seret = pengelola.map(|p| p.get_data_device(qh, &seat));
            let bentuk = self.bentuk_kursor.as_ref();
            let bentuk = bentuk.map(|b| b.get_shape_device(&pointer, qh));
            self.penunjuk = Some(Penunjuk {
                pointer,
                bentuk,
                serial: 0,
            });
        }
    }
    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        kemampuan: Capability,
    ) {
        if kemampuan == Capability::Pointer
            && let Some(p) = self.penunjuk.take()
        {
            if let Some(bentuk) = p.bentuk {
                bentuk.destroy();
            }
            p.pointer.release();
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for Layar {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        kejadian: &[PointerEvent],
    ) {
        self.maju();
        for k in kejadian {
            match k.kind {
                PointerEventKind::Enter { serial } => {
                    if let Some(p) = &mut self.penunjuk {
                        p.serial = serial;
                        p.ubah_bentuk(Shape::Grab);
                    }
                    self.sentuhan = Some(k.position);
                    self.pet.disentuh();
                }
                PointerEventKind::Motion { .. } => self.kursor_bergerak(k.position),
                PointerEventKind::Leave { .. } => {
                    self.sentuhan = None;
                    self.lepaskan(false);
                }
                PointerEventKind::Press {
                    button: BTN_LEFT, ..
                } => {
                    self.sentuhan = Some(k.position);
                    self.tekanan = Some(Tekanan {
                        awal: k.position,
                        mulai: Instant::now(),
                        diseret: false,
                        kabar_terakhir: Instant::now(),
                    });
                }
                PointerEventKind::Release {
                    button: BTN_LEFT, ..
                } => self.lepaskan(true),
                PointerEventKind::Press {
                    button: BTN_RIGHT, ..
                } if self.tekanan.is_none() => self.tunjukkan_info(),
                PointerEventKind::Axis { vertical: v, .. } => {
                    // Panel sentuh tidak mengirim hitungan roda, hanya jaraknya.
                    let putaran = match (v.value120, v.discrete) {
                        (0, 0) => v.absolute / JARAK_GULIR,
                        (0, n) => f64::from(n),
                        (n, _) => f64::from(n) / 120.0,
                    };
                    if putaran != 0.0 {
                        self.pet.digulir(putaran);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Layar {
    fn seretan(&self) -> Option<DragOffer> {
        self.penerima_seret.as_ref()?.data().drag_offer()
    }
}

/// Seretan dari aplikasi lain. Isinya tidak pernah diminta; cukup diketahui bahwa itu file.
impl DataDeviceHandler for Layar {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlDataDevice,
        _: f64,
        _: f64,
        _: &wl_surface::WlSurface,
    ) {
        let Some(s) = self.seretan() else {
            return;
        };
        if s.with_mime_types(|m| m.iter().any(|m| m == TIPE_FILE)) {
            s.accept_mime_type(s.serial, Some(TIPE_FILE.into()));
            s.set_actions(DndAction::Copy, DndAction::Copy);
            self.maju();
            self.pet.file_datang();
        } else {
            s.accept_mime_type(s.serial, None);
        }
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {
        self.maju();
        self.pet.file_pergi();
    }
    fn motion(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice, _: f64, _: f64) {}
    fn selection(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {}
    fn drop_performed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {
        if let Some(s) = self.seretan() {
            // Tanpa `finish`, pengirimnya menganggap seretan batal, jadi filenya pasti utuh.
            s.destroy();
        }
        self.maju();
        self.pet.file_dilepas();
    }
}

impl DataOfferHandler for Layar {
    fn source_actions(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }
    fn selected_action(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }
}

/// Untuk objek yang tidak pernah mengirim kejadian.
struct TanpaKejadian;

macro_rules! tanpa_kejadian {
    ($($objek:ty => $kejadian:ty),+ $(,)?) => {$(
        impl Dispatch2<$objek, Layar> for TanpaKejadian {
            fn event(
                &self,
                _: &mut Layar,
                _: &$objek,
                _: $kejadian,
                _: &Connection,
                _: &QueueHandle<Layar>,
            ) {
            }
        }
    )+};
}

tanpa_kejadian!(
    ExtIdleNotifierV1 => ext_idle_notifier_v1::Event,
    WpViewporter => wp_viewporter::Event,
    WpViewport => wp_viewport::Event,
);

struct DataIdle;

impl Dispatch2<ExtIdleNotificationV1, Layar> for DataIdle {
    fn event(
        &self,
        layar: &mut Layar,
        _: &ExtIdleNotificationV1,
        kejadian: ext_idle_notification_v1::Event,
        _: &Connection,
        _: &QueueHandle<Layar>,
    ) {
        layar.maju();
        match kejadian {
            ext_idle_notification_v1::Event::Idled => {
                // Kabarnya baru datang setelah PC tidak disentuh selama ini.
                layar.pergi_sejak = SystemTime::now().checked_sub(layar.jeda_tidur);
                layar.pet.pengguna_pergi();
            }
            ext_idle_notification_v1::Event::Resumed => {
                // Jam dinding, supaya waktu laptop tidur ikut dihitung.
                let lama = layar.pergi_sejak.take().and_then(|t| t.elapsed().ok());
                layar.pet.pengguna_kembali(lama.unwrap_or_default());
            }
            _ => {}
        }
    }
}

impl ShmHandler for Layar {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Layar {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

delegate_registry!(Layar);
delegate_dispatch2!(Layar);
