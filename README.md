# Washol

[Buka halaman pengenalan](landing/index.html) atau lihat [hasil pengujian fase 1](docs/fase-1.md). Untuk mencoba demo tanpa server, buka `landing/index.html` di browser. Folder ini berdiri sendiri dan tidak disertakan di paket Tauri.

**Paket saat ini masih memakai perkiraan lokal.** Jadwal bulanan SIHAT belum disertakan. Di sampel Bandung, perkiraan Magrib muncul lima menit lebih awal dari jadwal pembanding. Cek jadwal masjid setempat.

Washol memakai lima waktu dari [SIHAT Kementerian Agama Republik Indonesia](https://sihat.kemenag.go.id/jadwal-salat) persis hingga menit saat data untuk wilayah dan tanggal setempat tersedia di aplikasi. Bila data belum lengkap atau lokasi ambigu, label “Perkiraan” muncul di panel dan pengingat Mac. Lihat [cara menyiapkan paket offline](docs/pengembangan.md#jadwal-sihat-offline).

Pilihan manual lama “Jakarta” kini tampil sebagai **Kota Administrasi Jakarta Pusat**. Nama “Jakarta” dari lokasi otomatis saja belum cukup untuk memilih wilayah itu. Jika pengaturan lokasi rusak, Washol meminta konfirmasi kota sebelum melanjutkan hitung mundur dan membatalkan pengingat lama di Mac.

Washol menggunakan Tauri 2. Kode versi Swift dan alat migrasinya tersedia di [arsip Swift](https://github.com/husain-bolt/washol-app/tree/legacy/swift).

Cari **Washol** di Launchpad atau buka **/Applications/Washol.app** di Mac Apple Silicon dengan macOS 14 atau lebih baru. Izinkan Lokasi dan Notifikasi. Jika panel tertutup saat izin muncul, klik Washol di menu bar. Menu bar menampilkan logo Fajar v2 dan hitung mundur dalam badge berwarna utama Washol. Saat Washol aktif, Touch Bar menampilkan hitung mundur dan jam adzan berikutnya.

Untuk melihat nama salat dan jam adzan saat memakai aplikasi lain, pilih Pengaturan Sistem → Papan Ketik → Pengaturan Touch Bar → App Controls dan aktifkan Show Control Strip. Ketuk indikator hijau untuk membuka widget. Build lokal memakai API privat macOS untuk Control Strip. Build standar hanya menyediakan App Controls. Ketersediaannya bergantung pada versi macOS dan mode Touch Bar. Indikator tidak tampil saat Washol ditutup, saat Control Strip tersembunyi, atau ketika tombol fungsi mengambil alih Touch Bar.

Klik tanda minus, tekan ⌘M atau klik di luar panel untuk kembali ke menu bar. Klik nama kota di kiri bawah untuk memilih **Gunakan lokasi Mac** atau kota manual. Jika izin lokasi ditolak, buka Pengaturan Sistem → Privasi & Keamanan → Layanan Lokasi. Wi-Fi perlu aktif agar Mac dapat menentukan lokasinya.

## Buka saat masuk

Aktifkan **Buka saat masuk ke Mac** melalui ikon roda gigi di panel. Kelola lewat Pengaturan Sistem → Umum → Item Masuk & Ekstensi → Buka Saat Masuk. Jika kamu memilih Keluar, aplikasi tetap tertutup sampai dibuka manual atau kamu masuk kembali.

Untuk mengaktifkannya lewat Terminal, jalankan `"/Applications/Washol.app/Contents/MacOS/Washol" --enable-login`. Gunakan `--login-status` untuk memeriksa status tanpa mengubahnya.

## Cara kerja

Dalam mode otomatis, Core Location memperbarui posisi saat Washol dibuka, setiap 30 menit, setelah Mac bangun dan saat zona waktu sistem berubah. Layanan Apple mencari kota dan zona waktu. Washol memilih jadwal di perangkat dengan zona waktu lokasi. Jika wilayahnya jelas, jadwal otomatis mengikuti kota yang sama dengan pilihan manual. Jika pencarian sementara gagal, lokasi terakhir tetap dipakai dan aplikasi mencoba lagi setelah dua menit. Memilih kota manual menghentikan pembaruan lokasi otomatis.

Jadwal perkiraan menggunakan ketinggian Matahari −20° untuk Subuh, −1° untuk Magrib dan −18° untuk Isya. Asar memakai faktor bayangan satu. Waktu dibulatkan ke atas ke menit berikutnya lalu ditambah dua menit. Acuan sudut berasal dari [99 Tanya Jawab Masalah Hisab Rukyat, Kemenag](https://simbi.kemenag.go.id/eliterasi/storage/perpustakaan/slims/repository/a5f2ab57a51eee8abdc3f1466819dbfe.pdf#page=65). Jadwal bisa berbeda dari masjid setempat. Wilayah lintang tinggi tanpa waktu senja yang sesuai belum didukung.

Notifikasi lokal dijadwalkan untuk hari ini dan hingga 11 hari berikutnya. Meski memilih Keluar, notifikasi yang sudah terjadwal bisa tetap muncul. Buka kembali aplikasi untuk memperbarui jadwal. Mode Fokus dan kondisi tidur Mac dapat menunda pemberitahuan.

## Design system

Semua agen dan kontributor mengikuti [standar wajib Washol](AGENTS.md#standar-wajib-untuk-semua-agen). Jika alat tidak memuat instruksi proyek secara otomatis, sertakan `AGENTS.md` sebagai konteks awal. [Panduan pengembangan](docs/pengembangan.md#standar-lintas-agen) menjelaskan pemeriksaan otomatis dan tinjauan visual.

[Lihat identitas visual dan standar grafis](design-system/washol/identitas.html) untuk makna dan penggunaan logo. [Indeks aset](assets/README.md) menyediakan berkas SVG dan PNG.

[Buka dokumentasi visual](design-system/washol/preview.html) di browser untuk melihat contoh komponen dan membandingkan tema terang dan gelap. [Baca spesifikasi Markdown](design-system/washol/MASTER.md) untuk menerapkan standar Washol pada desktop dan mobile.

## Instalasi dan pembaruan di Mac

Pilih **Keluar** di panel Washol sebelum memperbarui. Dari direktori utama proyek, jalankan perintah berikut untuk memasang varian standar di `/Applications/Washol.app`.

```sh
npm ci
npm run mac:install
```

Untuk varian lokal dengan Control Strip, gunakan `npm run mac:install:local`. Kedua varian memakai lokasi yang sama dan membuka Washol setelah instalasi. Perintah `npm run mac` dan `npm run mac:local` hanya membuat dan memeriksa paket. Lihat [panduan build, pengujian, dan migrasi](docs/pengembangan.md).
