# robomeng

Desktop pet pixel art untuk Hyprland, ditulis dengan Rust. Konsep dan keputusan ada di `docs/`.

## Aturan animasi: tiap interaksi punya banyak animasi

Berlaku untuk setiap interaksi atau reaksi baru, baik dari pengguna (klik, usap, seret, seret file) maupun dari keadaan (idle, CPU, baterai, workspace).

- Paling sedikit **3 animasi berbeda** per interaksi. Bedanya harus terasa di pose atau gerakan badan, bukan hanya muka.
- Interaksi yang berlangsung lama dibagi menjadi tahap: mulai, selama, selesai. Tiap tahap punya variasinya sendiri. Contoh: diseret, jatuh, mendarat.
- Bila gerakan pengguna memberi informasi, pakai itu: arah, kecepatan, tinggi, atau seberapa sering.
- Pilih variasinya lewat `Pet::pilih`, yang mengacak dan tidak mengulang animasi terakhir.
- Animasi yang diputar sekali harus selesai utuh; pakai `lama_utuh`.
- Daftarkan sebagai konstanta `SAAT_...` di `src/pet.rs`, lalu tambahkan ke tes `tiap_interaksi_punya_banyak_animasi`.
- Interaksi baru belum selesai bila animasinya kurang dari 3.

## Dilarang memakai skew

Jangan pernah memakai skew atau shear, yaitu menggeser tiap baris gambar ke samping dengan jarak berbeda, untuk ayunan, condong, atau efek apa pun. Itu merusak bentuk badan dan animasinya. Ini juga berlaku untuk versi melengkungnya.

- Ayunan dan kemiringan: putaran kaku mengelilingi tumpuan (`Bentuk::sudut`), misalnya tangan, tengkuk, atau gagang payung.
- Bagian yang tertinggal, seperti kaki atau ujung syal: gambar di frame sprite.
- Meregang dan gepeng boleh, karena seluruh badan berubah merata.

## Gerakan harus halus

- Napas, pantulan, gepeng, ayunan, dan perpindahan dihitung terus-menerus di `Pet::bentuk` dan `Pet::bergeser`, per piksel layar. Jangan menggambarnya sebagai frame sprite: satu piksel sprite melompat 4 piksel di layar.
- Frame sprite hanya untuk yang tidak bisa dihitung: muka, langkah kaki, dan pose tangan.
- Pergantian pose diberi kejutan pegas (`kenyal.laju`) supaya tidak patah.
- Jangan membebani animasi desktop. Hyprland menggambar ulang satu layar dan menghitung ulang blur tiap kali permukaan utama di-commit, jadi commit itu hanya untuk pindah letak, lapisan, atau area klik. Selebihnya cukup subsurface pet.
- Pet tidak boleh berhenti bergerak saat workspace berganti. Selama animasinya (`workspace`, `activespecial`), cukup tunda commit permukaan utama yang bisa menunggu.
- Gambar mengikuti refresh layar (frame callback) dan hanya saat ada yang berubah.

## Suasana dan kabar

- Keadaan yang berlangsung lama (CPU, musik, aplikasi, waktu) adalah `Suasana` di `src/pet/suasana.rs`, dengan animasi `mulai`, `selama`, dan `selesai`. Yang membaca keadaannya ada di modul sendiri (`src/pc.rs`, `src/musik.rs`, `src/aplikasi.rs`, `src/waktu.rs`) dan tidak tahu apa pun soal pet.
- Yang perlu diketahui pengguna adalah `Laporan` di `src/pet/lapor.rs`. Pet menyampaikannya di depan jendela, dan klik tetap tembus.
- Jangan menahan event loop. Yang bisa lambat dijawab (D-Bus) dijalankan di utas sendiri; soket dibaca tanpa menunggu.
- Kejadian baru wajib ditambahkan ke `src/pet/uji_acak.rs`.

## Gambar

- Sumber gambar: `assets/karakter/robot-kucing/sumber.aseprite` (32x32, layer `kaki`, `badan`, `tangan`, `kepala`, `wajah`). Pakai palet yang sudah ada.
- Nama tag Aseprite sama dengan nama animasi di kode: `<interaksi>-<variasi>`, misalnya `jatuh-panik`.
- Setelah menambah frame, periksa rentang semua tag; Aseprite bisa melebarkan tag sebelumnya.
- `alat/gambar.sh skrip.lua` menambah animasi dari skrip Lua (contoh: `alat/contoh.lua`), memeriksa rentang tag, mengekspor, dan membuat pratinjau. Tambahkan `--simpan` bila hasilnya sudah benar.
- Ekspor spritesheet ke `sprite.png` dan `sprite.json`, lalu lihat hasilnya sebelum menyebutnya selesai.

## Bermain di desktop

- Kode ada di `src/pet/bermain.rs`; yang ada di sekitar pet ada di `src/dunia.rs`. Letak dalam `Dunia` memakai piksel sprite dari kiri permukaan dan dari lantai.
- Permukaan pet tidak selalu mulai dari sudut monitor, karena bar bisa memakai tepinya. Pakai `Layar::asal`, jangan menganggapnya nol.
- Jangan membaca judul jendela, isi notifikasi, atau ketikan. Cukup letak, dan nama aplikasi bila perlu.
- Gambar `bar-*` menghadap dinding di kiri dan menempel di kolom 0; untuk bar kanan dicerminkan.
- Lengan pet pendek. Bila harus menjangkau jauh, telapaknya tetap seukuran biasa dan lengannya memanjang teleskopik (abu-abu, beruas), bukan lengan biasa yang diperpanjang. Telapak juga harus bergerak: menggenggam, merapat, atau terlepas. Badan tertinggal dari kepala dan kaki tertinggal dari badan.
- Saat bergantung, telapak terkunci di tepi dan lengannya yang menyesuaikan (`Bentuk::kunci_telapak`), jadi di gambar lengannya harus di luar kepala.
- `gantung-*` memegang tepi di baris 2, `duduk-*` duduk di baris 27.

## Perilaku

- Jangan pernah mengambil fokus keyboard. Selama pet muncul sendiri di depan, klik harus tembus ke jendela.
- Saat diseret, pet selalu tergantung di kepalanya (`TENGKUK`). Pegangan di bagian tubuh lain berayun halus ke sana, tidak melompat. Gambar `angkat-*` dan `seret-*` harus punya puncak kepala yang terjepit, dan kepalanya tidak bergeser di dalam gambar.
- Pindah lapisan (depan atau belakang jendela) hanya saat pet tidak terlihat, dan selalu dengan animasi yang punya cerita: `KE_DEPAN` dan `KE_BELAKANG`. Jangan sekadar menurunkan pet ke bawah layar. Pengecualian: tempatnya tidak tertutup jendela, atau pet dipegang dari belakang jendela. Yang terakhir memakai efek menembus (`Tembus`), dan bagian yang sudah terlihat tidak boleh berkedip atau hilang. Periksa itu tepat saat akan pindah, karena pengguna bisa berganti workspace kapan saja.
- Cara pindah baru wajib ditambahkan ke tes `semua_cara_pindah_lapisan_mulus`.
- Uji tampilan di compositor headless, bukan di layar pengguna.
- Sebelum selesai: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
