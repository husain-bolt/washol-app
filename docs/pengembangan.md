# Washol

Aplikasi menu bar untuk Mac Apple Silicon dengan macOS 14 atau lebih baru. Aplikasi memakai identitas `id.imangainer.washol.tauri` agar pengaturan dan antrean notifikasinya terpisah dari versi Swift.

## Mencoba di Mac

1. Buka **Washol**. Jadwal awal menggunakan pilihan manual **Kota Administrasi Jakarta Pusat**. Pilihan lama “Jakarta” dengan koordinat dan zona bawaan mengikuti wilayah ini.
2. Klik nama kota di kiri bawah. Pilih salah satu dari 25 kota atau pilih **Gunakan lokasi Mac**. Pilihan manual memakai wilayah kota dan titik acuannya. Dalam mode otomatis, lokasi diperbarui saat aplikasi dibuka, setiap 30 menit, saat Mac bangun dan saat zona waktu sistem berubah. Layanan Apple mencari kota dan zona waktu. Jika layanan sementara gagal, Washol memakai lokasi terakhir dan mencoba lagi setelah dua menit. Memilih kota manual menghentikan pembaruan otomatis.
3. Klik lonceng untuk mengaktifkan atau mematikan notifikasi. Pengingat awalnya nonaktif. Aktifkan hanya pada satu versi Washol agar tidak menerima dua pemberitahuan.
4. Tekan Esc, ⌘M, tombol minus, atau klik di luar panel untuk menyembunyikannya. Klik hitung mundur hijau di menu bar untuk membuka kembali. Saat pemilih kota terbuka, Esc menutup pemilih terlebih dahulu.
5. **Keluar** menghentikan aplikasi. Jika ingin membatalkan pengingat yang sudah dijadwalkan, matikan lewat lonceng sebelum keluar.
6. Buka ikon roda gigi → **Buka saat masuk ke Mac**. Jika diperlukan, izinkan Washol di Pengaturan Sistem → Umum → Item Masuk & Ekstensi. Washol membaca status dari macOS dan menghormati perubahan di sana.

Panel mengikuti tema Mac. Gunakan ⌘+ dan ⌘− untuk mengatur ukuran teks antara 100% dan 200%. Tekan ⌘0 untuk kembali ke ukuran awal. Gulir untuk melihat kontrol yang berada di bawah layar.

Washol [menghitung jadwal di perangkat](../src-tauri/src/schedule.rs). Waktu bisa berbeda dari masjid setempat. Pengingat memakai antrean macOS hingga 12 hari termasuk hari ini. Mode Fokus dan tidur perangkat dapat memengaruhi pengiriman. Bila dialog izin menutup panel, buka kembali dari menu bar.

Pilihan terakhir, termasuk koordinat dan zona waktu, disimpan di `~/Library/Application Support/id.imangainer.washol.tauri/settings.json`. Memilih kota manual mengganti lokasi terakhir di berkas ini.

## Touch Bar

Saat panel aktif, App Controls menampilkan nama salat berikutnya, hitung mundur, dan jam adzan. Ketuk untuk menyembunyikan panel. Pada Mac dengan Touch Bar, pilih **App Controls** dan aktifkan **Show Control Strip** di Pengaturan Sistem → Papan Ketik → Pengaturan Touch Bar.

Build lokal `npm run mac:local` juga mencoba menampilkan nama salat dan jam adzan pada dua baris di Control Strip saat menggunakan aplikasi lain. Ketuk indikator hijau untuk membuka panel. Integrasi ini memakai API privat, bergantung pada dukungan macOS dan mode Touch Bar, dan dikecualikan dari build standar `npm run mac`. Gunakan build standar untuk persiapan distribusi.

Pada uji fisik MacBook Pro dengan macOS 15.3.1, nama salat dan jam adzan terlihat saat panel aktif dan saat memakai aplikasi lain. Log uji melaporkan `presence=0` meski indikator terlihat. Periksa langsung kedua tampilan sebelum menyimpulkan bahwa indikator gagal muncul.

## Pengembangan

Gunakan Node.js, Python 3.9 atau lebih baru, Rust stable dan Command Line Tools. Perintah berikut dijalankan dari direktori utama proyek di Mac.

```sh
export DEVELOPER_DIR=/Library/Developer/CommandLineTools
npm ci
python3 design-system/washol/test_design.py
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --release
npm run mac
python3 -B scripts/test_install_mac.py
```

Gunakan `npm run tauri -- dev` untuk mengembangkan panel. Uji izin lewat paket aplikasi. Kedua varian Mac menyertakan [hak akses lokasi](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.personal-information.location) dari `src-tauri/Entitlements.plist` serta penjelasan izin dari `Info.plist`. Tanda tangan ad hoc hanya untuk uji lokal.

### Instalasi dan pembaruan macOS

Pasang satu varian Washol di `/Applications/Washol.app`. Pilih **Keluar** di panel, lalu jalankan salah satu perintah berikut dari direktori utama proyek dengan akun yang bisa menulis ke `/Applications`.

- `npm run mac:install` membuat dan memasang paket standar.
- `npm run mac:install:local` membuat dan memasang paket lokal dengan Control Strip.

Kedua perintah memeriksa paket, memasangnya di lokasi yang sama, lalu membuka Washol. Jika ada satu instalasi Tauri di `~/Applications/Washol.app`, pemasang memindahkannya sebelum menukar paket. Jika ada dua instalasi atau prototipe lama, periksa dan pindahkan salinan yang tidak dipakai ke luar kedua folder Applications terlebih dahulu. Pengaturan tetap di direktori Application Support pengguna.

Untuk membuat paket saja, jalankan `npm run mac` atau `npm run mac:local`. Uji instalasi dengan `python3 -B scripts/test_install_mac.py` setelah build. Pengujian menggunakan folder sementara.

| Given | When | Then |
| --- | --- | --- |
| Washol hanya ada di folder Applications pengguna | Pemasangan berhasil | Satu paket tersisa di `/Applications/Washol.app`. |
| Washol sudah terpasang di /Applications | Varian dipasang ulang atau diganti | Paket diganti di lokasi yang sama. |
| Washol masih aktif, identitas paket berbeda, atau ada dua instalasi | Pembaruan dimulai | Pemasang berhenti sebelum mengganti paket. |

### Perhitungan jadwal

Semua jadwal dihitung di [schedule.rs](../src-tauri/src/schedule.rs). Aplikasi tidak memuat data SIHAT, sesuai [keputusan jadwal](adr/0001-jadwal-kemenag.md). Sebelum rilis, bandingkan beberapa kota dengan [halaman SIHAT](https://sihat.kemenag.go.id/jadwal-salat). Tambahkan sampel ke [CSV pengujian](../src-tauri/tests/jadwal.csv) bila ada selisih, lalu tambahkan wilayah dataran tinggi yang terbukti ke `HIGHLANDS`.

### Migrasi Mac dari versi Swift

Cadangkan kedua aplikasi dan pengaturan sebelum mengganti paket. Tutup aplikasi lama, jalankan [versi pemeliharaan Swift](https://github.com/husain-bolt/washol-app/tree/legacy/swift) dengan `--retire`, lalu periksa `--migration-status` untuk memastikan startup mati dan antrean kosong. Pasang paket Tauri di `/Applications/Washol.app` dengan identitas tetap `id.imangainer.washol.tauri`. Pindahkan paket prototipe dari folder Applications. Pertahankan pilihan pengguna untuk startup dan pengingat. macOS mungkin meminta izin lokasi kembali setelah pembaruan bertanda tangan lokal.

Gunakan `"/Applications/Washol.app/Contents/MacOS/Washol" --login-status` untuk membaca status. Opsi `--enable-login` dan `--disable-login` mengubah pendaftaran. Opsi `--notification-status` memeriksa izin, jumlah permintaan, dan jumlah waktu unik. Untuk mengaktifkan pengingat saat memulai aplikasi yang sudah ditutup, gunakan `open "/Applications/Washol.app" --args --enable-alerts` secara terpisah dari mode uji.

### Pemeriksaan di Mac

Setelah membuat build lokal, keluar dari Washol terlebih dahulu. Untuk menguji paket terpasang di Mac, jalankan perintah berikut. Gunakan hanya argumen pengujian yang diperlukan.

```sh
log=$(mktemp)
open --stderr "$log" "/Applications/Washol.app" --args --test-touchbar --test-location --test-notification
tail -f "$log"
```

Tekan Ctrl+C setelah `checks=done` untuk berhenti membaca log.

- **Given** perangkat mendukung Touch Bar dan Show Control Strip aktif, **When** panel Washol disembunyikan dan fokus pindah ke YouTube Music, **Then** Control Strip build lokal tetap menampilkan nama salat dan jam adzan berikutnya. Ketuk indikator untuk membuka kembali panel, lalu periksa jam yang sama di App Controls.
- **Given** akses lokasi diizinkan, **When** pemeriksaan satu kali selesai, **Then** penanda kota dan zona bernilai benar dan terdapat lima jadwal hari ini serta besok. Pemeriksaan tidak menyimpan hasil lokasi. Untuk memakai lokasi tersebut pada jadwal, pilih **Gunakan lokasi Mac** di panel.
- **Given** izin notifikasi tersedia, **When** macOS menerima satu permintaan uji, **Then** periksa hasil pengiriman sekitar 11 detik kemudian. `accepted` menandai penerimaan antrean. `foreground=1` menandai panggilan sistem saat aplikasi aktif dan `in-center=yes` menandai notifikasi ada di Pusat Pemberitahuan. Periksa banner dan suara secara terpisah.
- **Given** izin ditolak atau layanan tidak menjawab, **When** uji berakhir, **Then** pilihan jadwal dan sakelar pengingat tetap sama. Periksa izin Washol di Pengaturan Sistem sebelum mengulang.

## Build uji Windows

Target build uji adalah Windows 11 x64.

### GitHub Actions

Push yang mengubah file workflow di `main` memulai build otomatis. Untuk memulai build manual, buka **Actions → Build Windows x64 → Run workflow** dan pilih branch yang akan dibangun. Saat job sukses, unduh **Washol-Windows-x64** dari bagian **Artifacts** dan ekstrak `*-setup.exe` untuk diuji di Windows 11 x64.

- **Given** workflow tersedia di GitHub, **When** dijalankan manual dan build serta tes lulus, **Then** artefak `Washol-Windows-x64` berisi installer NSIS `*-setup.exe`.
- **Given** build gagal atau installer tidak ditemukan, **When** job selesai, **Then** GitHub Actions menandai job gagal.

### Build lokal

Untuk membangun di Windows, siapkan Git, Node.js 24 LTS, Python 3.9 atau lebih baru yang dapat dijalankan lewat `py -3`, dan Rust stable MSVC melalui Rustup. Pasang Microsoft C++ Build Tools dengan workload **Desktop development with C++** dan pastikan WebView2 Runtime tersedia. [Prasyarat Windows untuk Tauri](https://v2.tauri.app/start/prerequisites/#windows).

Jalankan dari direktori utama proyek di PowerShell.

```powershell
npm ci
py -3 design-system/washol/test_design.py
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run win
```

Dengan toolchain Windows x64 dan konfigurasi Cargo standar, installer `*-setup.exe` dibuat di `src-tauri/target/release/bundle/nsis/`. Jalankan `npm run tauri -- dev` untuk menguji perubahan tanpa membuat installer. [Panduan installer Windows Tauri](https://v2.tauri.app/distribute/windows-installer/).

- **Given** Washol baru dipasang, **When** aplikasi dibuka, **Then** panel menampilkan lima jadwal Kota Administrasi Jakarta Pusat dan hitung mundur.
- **Given** panel disembunyikan, **When** ikon Washol di system tray diklik, **Then** panel terbuka kembali dan tooltip ikon menunjukkan hitung mundur terkini.
- **Given** pengguna memilih Jayapura dan menjalankan ulang Washol, **When** jadwal dimuat, **Then** pilihan Jayapura tersimpan dan jadwal mengikuti zona waktunya.

### Lokasi dan hitung mundur di Windows 11

Klik nama kota dan pilih **Gunakan lokasi laptop**. Mode otomatis Windows menghitung dari koordinat dan zona waktu laptop karena nama kabupaten/kota belum teridentifikasi. Koreksi Magrib dataran tinggi juga belum berlaku di mode ini, jadi pilih kota secara manual bila tersedia. Periksa zona waktu di **Pengaturan → Waktu & bahasa → Tanggal & waktu** saat bepergian. Pilihan kota manual memakai zona kota dan menghentikan pembaruan lokasi.

- **Given** izin lokasi tersedia, **When** pengguna memilih lokasi laptop, **Then** panel menampilkan mode otomatis, zona waktu Windows, dan jadwal untuk koordinat laptop. Buka ulang Washol untuk memeriksa pilihan tersimpan.
- **Given** akses lokasi ditolak, **When** pengguna meminta lokasi, **Then** jadwal sebelumnya tetap tersedia, pengguna bisa membuka pengaturan lokasi Windows atau memilih kota manual.
- **Given** posisi belum diatur, **When** panel disembunyikan, **Then** indikator hijau menampilkan nama salat dan hitung mundur di kanan bawah layar utama.
- **Given** indikator terlihat, **When** pengguna menahan tombol kiri pada indikator, menyeretnya, lalu melepasnya, **Then** indikator menetap di posisi pilihan selama hitung mundur berjalan dan setelah Washol dibuka ulang. Area hijau menerima klik untuk menyeret indikator.
- **Given** indikator dilepas di tepi layar atau monitor dilepas, **When** posisi diperbarui, **Then** seluruh indikator terlihat di area kerja monitor yang tersedia.
- **Given** pengguna memilih kota lain, **When** hitung mundur diperbarui, **Then** indikator dan panel mengikuti jadwal baru yang sama, termasuk Subuh besok setelah Isya.

Pengingat salat dan buka saat masuk masih memakai integrasi macOS.

## Standar lintas agen

Tujuannya agar setiap perubahan yang terlihat pengguna mengikuti [Design System](../design-system/washol/MASTER.md), [Identitas Visual dan GSM](../design-system/washol/identitas.html) serta [strategi merek](strategi-merek.md), siapa pun yang mengerjakannya.

Kelola aturan di [AGENTS.md](../AGENTS.md#standar-wajib-untuk-semua-agen) di akar repositori. Codex dan OpenCode memakai berkas ini. [Claude Code](../CLAUDE.md) dan [Gemini CLI](../GEMINI.md) mengimpornya. [GitHub Copilot](../.github/copilot-instructions.md) diarahkan ke aturan yang sama. Untuk alat lain, pilih `AGENTS.md` sebagai instruksi proyek atau lampirkan di awal sesi. Sertakan pedoman terkait saat menyerahkan pekerjaan kepada agen yang tidak mewarisi konteks.

| Given | When | Then |
| --- | --- | --- |
| Agen menerima tugas yang memengaruhi pengguna. | Agen merancang atau meninjau perubahan. | Terapkan acuan sesuai bidangnya dan periksa hasil di permukaan yang terdampak. |
| Logo diketik ulang di panel, varian web keliru, atau warna utama berbeda dari token. | Pengembang menjalankan `npm run design:check`, `npm run dev` atau `npm run build`. | Pemeriksaan gagal dan menyebut bagian yang perlu diperbaiki. |
| Perubahan diajukan lewat pull request. | [Workflow desain](../.github/workflows/design.yml) berjalan. | Pemeriksaan desain dan tes regresi harus lulus. [Templat tinjauan](../.github/pull_request_template.md) meminta bukti visual atau alasan mengapa tampilan tidak terdampak. |

Pemeriksaan membaca sumber statis panel dan halaman pengenalan, termasuk varian SVG, ukuran deklaratif, teks alternatif dan warna dasar. Bila struktur komponen berpindah, sesuaikan pemeriksa dan tes regresinya dalam perubahan yang sama. Verifikasi hasil render untuk ukuran akhir setelah CSS diterapkan, ruang bebas, tipografi, fokus, dan nada bahasa. Cantumkan apa yang belum dapat diuji.

Workflow juga berjalan saat push ke `main`. Untuk memblokir penggabungan ketika pemeriksaan gagal, pengelola repositori perlu menetapkan **Periksa desain dan identitas Washol** sebagai pemeriksaan wajib di aturan cabang GitHub setelah workflow tersedia.

## Memperbarui desain

Ubah tabel token di [MASTER.md](../design-system/washol/MASTER.md). Dari direktori utama proyek, jalankan `npm run design` untuk memperbarui [pratinjau](../design-system/washol/preview.html), `src/tokens.css`, dan `src-tauri/src/tokens.h` bersama-sama. Perintah tersebut juga menyusun logo horizontal di `public/` dan `landing/` dari [sumber vektor](../assets/README.md). Gunakan `npm run design:check` untuk memeriksa sinkronisasi logo, referensi CSS dan kontras kedua tema. Pemeriksaan ini otomatis berjalan sebelum `dev` dan `build`.

Halaman pengenalan di [landing](../landing/index.html) memakai prinsip dan token visual yang sama dengan MASTER.md. Saat mengubah kontrol simulasi, perbarui panduan komponen di MASTER.md, halaman pengenalan, dan catatan verifikasi di [fase 1](fase-1.md), lalu periksa lebar 320–1440 CSS px serta fokus keyboard.

## Landing page

Buka [landing/jeda.html](../landing/jeda.html) langsung di browser untuk meninjau versi publik. Gambar dan GSAP dimuat dari folder landing. Adegan pembuka GSAP dipisahkan dari simulasi jadwal, yang memakai data contoh dan dapat berjalan saat GSAP tidak termuat.

### Hosting beta di Cloudflare Workers

Worker `washol` menyajikan folder `landing/` sebagai aset statis pada paket Free. [Buka situs beta](https://washol.syarifhusaina.workers.dev/). Aturan [`_redirects`](../landing/_redirects) menyajikan Jeda langsung di `/`. [`.assetsignore`](../landing/.assetsignore) mengecualikan variasi desain untuk peninjauan lokal dan installer lama. Setiap berkas yang diterbitkan harus memenuhi [batas 25 MiB](https://developers.cloudflare.com/workers/platform/limits/#static-assets).

Pratinjau dari direktori utama proyek dengan `npx wrangler dev`. Jika sumber halaman berubah, jalankan `npm run design` dan sertakan hasil turunannya dalam commit. Periksa dengan `npm run design:check` sebelum push.

Untuk rilis, push atau gabungkan perubahan ke `main` di [husain-bolt/washol-app](https://github.com/husain-bolt/washol-app). Worker `washol` terhubung ke [Cloudflare Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/). Di **Settings → Builds**, direktori kerja adalah `/` dan **Build watch paths** mencakup `landing/*` serta `wrangler.jsonc`. Build pratinjau untuk branch lain dinonaktifkan. Cloudflare menjalankan `npm run design:check` lalu `npx wrangler deploy` dari checkout GitHub. Periksa commit dan status di **Deployments**, lalu buka situs beta. Deploy Wrangler dari laptop melewati alur ini.

| Given | When | Then |
| --- | --- | --- |
| Worker sudah diterbitkan | Pengunjung membuka `/` | Jeda, logo, gambar, dan simulasi termuat melalui HTTPS di URL utama. |
| Pengunjung memakai tautan `/index.html`, `/jeda.html` atau `/jeda` | Worker menerima permintaan | Browser membuka Jeda di `/`. |
| Pengunjung membuka bagian unduhan | Memilih macOS atau Windows | Tautan mengunduh installer yang tercantum untuk platform tersebut. |
| Pengunjung membuka URL prototipe atau berkas yang hilang | Worker menerima permintaan | Worker mengembalikan 404. |

### Sumber konten bersama dan versi alam

Untuk menampilkan fitur baru, tambahkan bagian di dalam `.features` menggunakan `.section-wrap.feature`. Beri setiap bagian ID, judul yang terhubung lewat `aria-labelledby`, `.feature-copy` untuk penjelasan, dan `.feature-visual` bila ada visual atau demo. Pakai `data-reveal` untuk animasi masuk bila sesuai. Tautan yang sudah dipakai pengunjung, seperti `#demo`, tetap menunjuk ke bagian asalnya.

| Given | When | Then |
| --- | --- | --- |
| Pengunjung membuka halaman | Melihat layar pertama | Judul, penjelasan, dan tombol muncul bertahap di tengah layar tanpa guliran. Ilustrasi dimulai di adegan berikutnya. |
| Layar desktop cukup lebar dan tinggi | Pengunjung menggulir maju atau mundur | Warna latar beralih dari fajar ke senja. Laptop muncul setelah digulir dan panel Asar terangkat dari layar. Gradien meneruskan panorama ke latar krem saat simulasi masuk. Tautan ke demo dan unduhan langsung menuju bagiannya. |
| Layar lebih kecil atau preferensi kurangi gerakan | Pengunjung menelusuri halaman | Teks dan ilustrasi berada pada adegan terpisah dalam alur gulir biasa. Pada preferensi kurangi gerakan, semua isi tampil statis. |
| Pengunjung mengikuti tautan `#demo` atau menavigasi dengan keyboard | Mencapai simulasi | Judul dan kontrol bisa langsung dilihat dan digunakan. |
| Halaman dibuka langsung dari berkas | GSAP gagal dimuat | Isi dan tautan tetap terlihat, dan demo tetap berjalan selama skrip demo termuat. |
| Fitur baru siap ditampilkan | Pengembang menambahkannya di `.features` | Fitur mendapat judul dan tautannya sendiri tanpa mengedit timeline pembuka. |

### Versi urban

Pada 26 Desember 2026 pemilik memilih adegan kerja dari sudut pandang karyawan kota. Tujuannya agar orang yang sedang fokus bekerja mengenali kesempatan bersiap salat saat melihat sisa waktu di layar. Nama internal konsep ini adalah *A Moment in the City*.

Pertahankan [halaman alam](../landing/index.html) sebagai pembanding. Jalankan `npm run design` setelah mengubah konten, tautan unduhan atau versi beta di `landing/index.html`. Generator membuat [halaman urban](../landing/urban.html) dengan isi yang sama dan mengganti pemuatan adegan pembuka. `npm run design:check` mendeteksi hasil yang tertinggal. Cara ini menjaga kedua halaman bisa dibuka langsung tanpa server, dengan konsekuensi satu salinan HTML tambahan di repositori.

Atur komposisi di `landing/urban.css` dan perilaku GSAP di `landing/urban.js`. Foto ilustratif Jakarta dibuat dengan alat imagegen bawaan dan disimpan sebagai WebP. Gunakan `kota.webp` atau `potret.webp` sebagai latar, `meja.webp` sebagai lapisan depan transparan, dan `senja.webp` untuk wallpaper serta cerita. Cahaya emas dan abu-abu gedung hanya berlaku di foto. Logo dan warna antarmuka mengikuti GSM.

| Given | When | Then |
| --- | --- | --- |
| Pengunjung baru | Melihat layar pertama selama lima detik | Dapat menyebut fungsi hitung mundur salat di laptop. Uji dengan calon pengguna. |
| Desktop | Menggulir maju dan mundur | Cahaya, posisi meja, fokus indikator Asar dan panel mengikuti guliran tanpa mengunci navigasi. Target gerak mendekati 60 fps. |
| Ponsel 320 px atau teks 200% | Membaca halaman dan membuka FAQ | Tidak ada gulir mendatar. Judul, jam, dan jawaban tetap terbaca. |
| Pengunjung menekan Tab atau memilih tautan langsung | Membuka demo atau unduhan | Fokus terlihat. Kontrol simulasi dan tautan kedua installer dapat dijangkau. |
| Reduce Motion aktif atau GSAP tidak tersedia | Memilih Jayapura lalu menggeser jam ke 23:59 | Panel ilustrasi tetap terlihat. Demo menunjukkan WIT dan Subuh besok pukul 04:05 sesuai data contoh di `landing/demo.js`. |

**Verifikasi lokal pada 26 Desember 2026.** Chrome headless di macOS membuka berkas langsung. Pada 16 ukuran dari 320 hingga 1920 px, pemeriksaan tata letak dengan Reduce Motion dan ukuran teks 100% serta 200% tidak menemukan gulir mendatar. Navigasi keyboard, simulasi Jayapura, tujuan tautan unduhan dan FAQ lolos dalam mode normal, Reduce Motion serta saat pustaka GSAP diblokir.

Pada lebar 320, 390, 768, 1024 dan 1440 px, sampel kontras paragraf pembuka mencapai sedikitnya 7,02:1 dan paragraf cerita 6,60:1. Pengukuran membandingkan warna teks dengan piksel latar pada posisi huruf setelah teks disembunyikan. Pada 1440 × 900 px, 100 interval `requestAnimationFrame` selama simulasi gulir rata-rata mendekati 60 Hz. Hasil ini belum mencakup perangkat seluler fisik, Safari, VoiceOver atau uji pemahaman lima detik.

### Versi urban 2D

[Kota yang Ingat Waktu](../landing/urban-2d.html) memperlihatkan momen ketika pekerja kota perlu berhenti sejenak. Pengunjung dapat mengikuti perjalanan dari jalan raya ke hitung mundur Asar di laptop, langsung mencoba demo, atau mengunduh beta. Versi ini memakai ilustrasi SVG dan CSS agar tiap objek dapat bergerak sendiri tanpa memuat foto. Halaman alam, versi foto, dan ilustrasi kota tersedia untuk peninjauan lokal.

Ubah konten bersama di `landing/index.html`, gambar di `landing/illustrations.html`, tata letak di `landing/urban-2d.css` dan gerak di `landing/urban-2d.js`. Jalankan `npm run design`. Generator menyisipkan fragmen gambar dan memakai kembali panel, demo, FAQ serta tautan installer. Tes desain memeriksa kesamaan konten dan mendeteksi ilustrasi yang belum dibuat ulang.

GSAP dan ScrollTrigger dimuat dari `landing/vendor/`. Guliran desktop mengubah skala, posisi dan opasitas lapisan. Pada layar sempit atau pendek, ruang kerja mengikuti kota dalam alur halaman biasa. Satu pembaruan per bingkai memakai posisi penunjuk terakhir. Pengamat visibilitas menjeda animasi berulang di luar layar. Sakelar animasi menyimpan pilihan di `washol.urban2d.motion` bila penyimpanan tersedia.

| Given | When | Then |
| --- | --- | --- |
| Desktop dengan animasi aktif | Gulir maju dan balik sambil menggerakkan kursor | Kota mendekat, panel Asar terbuka, lalu kota kembali. Target 60 fps. Tab melewati kontrol yang sudah keluar layar. |
| Ponsel dengan layar sentuh | Ketuk jendela lalu pilih “Lihat cara kerjanya” | Lampu berubah dan tautan menuju demo. Tidak ada kursor tambahan. |
| Demo tiga kota | Ubah jam dari siang ke malam | Langit kecil mengikuti jam demo. Guliran halaman tidak mengubah jadwal. |
| Pengunjung sedang membaca demo | Matikan animasi, lalu muat ulang | Demo tetap di tempat saat gerak dimatikan. Preferensi tersimpan dan panel tampil terbuka. |
| Reduce Motion atau GSAP diblokir | Buka halaman dan gunakan keyboard | Kota dan meja tersusun vertikal. Demo, kedua unduhan dan FAQ tetap tersedia. |

**Verifikasi lokal pada 26 Desember 2026.** Chrome headless memuat 10 berkas lokal dengan total sekitar 214 kB sebelum kompresi, termasuk GSAP dan ScrollTrigger. Tidak ada permintaan foto. Uji tata letak mencakup 16 ukuran dari 320 hingga 1920 px dengan teks 100% dan 200%. Pada lima lebar sampel, rasio kontras terendah untuk judul pembuka 5,34:1, paragraf pembuka 7,99:1 dan paragraf cerita 7,60:1. Navigasi keyboard, ketukan pada simulasi ponsel, penyimpanan pilihan gerak dan demo Jayapura diperiksa di Chrome.

Untuk mengukur kelancaran, buka ulang halaman pada setiap ukuran. Setelah animasi pembuka, gulir sepanjang hero dalam 240 interval `requestAnimationFrame` dan kirim satu gerakan penunjuk per bingkai. Pada pengukuran akhir, rata-rata 60 Hz di 1366 × 768 px dengan CPU normal maupun diperlambat 4×, serta 390 × 844 px dengan CPU diperlambat 4×. Persentil ke-95 interval paling tinggi 16,8 ms. Pengukuran ini mencatat jadwal panggilan browser. Jumlah bingkai yang benar-benar tampil di perangkat fisik, Safari dan VoiceOver belum diuji.

Sebanyak 35 tes otomatis lulus pada revisi ini. Rinciannya 14 dari Cargo, 8 dari `design-system/washol/test_design.py`, 7 dari `scripts/test_install_mac.py` dan 6 dari `scripts/test_sync_sihat.py`.

### Versi Jeda

Pada 27 Desember 2026 pemilik menilai adegan kota V3 terlalu ramai dan perjalanan melalui jendela terasa kaku. [Jeda](../landing/jeda.html) mempertahankan isi halaman dan interaksi kursor. Pemilik memilih ilustrasi tanpa manusia. Guliran bebas membawa pembaca dari siluet masjid ke panel Asar melalui perubahan cahaya dan kurva krem. Pilihan ini menghilangkan kebutuhan untuk menyelaraskan dua sudut pandang bangunan.

Ubah fragmen `jeda` dan `workspace` di `landing/illustrations.html`, gaya di `landing/jeda.css` dan gerak di `landing/jeda.js`. Jalankan `npm run design` setelah mengubah fragmen atau konten bersama di `landing/index.html`.

Pemilik meminta pembeda antara ilustrasi Mac dan simulasi serta gerakan yang lebih alami. Latar Mac tetap krem. Bidang sage menandai demo yang bisa dicoba. Untuk cerita, ruang kerja kosong memperlihatkan tempat seseorang mengambil jeda. Gambar `landing/ruang-kerja.webp` dibuat dengan Imagegen bawaan memakai `landing/jeda.webp` sebagai acuan. Jendela menghadap ke masjid yang sama. Gambar dimuat saat mendekati layar.

Fungsi [`swapLetters()`](../landing/jeda.js#L19) menerapkan interaksi Random Letter Swap pada navigasi. GSAP lokal menggerakkan dua lapis huruf dengan jeda 25 ms dalam urutan acak dan durasi 600 ms per huruf. Tautan tetap memakai hash dan perilaku gulir bawaan browser. Sakelar animasi mengendalikan gulir halus, efek huruf dan gerak dekoratif. Jeda gerak berulang saat pembuka tidak terlihat atau tab tersembunyi.

| Given | When | Then |
| --- | --- | --- |
| Pembaca membuka Jeda | Menggerakkan penunjuk lalu menggulir | Latar bergerak lembut tanpa menahan guliran. Judul dan tombol tetap terbaca. |
| Panel Asar mulai terbuka | Pembaca berhenti menggulir | Panel menyelesaikan animasinya dan angka tetap jelas. |
| Animasi mati atau GSAP diblokir | Pembaca memilih Jayapura dan mengatur 23:59 WIT | Panel terbuka dan demo menunjukkan Subuh besok pukul 04:05. |
| Ponsel dengan layar sentuh | Pembaca mengetuk “Lihat cara kerjanya” | Tautan langsung menuju simulasi tanpa menampilkan pengikut kursor. |
| Animasi aktif | Gunakan Tab atau arahkan kursor ke navigasi | Huruf berganti tanpa mengubah nama aksesibel. “Cara kerja” dan “Unduh beta” bergulir halus ke tujuan masing-masing. |
| Pembuka terlihat | Gerakkan kursor ke kiri selama satu siklus | Burung tetap ke kanan dan kembali dari kiri. Ranting berayun ringan dan tekstur semak berganti tanpa menggeser rumpun. |
| Layar menyempit | Baca dari ilustrasi Mac hingga unduhan | Simulasi memiliki latar berbeda. Gambar meja berada di bawah teks cerita. Kedua kartu unduhan memakai warna yang sama. |

Untuk efek dissolve, `paintShrubs()` menggambar empat tekstur sekali saat animasi diaktifkan. Posisi rumpun mengikuti koordinat ilustrasi 1536 × 1024. GSAP mengubah opasitas tiap lapisan dengan selisih seperempat siklus selama 2,7 detik. Saat gerak dimatikan, halaman melepas lapisan dan menampilkan ilustrasi asli.

**Verifikasi lokal pada 27 Desember 2026.** Pada 1440 × 900 px Chrome headless memuat 11 berkas lokal sekitar 391 kB sebelum kompresi. Ilustrasi ruang kerja menambah sekitar 114 kB saat dimuat. Pemeriksaan reflow meliputi 16 ukuran dari 320 sampai 1920 px dengan teks 100% dan 200%. Pada lima lebar sampel, rasio kontras terendah untuk judul pembuka 6,06:1, paragraf pembuka 7,38:1 dan paragraf cerita 10,33:1.

Dengan metode 240 interval yang sama seperti pengukuran V3, Chrome mencatat 59,8 Hz pada 1366 × 768 px. Saat CPU diperlambat 4×, hasilnya 60 Hz pada 1366 × 768 px dan 59,8 Hz pada 390 × 844 px. Persentil ke-95 mencapai 16,8 ms. Interval terlama mencapai 33,4 ms. Ini pengukuran panggilan browser di Mac. Kelancaran pada ponsel fisik, Safari dan VoiceOver belum diperiksa.

Sebanyak 36 tes otomatis lulus, terdiri dari 14 tes Rust, 9 tes desain, 7 tes instalasi Mac dan 6 tes sinkronisasi jadwal.

## Kriteria penerimaan

- **Given** aplikasi baru dibuka tanpa izin sistem, **When** jadwal dimuat, **Then** tampil lima salat untuk Kota Administrasi Jakarta Pusat, label pilihan manual, dan hitung mundur.
- **Given** jadwal Jakarta Pusat, **When** pengguna memilih Jayapura, **Then** jadwal dan tanggal mengikuti zona Jayapura serta pilihan tersimpan.
- **Given** waktu Isya telah lewat, **When** hitung mundur diperbarui, **Then** kartu menyebut Subuh besok dan daftar tetap untuk hari ini hingga tengah malam setempat.
- **Given** panel disembunyikan, **When** ikon menu bar diklik, **Then** panel yang sama kembali dengan waktu terkini.
- **Given** login Swift telah dinonaktifkan, **When** pengguna mengaktifkan buka saat masuk, **Then** hanya Washol baru yang terdaftar dan status tetap sesuai setelah aplikasi dibuka ulang.
- **Given** mode otomatis aktif, **When** Mac bangun saat pencarian berlangsung, **Then** hasil sebelum tidur diabaikan dan pencarian baru dijalankan.
- **Given** pengguna memilih kota manual saat lokasi diperbarui, **When** hasil lama tiba, **Then** kota manual tetap dipakai.
- **Given** pengingat diaktifkan, **When** jadwal berhasil diperbarui, **Then** hanya waktu mendatang yang masuk antrean dan setiap waktu unik.
