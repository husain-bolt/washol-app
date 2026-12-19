# Washol

Cari **Washol** di Launchpad atau buka **~/Applications/Washol.app** di Mac Apple Silicon dengan macOS 14 atau lebih baru. Izinkan Lokasi dan Notifikasi. Jika panel tertutup saat izin muncul, klik Washol di menu bar. Menu bar menampilkan hitung mundur hijau dengan teks putih. Saat Washol aktif, Touch Bar menampilkan hitung mundur dan jam azan berikutnya.

Untuk melihat nama salat dan jam azan saat memakai aplikasi lain, pilih Pengaturan Sistem → Papan Ketik → Pengaturan Touch Bar → App Controls dan aktifkan Show Control Strip. Ketuk indikator hijau untuk membuka widget. Washol memakai API privat macOS untuk Control Strip. Ketersediaannya bergantung pada versi macOS dan mode Touch Bar. Indikator tidak tampil saat Washol ditutup, saat Control Strip tersembunyi, atau ketika tombol fungsi mengambil alih Touch Bar.

Klik tanda minus, tekan ⌘M atau klik di luar panel untuk kembali ke menu bar. Klik nama kota di kiri bawah untuk memperbarui posisi. Jika izin lokasi ditolak, buka Pengaturan Sistem → Privasi & Keamanan → Layanan Lokasi. Wi-Fi perlu aktif agar Mac dapat menentukan lokasinya.

## Buka saat masuk

Washol bisa dibuka otomatis setelah kamu masuk ke akun Mac. Kelola lewat Pengaturan Sistem → Umum → Item Masuk & Ekstensi → Buka Saat Masuk. Jika kamu memilih Keluar, aplikasi tetap tertutup sampai dibuka manual atau kamu masuk kembali.

Untuk mengaktifkan untuk aplikasi terpasang, jalankan `"$HOME/Applications/Washol.app/Contents/MacOS/WaktuSalat" --enable-login`. Gunakan `--login-status` untuk memeriksa status tanpa mengubahnya.

## Cara kerja

Core Location memperbarui posisi saat aplikasi dibuka, setiap 30 menit dan setelah Mac bangun. Aplikasi menghitung waktu langsung di perangkat. Tidak ada panggilan API jadwal. Layanan Apple mencocokkan koordinat dengan nama kota, negara, dan zona waktu. Jika kota tidak tersedia, widget menampilkan wilayah terdekat yang diketahui. Jika pencarian gagal, aplikasi mencoba lagi setelah dua menit. Jadwal dan notifikasi menggunakan zona waktu Mac sampai zona waktu lokasi tersedia.

Jadwal perkiraan menggunakan ketinggian Matahari −20° untuk Subuh, −1° untuk Magrib dan −18° untuk Isya. Asar memakai faktor bayangan satu. Waktu dibulatkan ke atas ke menit berikutnya lalu ditambah dua menit. Acuan sudut berasal dari [99 Tanya Jawab Masalah Hisab Rukyat, Kemenag](https://simbi.kemenag.go.id/eliterasi/storage/perpustakaan/slims/repository/a5f2ab57a51eee8abdc3f1466819dbfe.pdf#page=65). Jadwal bisa berbeda dari masjid setempat. Wilayah lintang tinggi tanpa waktu senja yang sesuai belum didukung.

Notifikasi lokal dijadwalkan untuk hari ini dan hingga 11 hari berikutnya. Meski memilih Keluar, notifikasi yang sudah terjadwal bisa tetap muncul. Buka kembali aplikasi untuk memperbarui jadwal. Mode Fokus dan kondisi tidur Mac dapat menunda pemberitahuan.

## Build

Jalankan `bash build.sh` dengan Command Line Tools Swift 6.1.2. Aplikasi menggunakan tanda tangan lokal ad hoc.
