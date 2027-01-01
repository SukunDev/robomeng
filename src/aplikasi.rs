//! Jenis pekerjaan pengguna, ditebak dari nama aplikasi yang sedang aktif. Judul jendela tidak
//! dipakai.

use std::time::Duration;

/// Seberapa sering aplikasi aktif ditanyakan.
pub const JEDA_PERIKSA: Duration = Duration::from_secs(3);
/// Aplikasi harus dipakai selama ini dulu, supaya pet tidak ikut heboh saat pengguna hanya lewat.
const KALI_MULAI: u32 = 5;
const KALI_SELESAI: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kegiatan {
    Koding,
    Menggambar,
    Bermain,
    Membaca,
}

/// Potongan nama aplikasi, dalam huruf kecil. Diperiksa dari atas.
const DAFTAR: &[(Kegiatan, &[&str])] = &[
    (
        Kegiatan::Bermain,
        &[
            "steam_app_",
            "gamescope",
            "minecraft",
            "retroarch",
            "lutris",
            "heroic",
            "steam",
        ],
    ),
    (
        Kegiatan::Menggambar,
        &[
            "aseprite",
            "gimp",
            "krita",
            "inkscape",
            "blender",
            "figma",
            "pixelorama",
            "libresprite",
        ],
    ),
    (
        Kegiatan::Koding,
        &[
            "code",
            "codium",
            "zed",
            "jetbrains",
            "neovide",
            "emacs",
            "sublime",
            "cursor",
            "kitty",
            "alacritty",
            "foot",
            "ghostty",
            "wezterm",
            "konsole",
            "terminal",
        ],
    ),
    (
        Kegiatan::Membaca,
        &[
            "firefox",
            "chrom",
            "brave",
            "zen",
            "vivaldi",
            "librewolf",
            "zathura",
            "okular",
            "evince",
            "papers",
            "foliate",
            "obsidian",
        ],
    ),
];

impl Kegiatan {
    pub fn dari_aplikasi(nama: &str) -> Option<Self> {
        let nama = nama.to_lowercase();
        DAFTAR
            .iter()
            .find(|(_, potongan)| potongan.iter().any(|p| nama.contains(p)))
            .map(|(k, _)| *k)
    }
}

/// Meredam pergantian aplikasi yang sebentar.
#[derive(Default)]
pub struct Pemantau {
    kegiatan: Option<Kegiatan>,
    calon: Option<Kegiatan>,
    kali: u32,
}

impl Pemantau {
    /// Kegiatan yang berlaku setelah melihat aplikasi yang aktif sekarang.
    pub fn olah(&mut self, sekarang: Option<Kegiatan>) -> Option<Kegiatan> {
        self.kali = if sekarang == self.calon {
            self.kali + 1
        } else {
            1
        };
        self.calon = sekarang;
        if sekarang != self.kegiatan {
            if self.kali >= KALI_MULAI {
                self.kegiatan = sekarang;
            } else if self.kali >= KALI_SELESAI {
                self.kegiatan = None;
            }
        }
        self.kegiatan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplikasi_dikenali_dari_namanya() {
        for (nama, kegiatan) in [
            ("kitty", Some(Kegiatan::Koding)),
            ("code-oss", Some(Kegiatan::Koding)),
            ("Aseprite", Some(Kegiatan::Menggambar)),
            ("steam_app_570", Some(Kegiatan::Bermain)),
            ("google-chrome", Some(Kegiatan::Membaca)),
            ("org.gnome.Nautilus", None),
            ("", None),
        ] {
            assert_eq!(Kegiatan::dari_aplikasi(nama), kegiatan, "{nama}");
        }
    }

    #[test]
    fn berpindah_sebentar_tidak_dihitung() {
        let (koding, baca) = (Some(Kegiatan::Koding), Some(Kegiatan::Membaca));
        let mut p = Pemantau::default();
        let mut lihat = |k, kali| (0..kali).map(|_| p.olah(k)).last().unwrap();
        assert_eq!(lihat(koding, 4), None);
        assert_eq!(lihat(koding, 1), koding);
        assert_eq!(lihat(baca, 2), koding, "hanya menengok");
        assert_eq!(lihat(koding, 1), koding);
        assert_eq!(lihat(baca, 3), None, "sudah berhenti koding");
        assert_eq!(lihat(baca, 2), baca);
    }
}
