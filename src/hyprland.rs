//! Posisi kursor dan jendela dari Hyprland. Di compositor lain fitur ini mati dengan sendirinya.

use std::{
    collections::HashMap,
    env,
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

use serde_json::Value;

/// Batas tunggu balasan, supaya pet tidak pernah menahan Hyprland atau dirinya sendiri.
const BATAS_TUNGGU: Duration = Duration::from_millis(50);

pub fn socket() -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?);
    let sesi = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    Some(folder.join("hypr").join(sesi).join(".socket.sock"))
}

/// Posisi kursor dalam koordinat global.
pub fn kursor(socket: &PathBuf) -> Option<(i32, i32)> {
    baca(&tanya(socket, "cursorpos")?)
}

fn baca(balasan: &str) -> Option<(i32, i32)> {
    let (x, y) = balasan.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// Kotak dalam koordinat global: x, y, lebar, tinggi.
pub type Kotak = (i32, i32, i32, i32);

/// Sudut kiri atas permukaan milik proses ini, dalam koordinat global. Tidak selalu sama dengan sudut
/// monitor, karena bar bisa memakai sebagian tepinya.
pub fn asal_permukaan(socket: &PathBuf) -> Option<(i32, i32)> {
    cari_permukaan(&tanya(socket, "j/layers")?, std::process::id())
}

fn cari_permukaan(layers: &str, pid: u32) -> Option<(i32, i32)> {
    let monitor: HashMap<String, Value> = serde_json::from_str(layers).ok()?;
    let milik_kita = monitor
        .values()
        .filter_map(|m| m["levels"].as_object())
        .flat_map(|tingkat| tingkat.values())
        .filter_map(Value::as_array)
        .flatten()
        .find(|p| p["pid"].as_i64() == Some(i64::from(pid)))?;
    Some((
        milik_kita["x"].as_i64()? as i32,
        milik_kita["y"].as_i64()? as i32,
    ))
}

/// Yang terlihat di layar sekarang.
pub struct Pemandangan {
    /// Pengenal dan letak tiap jendela.
    pub jendela: Vec<(u64, Kotak)>,
    pub monitor: Vec<Kotak>,
    pub layar_penuh: bool,
}

pub fn pemandangan(socket: &PathBuf) -> Option<Pemandangan> {
    baca_pemandangan(&tanya(socket, "j/clients")?, &tanya(socket, "j/monitors")?)
}

/// Jendela yang sedang terlihat dan menutupi sebagian atau seluruh `kotak`.
pub fn penutup(socket: &PathBuf, kotak: Kotak) -> Option<Vec<Kotak>> {
    Some(pemandangan(socket)?.menutupi(kotak))
}

impl Pemandangan {
    fn menutupi(&self, (x, y, w, h): Kotak) -> Vec<Kotak> {
        let kena =
            |(jx, jy, jw, jh): &Kotak| *jx < x + w && x < jx + jw && *jy < y + h && y < jy + jh;
        self.jendela.iter().map(|(_, k)| *k).filter(kena).collect()
    }
}

fn baca_pemandangan(jendela: &str, monitor: &str) -> Option<Pemandangan> {
    let jendela: Vec<Value> = serde_json::from_str(jendela).ok()?;
    let monitor: Vec<Value> = serde_json::from_str(monitor).ok()?;
    let tampil: Vec<i64> = monitor
        .iter()
        .flat_map(|m| [&m["activeWorkspace"]["id"], &m["specialWorkspace"]["id"]])
        .filter_map(Value::as_i64)
        .filter(|id| *id != 0)
        .collect();
    let angka = |v: &Value| v.as_i64().unwrap_or(0) as i32;
    let terlihat: Vec<&Value> = jendela
        .iter()
        .filter(|j| {
            let ws = j["workspace"]["id"].as_i64();
            j["mapped"] != false && j["hidden"] != true && ws.is_some_and(|id| tampil.contains(&id))
        })
        .collect();
    let alamat = |j: &Value| {
        let a = j["address"].as_str().unwrap_or_default();
        u64::from_str_radix(a.trim_start_matches("0x"), 16).unwrap_or(0)
    };
    Some(Pemandangan {
        // 2 berarti layar penuh; 1 hanya dimaksimalkan.
        layar_penuh: terlihat
            .iter()
            .any(|j| j["fullscreen"].as_i64().is_some_and(|f| f >= 2)),
        jendela: terlihat
            .iter()
            .map(|j| {
                let (at, size) = (&j["at"], &j["size"]);
                let kotak = (
                    angka(&at[0]),
                    angka(&at[1]),
                    angka(&size[0]),
                    angka(&size[1]),
                );
                (alamat(j), kotak)
            })
            .collect(),
        monitor: monitor
            .iter()
            .map(|m| {
                let skala = m["scale"].as_f64().filter(|s| *s > 0.0).unwrap_or(1.0);
                let sisi = |nama: &str| (f64::from(angka(&m[nama])) / skala).round() as i32;
                (
                    angka(&m["x"]),
                    angka(&m["y"]),
                    sisi("width"),
                    sisi("height"),
                )
            })
            .collect(),
    })
}

/// Nama aplikasi yang sedang aktif. Judul jendelanya diabaikan.
pub fn aplikasi_aktif(socket: &PathBuf) -> Option<String> {
    let jendela: Value = serde_json::from_str(&tanya(socket, "j/activewindow")?).ok()?;
    Some(jendela["class"].as_str()?.to_owned())
}

/// Socket yang mengabarkan kejadian.
pub fn socket_kejadian() -> Option<PathBuf> {
    Some(socket()?.with_file_name(".socket2.sock"))
}

fn tanya(socket: &PathBuf, perintah: &str) -> Option<String> {
    let mut s = UnixStream::connect(socket).ok()?;
    s.set_read_timeout(Some(BATAS_TUNGGU)).ok()?;
    s.set_write_timeout(Some(BATAS_TUNGGU)).ok()?;
    s.write_all(perintah.as_bytes()).ok()?;
    let mut balasan = String::new();
    s.read_to_string(&mut balasan).ok()?;
    Some(balasan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membaca_balasan_cursorpos() {
        assert_eq!(baca("682, 735"), Some((682, 735)));
        assert_eq!(baca("-20, 4\n"), Some((-20, 4)));
        assert_eq!(baca("unknown request"), None);
    }

    #[test]
    fn hanya_jendela_yang_terlihat_dianggap_menutupi() {
        let monitor =
            r#"[{"activeWorkspace":{"id":2},"specialWorkspace":{"address":"","name":""}}]"#;
        let jendela = |ws: i32, x: i32| {
            format!(
                r#"[{{"mapped":true,"hidden":false,"at":[{x},0],"size":[500,1080],"workspace":{{"id":{ws}}}}}]"#
            )
        };
        let pet = (600, 950, 128, 128);
        let lihat = |j: &str| Some(baca_pemandangan(j, monitor)?.menutupi(pet));
        assert_eq!(lihat(&jendela(2, 400)), Some(vec![(400, 0, 500, 1080)]));
        assert_eq!(lihat(&jendela(2, 0)), Some(vec![]), "di sebelahnya");
        assert_eq!(lihat(&jendela(3, 400)), Some(vec![]), "workspace lain");
        assert_eq!(lihat("bukan json"), None);
    }

    #[test]
    fn letak_permukaan_memperhitungkan_bar_di_samping() {
        let layers = r#"{"eDP-1":{"levels":{
            "0":[{"namespace":"bar","pid":5,"x":0,"y":0}],
            "1":[{"namespace":"robomeng","pid":42,"x":76,"y":0}],"2":[]}}}"#;
        assert_eq!(cari_permukaan(layers, 42), Some((76, 0)));
        assert_eq!(cari_permukaan(layers, 7), None);
    }
}
