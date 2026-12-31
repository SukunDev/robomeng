# robomeng

Pet pixel art yang hidup di desktop Hyprland dan bereaksi ke kondisi PC. Ditulis dengan Rust.

Status: prototipe. Robot kucing berjalan-jalan di tepi bawah layar, di atas wallpaper dan di belakang semua jendela, sambil berganti ekspresi. Sesekali ia muncul sebentar di depan jendela: mengintip, memanjat, turun dengan payung, atau keluar dari pintu atau portal. Ia bereaksi ke CPU, RAM, dan baterai.

```sh
cargo run --release               # hentikan dengan Ctrl+C
cargo run --release -- --skala 3  # lebih kecil
cargo run --release -- --intip 60  # mengintip rata-rata tiap 60 detik; 0 = tidak pernah
cargo run --release -- --main 30   # bermain rata-rata tiap 30 detik
cargo test
```

## Memasang

```sh
cargo install --path .
```

Lalu jalankan `robomeng` dari autostart compositor, supaya pet muncul tiap login.

## Interaksi

| Yang Anda lakukan | Reaksi pet |
|---|---|
| Klik | senang, tertawa, atau mengedip |
| Klik beruntun (spam) | satu animasi, lalu marah terus sampai Anda berhenti; bila di-spam lagi dalam semenit, pusing terus. Tiap klik hanya membuatnya mengeper |
| Klik kanan | mukanya menampilkan jam; klik lagi untuk baterai (B), CPU (C), lalu RAM (R) |
| Usap dengan kursor | jatuh cinta |
| Seret, atau tahan sebentar | terjepit di kepalanya, di mana pun ia dipegang; lalu bergelantungan, panik, kegirangan, ngambek, atau takut ketinggian, sambil terayun mengikuti arah |
| Putar roda tetikus di atasnya | meregang atau tergencet mengikuti arahnya; bila diteruskan, kegelian |
| Seret file ke atasnya | membuka mulut, lalu pura-pura memakannya. Filenya tidak dibaca dan tidak berubah |
| Kocok ke kiri dan kanan | pusing |
| Lepas atau lempar | jatuh, memantul, lalu mendarat |
| Jatuhkan ke atas jendela | mendarat dan duduk di sana (khusus Hyprland); bisa diambil lagi |
| Gerakkan kursor | matanya mengikuti; bila bergerak di dekat lantai, kadang dikejar (khusus Hyprland) |
| Tidak menyentuh PC 3 menit (`--tidur <detik>`) | mengantuk, lalu tidur |
| Kembali | bangun; bila perginya lebih dari 20 menit, pet menyambut di depan jendela |

Tiap reaksi punya paling sedikit 3 animasi yang dipilih acak.
Pet tidak mengambil fokus keyboard. Hanya kotak pet yang menerima klik, dan hanya saat tidak tertutup jendela. Selama diseret dan jatuh, pet tampil di depan jendela. Bila dipegang selagi sebagian tertutup, ia menembus jendela mulai dari bagian yang dipegang. Setelah mendarat di atas jendela, ia pulang ke belakang dengan roket, pintu, portal, atau asap ninja. Selama muncul sendiri di depan, semua klik diteruskan ke jendela. Butuh compositor Wayland dengan layer-shell, seperti Hyprland atau Sway.

## Bermain di desktop

Khusus Hyprland. Rata-rata tiap 5 menit (`--main <detik>`, `0` = mati) pet bermain dengan yang ada di layar:

- **Bar** di kiri atau kanan: mendorong, bersandar, mengetuk, atau memanjat, lalu bergelantungan, melambai, atau mengintip ke baliknya.
- **Tepi atas jendela**: duduk bila ada ruang di atasnya, lalu kadang berdiri dan berjalan menyusuri tepinya sampai ke ujung; bergantung bila mepet ke tepi layar. Ia ikut terbawa bila jendelanya digeser, dan jatuh bila jendelanya hilang.
- **Jendela dibuka atau ditutup**: bereaksi bila pet sedang terlihat.

Yang dibaca hanya letak jendela, bar, dan workspace. Judul dan isi jendela tidak dipakai. Selama bermain, klik diteruskan ke jendela, dan pet tidak bermain saat ada aplikasi layar penuh.

## Mengganggu

Rata-rata tiap 10 menit (`--ganggu <detik>`, `0` = mati), selagi Anda aktif di workspace mana pun, pet muncul di depan jendela di dekat kursor dan mencari perhatian: mengetuk layar, menempelkan muka, melompat heboh, atau meledek.

- **Dekati dengan kursor**: ia puas, lalu pulang.
- **Biarkan saja**: ia kesal atau lesu, lalu pulang sendiri setelah beberapa detik.

Ia tidak menggerakkan kursor, tidak mengambil fokus, dan klik tetap diteruskan ke jendela. Ia tidak mengganggu saat ada aplikasi layar penuh atau saat PC ditinggal. Di luar Hyprland letak kursor tidak diketahui, jadi ia muncul di tempat acak dan selalu merasa dicuekin.

## Kondisi PC

| Kondisi | Reaksi pet |
|---|---|
| CPU di atas 85% selama 10 detik | kepanasan: berkipas, menyeka keringat, telinganya berasap; lega setelah CPU turun |
| RAM di atas 90% | kekenyangan: perutnya buncit, cegukan |
| Baterai 20% ke bawah | lemas, dan sekali muncul di depan jendela untuk memberi tahu |
| Kabel dan Wi-Fi tidak tersambung | mengangkat antena, mukanya bersemut, atau bermain lompat kaktus; senang saat tersambung lagi |
| Layar diterangkan atau diredupkan | silau, atau mencari cahaya |
| Charger dipasang atau dicabut | berenergi, atau kebingungan |

Angkanya dibaca tiap 2 detik dari `/proc` dan `/sys`, jadi ini juga jalan di luar Hyprland.

## Musik

Selama ada pemutar yang memutar musik atau video, pet memakai headphone lalu berjoget. Ia berhenti saat musiknya dijeda. Yang dibaca lewat D-Bus (MPRIS) hanya status putarnya; judul lagu tidak dibaca. Pemutar seperti Spotify, mpv dengan plugin MPRIS, dan browser biasanya mendukung ini.

## Meniru pekerjaan Anda

Khusus Hyprland. Setelah sebuah aplikasi dipakai sekitar 15 detik, pet sesekali ikut-ikutan:

| Aplikasi | Pet |
|---|---|
| Editor kode dan terminal | mengetik di laptop, minum kopi, berpikir |
| Aseprite, GIMP, Krita, Blender, dan sejenisnya | melukis di kanvas, membingkai dengan tangan, memegang palet |
| Steam dan game | bermain dengan stik, menang, kalah |
| Browser dan pembaca dokumen | membaca buku, memakai kaca pembesar, menggulir ponsel |

Yang dibaca hanya nama aplikasi yang aktif. Daftarnya ada di `src/aplikasi.rs`.

## Waktu

- **Pukul 23.00 sampai 05.00**: pet berselimut dan mengantuk. Sekali tiap jam ia muncul di depan jendela, mengingatkan Anda untuk tidur.
- **31 Desember mulai pukul 18.00, dan 1 Januari**: pet memakai topi pesta. Menjelang tengah malam ia muncul dan mukanya menghitung mundur, lalu ada kembang api.

## Pengaturan

Semua opsi bisa ditulis di `~/.config/robomeng/robomeng.conf`, satu tiap baris. Opsi di baris perintah mengalahkan isi file ini.

```
# jeda dalam detik; 0 = mati
ganggu = 900
main = 300
warna = oranye
aksesori = pita
# matikan reaksi: pc, musik, kerja, waktu
tanpa = waktu, kerja
```

## Perintah

Warna dan aksesori yang dipilih lewat perintah diingat di `~/.local/state/robomeng/dandanan`, dan mengalahkan file pengaturan.

Pet yang sedang berjalan bisa diperintah dari terminal atau tombol pintas:

```sh
robomeng --kirim ganti          # sembunyi, atau muncul lagi
robomeng --kirim "warna hitam"  # krem, hitam, oranye, abu, mint, merah-muda
robomeng --kirim "ingatkan 25"  # 25 menit lagi; 90d = detik, 2j = jam, batal = hapus semua
robomeng --kirim "aksesori topi" # tidak, topi, pita, mahkota, bunga
robomeng --kirim info           # sama dengan klik kanan
robomeng --kirim sukses         # atau gagal: pet muncul di depan dan mengabarkannya
robomeng --kirim "coba panas"   # picu reaksi: ganggu, main, kejar, panas, kenyang, lemas, musik, koding, gambar, game, baca, malam, pesta, putus
```

Selain `ganggu`, `main`, dan `kejar`, reaksi menyala sampai dikirim sekali lagi. Pasang `robomeng --kirim ganti` di tombol pintas compositor untuk menyembunyikan pet dengan cepat.

Contoh kabar build di terminal:

```sh
cargo build && robomeng --kirim sukses || robomeng --kirim gagal
```

## Karakter

Satu karakter = satu folder berisi `sprite.png` dan `sprite.json` hasil ekspor spritesheet Aseprite, dengan tag animasi. Tag `idle` wajib ada. Tag `walk` digambar menghadap kanan; tanpa itu pet hanya diam. Tag `intip` diputar sekali di depan jendela, dan harus diawali serta diakhiri gambar yang nyaris kosong. Nama ekspresi ada di `src/pet.rs`; yang tidak tersedia diganti `idle`. Bila ada `kepala.json` (letak kepala tiap frame, dibuat `alat/kepala.lua`), karakter itu bisa memakai aksesori. Jalankan karakter lain dengan `--karakter <folder>`.

Karakter bawaan ada di `assets/karakter/robot-kucing`; gambar yang bisa disunting adalah `sumber.aseprite`.
