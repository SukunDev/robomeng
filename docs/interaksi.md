# Riset interaksi

Tanggal: 2026-12-31. Acuan: kode sumber Hyprland v0.57.2, spesifikasi protokol Wayland, dan SCTK 0.21.1. Sudah dibuat: klik, usap, seret, lempar, mata mengikuti kursor, dan tidur saat idle; diuji di sway headless dengan penunjuk virtual, fokus keyboard tidak berpindah. Seret file dan putaran roda ditambahkan kemudian dan diuji dengan cara yang sama; file-nya hanya dikenali tipenya, isinya tidak diminta.

## Kesimpulan

Pet bisa di-hover, diklik, di-scroll, dan diseret tanpa mengambil fokus keyboard, asalkan `KeyboardInteractivity::None` dipertahankan. Area klik cukup dibatasi ke kotak pet. Pet yang tertutup jendela tidak bisa diklik.

## Yang mungkin dibuat

| Interaksi | Cara | Catatan |
|---|---|---|
| Hover, klik, elus, scroll | area input seukuran pet | bind mouse di Hyprland bisa menelan klik |
| Mata mengikuti kursor | tanya `cursorpos` ke socket Hyprland 5-10 kali per detik | terukur median 0,17 ms per permintaan; pasang timeout dan tutup koneksi |
| Seret | tahan tombol, ikuti gerakan pointer | lihat risiko 1; mengangkat tinggi butuh permukaan setinggi layar |
| Tidur saat idle | `ext-idle-notify-v1` | didukung; bisa menghormati atau mengabaikan pemutaran video |
| Bereaksi ke jendela dan workspace | event dari `.socket2.sock` | judul jendela bisa berisi koma; harus dibaca terus |
| Seret file ke pet | `wl_data_device`, tipe `text/uri-list` | mungkin, keyakinan sedang |

## Risiko

1. Di workspace kosong, seretan bisa putus begitu kursor keluar dari area pet. Saat tombol ditekan, perluas area input ke seluruh permukaan, lalu pulihkan saat dilepas.
2. Area klik harus ikut bergeser saat pet berjalan.
3. Saat mengintip di depan jendela, area klik pet menghalangi klik ke jendela. Lebih aman tetap klik-tembus selama mengintip.
4. Permukaan setinggi layar memakan sekitar 8 MB per gambar. Diatasi dengan permukaan satu piksel yang diregangkan (`wp_viewporter`) dan subsurface seukuran pet.
5. Perilaku fokus dan format IPC bisa berubah antarversi Hyprland.

## Pelajaran dari pet lain

- Desktop Goose mencuri kursor, dan orang jadi sulit bekerja. Jangan ganggu kursor.
- Pengguna Shijima-Qt meminta klik tembus dan sembunyi saat layar penuh.
- wayland-bongocat perlu izin membaca input keyboard. Hindari.
- Sediakan cara cepat menyembunyikan pet.

## Sumber

- [Hyprland InputManager.cpp](https://github.com/hyprwm/Hyprland/blob/v0.57.2/src/managers/input/InputManager.cpp), [S2.cpp](https://github.com/hyprwm/Hyprland/blob/v0.57.2/src/ipc/s2/S2.cpp), [DataDevice.cpp](https://github.com/hyprwm/Hyprland/blob/v0.57.2/src/protocols/core/DataDevice.cpp)
- [Wiki Hyprland: IPC](https://wiki.hypr.land/IPC/), [spesifikasi layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)
- [Desktop Goose](https://samperson.itch.io/desktop-goose), [Shijima-Qt](https://github.com/pixelomer/Shijima-Qt), [wayland-bongocat](https://github.com/saatvik333/wayland-bongocat), [VPet](https://github.com/LorisYounger/VPet)
