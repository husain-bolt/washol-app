# Washol

Aplikasi menu bar untuk Mac Apple Silicon dengan macOS 14 atau lebih baru. Aplikasi memakai identitas `id.imangainer.washol.tauri` agar pengaturan dan antrean notifikasinya terpisah dari versi Swift.

## Mencoba di Mac

1. Buka **Washol**. Jadwal awal menggunakan titik acuan Jakarta secara manual.
2. Klik nama kota di kiri bawah. Pilih salah satu dari 25 kota atau pilih **Gunakan lokasi Mac**. Pilihan manual memakai koordinat perkiraan kota. Dalam mode otomatis, lokasi diperbarui saat aplikasi dibuka, setiap 30 menit, saat Mac bangun dan saat zona waktu sistem berubah. Layanan Apple mencari kota dan zona waktu. Jika layanan sementara gagal, Washol memakai lokasi terakhir dan mencoba lagi setelah dua menit. Memilih kota manual menghentikan pembaruan otomatis.
3. Klik lonceng untuk mengaktifkan atau mematikan notifikasi. Pengingat awalnya nonaktif. Aktifkan hanya pada satu versi Washol agar tidak menerima dua pemberitahuan.
4. Tekan Esc, ⌘M, tombol minus, atau klik di luar panel untuk menyembunyikannya. Klik hitung mundur hijau di menu bar untuk membuka kembali. Saat pemilih kota terbuka, Esc menutup pemilih terlebih dahulu.
5. **Keluar** menghentikan aplikasi. Jika ingin membatalkan pengingat yang sudah dijadwalkan, matikan lewat lonceng sebelum keluar.
6. Buka ikon roda gigi → **Buka saat masuk ke Mac**. Jika diperlukan, izinkan Washol di Pengaturan Sistem → Umum → Item Masuk & Ekstensi. Washol membaca status dari macOS dan menghormati perubahan di sana.

Panel mengikuti tema Mac. Gunakan ⌘+ dan ⌘− untuk mengatur ukuran teks antara 100% dan 200%. Tekan ⌘0 untuk kembali ke ukuran awal. Gulir untuk melihat kontrol yang berada di bawah layar.

Jadwal diperkirakan secara lokal dengan [perhitungan Rust](../src-tauri/src/schedule.rs). Waktu bisa berbeda dari masjid setempat. Pengingat memakai antrean macOS hingga 12 hari termasuk hari ini. Mode Fokus dan tidur perangkat dapat memengaruhi pengiriman. Bila dialog izin menutup panel, buka kembali dari menu bar.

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

- **Given** perangkat mendukung Touch Bar, **When** panel aktif, **Then** App Controls dan Control Strip lokal menampilkan salat dan jam yang sama. Periksa dua tampilan fisik dan ketuk indikator saat aplikasi lain aktif.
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

- **Given** Washol baru dipasang, **When** aplikasi dibuka, **Then** panel menampilkan lima jadwal Jakarta dan hitung mundur.
- **Given** panel disembunyikan, **When** ikon Washol di system tray diklik, **Then** panel terbuka kembali dan tooltip ikon menunjukkan hitung mundur terkini.
- **Given** pengguna memilih Jayapura dan menjalankan ulang Washol, **When** jadwal dimuat, **Then** pilihan Jayapura tersimpan dan jadwal mengikuti zona waktunya.

### Lokasi dan hitung mundur di Windows 11

Klik nama kota dan pilih **Gunakan lokasi laptop**. Washol menghitung jadwal dari koordinat layanan lokasi Windows dan zona waktu laptop. Periksa zona waktu di **Pengaturan → Waktu & bahasa → Tanggal & waktu** saat bepergian. Pilihan kota manual memakai zona kota dan menghentikan pembaruan lokasi.

- **Given** izin lokasi tersedia, **When** pengguna memilih lokasi laptop, **Then** panel menampilkan mode otomatis, zona waktu Windows, dan jadwal untuk koordinat laptop. Buka ulang Washol untuk memeriksa pilihan tersimpan.
- **Given** akses lokasi ditolak, **When** pengguna meminta lokasi, **Then** jadwal sebelumnya tetap tersedia, pengguna bisa membuka pengaturan lokasi Windows atau memilih kota manual.
- **Given** posisi belum diatur, **When** panel disembunyikan, **Then** indikator hijau menampilkan nama salat dan hitung mundur di kanan bawah layar utama.
- **Given** indikator terlihat, **When** pengguna menahan tombol kiri pada indikator, menyeretnya, lalu melepasnya, **Then** indikator menetap di posisi pilihan selama hitung mundur berjalan dan setelah Washol dibuka ulang. Area hijau menerima klik untuk menyeret indikator.
- **Given** indikator dilepas di tepi layar atau monitor dilepas, **When** posisi diperbarui, **Then** seluruh indikator terlihat di area kerja monitor yang tersedia.
- **Given** pengguna memilih kota lain, **When** hitung mundur diperbarui, **Then** indikator dan panel mengikuti jadwal baru yang sama, termasuk Subuh besok setelah Isya.

Pengingat salat dan buka saat masuk masih memakai integrasi macOS.

## Memperbarui desain

Ubah tabel token di [MASTER.md](../design-system/washol/MASTER.md). Dari direktori utama proyek, jalankan `npm run design` untuk memperbarui [pratinjau](../design-system/washol/preview.html), `src/tokens.css`, dan `src-tauri/src/tokens.h` bersama-sama. Gunakan `npm run design:check` untuk memeriksa sinkronisasi, referensi CSS dan kontras kedua tema. Pemeriksaan ini otomatis berjalan sebelum `dev` dan `build`.

## Kriteria penerimaan

- **Given** aplikasi baru dibuka tanpa izin sistem, **When** jadwal dimuat, **Then** tampil lima salat untuk Jakarta, label pilihan manual, dan hitung mundur.
- **Given** jadwal Jakarta, **When** pengguna memilih Jayapura, **Then** jadwal dan tanggal mengikuti zona Jayapura serta pilihan tersimpan.
- **Given** waktu Isya telah lewat, **When** hitung mundur diperbarui, **Then** kartu menyebut Subuh besok dan daftar tetap untuk hari ini hingga tengah malam setempat.
- **Given** panel disembunyikan, **When** ikon menu bar diklik, **Then** panel yang sama kembali dengan waktu terkini.
- **Given** login Swift telah dinonaktifkan, **When** pengguna mengaktifkan buka saat masuk, **Then** hanya Washol baru yang terdaftar dan status tetap sesuai setelah aplikasi dibuka ulang.
- **Given** mode otomatis aktif, **When** Mac bangun saat pencarian berlangsung, **Then** hasil sebelum tidur diabaikan dan pencarian baru dijalankan.
- **Given** pengguna memilih kota manual saat lokasi diperbarui, **When** hasil lama tiba, **Then** kota manual tetap dipakai.
- **Given** pengingat diaktifkan, **When** jadwal berhasil diperbarui, **Then** hanya waktu mendatang yang masuk antrean dan setiap waktu unik.
