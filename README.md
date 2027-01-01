# robomeng

Robomeng adalah robot kucing pixel art yang berjalan di desktop Wayland. Ia merespons interaksi dan sesekali bermain di sekitar bar serta jendela.

![Robomeng berjalan](assets/karakter/robot-kucing/pratinjau-walk.gif)

## Fitur

- Berjalan di tepi bawah layar, bermain bola, meniup gelembung, atau menyiram tanaman
- Bereaksi saat diklik, diusap, digulir, diseret, dilempar, atau diberi file
- Menampilkan jam, baterai, CPU, dan RAM di mukanya saat diklik kanan
- Mengintip ke depan jendela
- Sesekali mencari perhatian saat Anda bekerja
- Kepanasan saat CPU sibuk, kekenyangan saat RAM penuh, lemas saat baterai lemah
- Berjoget saat ada musik
- Meniru pekerjaan Anda di Hyprland: koding, menggambar, bermain game, atau membaca
- Mengabarkan build yang sukses atau gagal, mengingatkan sesuai permintaan, dan menyuruh tidur saat larut malam
- Tidur setelah PC tidak disentuh
- Mengikuti dan kadang mengejar kursor di Hyprland
- Bermain dengan bar dan jendela di Hyprland

## Kebutuhan

Rust dan compositor Wayland dengan layer-shell, seperti Hyprland atau Sway. Mengikuti kursor dan bermain dengan bar serta jendela khusus Hyprland.

## Menjalankan

```sh
git clone https://github.com/SukunDev/robomeng.git
cd robomeng
cargo run --release
```

## Opsi

| Opsi | Nilai bawaan |
|---|---|
| `--karakter <folder>` | Karakter bawaan `assets/karakter/robot-kucing` |
| `--skala <1-16>` | Ukuran tampil 128 piksel |
| `--warna <nama>` | `krem`; pilihan lain `hitam`, `oranye`, `abu`, `mint`, `merah-muda` |
| `--aksesori <nama>` | `tidak`; pilihan lain `topi`, `pita`, `mahkota`, `bunga` |
| `--intip <detik>` | 180; `0` untuk mati |
| `--main <detik>` | 300; `0` untuk mati |
| `--ganggu <detik>` | 600; `0` untuk mati |
| `--tanpa <daftar>` | Tidak ada; pilihannya `pc`, `musik`, `kerja`, `waktu` |
| `--kirim <perintah>` | `sembunyi`, `tampil`, `ganti`, `sukses`, `gagal`, `"warna <nama>"`, `"aksesori <nama>"`, `"ingatkan <menit>"`, `info`, atau `"coba <reaksi>"` |
| `--tidur <detik>` | 180; `0` untuk mati |

Opsi yang sama bisa ditulis di `~/.config/robomeng/robomeng.conf`.

## Status

Prototipe.

Baca [panduan lengkap](docs/panduan.md).

## Lisensi

[MIT](LICENSE)
