# Brainstorming robomeng

Tanggal: 2026-12-31. Oleh: SukunDev.

## Ide

Karakter kecil bergaya pixel art yang hidup di layar dan bereaksi ke kondisi PC serta kebiasaan pemakainya.

## Sudah diputuskan

- Pet desktop, ditulis dengan Rust.
- Gaya visual: pixel art, dibuat di Aseprite.
- Pet tidak boleh mengambil fokus atau mengganggu workspace.
- Pet berada di belakang jendela, menempel di wallpaper. Ukuran tampil 128 piksel.
- Sesekali pet mengintip sebentar ke depan jendela, lalu kembali ke belakang.
- Karakter pertama: robot kecil, dibuat sederhana.
- Desain robot: varian C, robot kucing (`assets/konsep/robot-c-kucing.aseprite`). Varian A dan B disimpan sebagai calon karakter lain.
- Ke depan karakternya bisa dipilih supaya tidak bosan. Gaya yang diincar: chibi, imut, anime.
- Ukuran kanvas karakter: 32x32, 64x64, dan 128x128 piksel. Sekarang pakai 32x32 dulu.

- Pet bermain dengan bar dan tepi jendela, jarang (rata-rata tiap 5 menit). Sudah dibuat 2026-12-31 di cabang `rnd/reaksi-pc`: meniru aplikasi yang dipakai, joget musik, baterai, CPU, RAM, waktu, pengingat, kabar build, warna bulu, dan berjalan di tepi jendela.
- Notifikasi tidak dibuat: menyadapnya lewat D-Bus berarti menerima isinya juga, dan pet tidak boleh membaca isi notifikasi.
- Tiap interaksi punya paling sedikit 3 animasi. Aturan lengkapnya di `CLAUDE.md`.

## Usulan, belum diputuskan

### Arah

| Arah | Rasanya | Risikonya |
|---|---|---|
| A. Teman pasif | lucu, hidup sendiri, tidak menuntut | bisa membosankan setelah seminggu |
| B. Tamagotchi | diberi makan, naik level, berevolusi | bisa terasa seperti kewajiban |
| C. Cermin aktivitas | tumbuh dari aktivitas nyata, misalnya commit jadi makanan | perlu adil dan tidak menghakimi |

Rekomendasi: A sebagai dasar, lalu ditambah C. Pet tidak pernah mati atau menuntut, tetapi berkembang mengikuti cara pemakainya bekerja.

### Reaksi

| Pemicu | Reaksi |
|---|---|
| CPU tinggi | berkeringat, kepanasan |
| RAM penuh | kekenyangan |
| Baterai lemah | lemas |
| Idle | tidur |
| Coding lewat tengah malam | menguap, menyuruh istirahat |
| Build sukses / gagal | senang / panik |
| Ganti workspace | ikut pindah |
| Ada jendela | berjalan di tepi atasnya |

### Robot kecil

- Proporsi chibi: kepala besar, badan dan kaki kecil.
- Wajahnya layar gelap dengan mata menyala. Ekspresi cukup dari bentuk mata.
- Telinga sebagai penanda kondisi: tegak saat aktif, turun saat mengantuk. Bagian cyan di telinga berkedip saat CPU tinggi.
- Tidur: mata jadi garis. Kepanasan: mata menyipit, badan memerah, keluar asap.

### Paket karakter

- Satu karakter = satu folder berisi spritesheet PNG dan data JSON. Menambah karakter tidak perlu mengubah kode.
- Semua karakter memakai nama animasi yang sama: `idle`, `walk`, `sleep`, `hot`. Bila sebuah animasi tidak ada, pakai `idle`.
- Tiap paket mencantumkan ukuran kanvasnya: 32, 64, atau 128.
- Ukuran tampil di layar disamakan lewat skala bulat, misalnya 128 piksel: kanvas 32 diperbesar 4x, 64 diperbesar 2x, 128 tampil 1x. Kanvas lebih besar berarti lebih detail, bukan pet yang lebih besar.
- Versi pertama sudah membaca format ini, tetapi menu pilih karakter dibuat belakangan.

### Versi pertama

- Satu karakter (robot kecil), 4 animasi: diam, jalan, tidur, kepanasan.
- Berjalan di tepi bawah layar.
- Bereaksi ke CPU dan idle saja.

Lanjut ke fitur lain hanya bila versi ini sudah terasa hidup.

### Teknis

- Digambar lewat layer-shell Wayland, bukan jendela biasa: tidak ikut tiling, tanpa fokus keyboard, dan klik tembus ke aplikasi di bawahnya.
- Posisi jendela dan perpindahan workspace dibaca dari IPC Hyprland.
- Sprite diekspor dari Aseprite sebagai spritesheet PNG dan data JSON, lalu diperbesar dengan kelipatan bulat supaya piksel tetap tajam.
- Pet harus ringan. Target angka CPU dan RAM ditentukan setelah prototipe pertama.

Prototipe 2026-12-31 memakai `smithay-client-toolkit`. Animasi `idle`, `walk`, `intip`, ekspresi, seret, jatuh, dan mendarat sudah jadi (41 animasi saat itu). Pet bereaksi terhadap klik, usapan, seretan, kursor, dan idle. Riset interaksi ada di [interaksi.md](interaksi.md). Hasil uji di sway headless 1280x720: memori sekitar 5 MB dan CPU rata-rata di bawah 1%. Gerakan dihitung per piksel layar dan mengikuti refresh monitor.

## Pertanyaan terbuka

1. Untuk dipakai sendiri di Hyprland, atau dirilis untuk orang lain? Dukungan Windows perlu rancangan jendela yang berbeda sejak awal.
2. Arah mana yang dipilih: A, B, C, atau A + C?
3. Nama akhir project: sudah diputuskan, `robomeng` (robot + meng).
