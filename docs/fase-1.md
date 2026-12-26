# Fase 1 · Washol untuk desktop

Pengguna yang sedang bekerja perlu melihat sisa waktu salat yang sesuai dengan lokasi dan tanggalnya, serta memahami kapan informasi itu tidak tersedia. Pengunjung baru perlu melihat manfaat Washol dan status masing-masing platform sebelum mencoba aplikasi.

## Kriteria penerimaan

| Given | When | Then |
| --- | --- | --- |
| Kota di WIB, WITA, dan WIT | Lima waktu dibandingkan dengan jadwal terbitan lain pada tanggal yang sama | Selisih tiap waktu tercatat dan dapat diperiksa ulang. |
| Semua kota manual | Hari berganti, termasuk tahun kabisat | Lima jadwal berurutan, tanggal lokal sesuai, dan setelah Isya hitung mundur menuju Subuh besok. |
| Panel sudah terbuka | Pembaruan gagal lalu kembali berhasil | Angka yang kedaluwarsa disembunyikan dan jadwal pulih otomatis. |
| Pengaturan tersimpan rusak | Aplikasi dibuka | Pengguna melihat peringatan dan dapat memilih kota. |
| Izin lokasi ditolak | Pengguna memilih kota manual dan membuka ulang aplikasi | Kota dan zona yang benar digunakan tanpa perlu izin lokasi. |
| Panel disembunyikan | Pengguna berpindah aplikasi | Indikator berjalan di Mac dan Windows, posisi pilihan Windows bertahan setelah mulai ulang. |
| Pengunjung membuka halaman di laptop atau ponsel | Memilih “Lihat cara kerjanya” | Demo menunjukkan hubungan hitung mundur dan jadwal. Status tiap platform serta batas ketersediaan fitur jelas. |

Al-Qur’an dan terjemahan direncanakan setelah fase ini. Halaman pengenalan terpisah dari paket aplikasi.

## Hasil pemeriksaan jadwal

Angka pada tabel adalah selisih dalam menit, dihitung dari waktu Washol dikurangi jadwal pembanding. Tanda minus berarti Washol lebih awal. [CSV pengujian](../src-tauri/tests/jadwal.csv) memuat jam pembanding dan selisih untuk setiap baris. Hitung ulang dengan `cargo test --locked --manifest-path src-tauri/Cargo.toml published_schedules -- --nocapture`. Tes mendeteksi perubahan dari hasil yang tercatat. Lulusnya tes tidak menjamin ketepatan waktu ibadah.

| Kota dan sumber | Tanggal lokal | Subuh | Zuhur | Asar | Magrib | Isya |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [Jakarta](https://dki.kemenag.go.id/storage/files/Jadwal%20Imsakiyah%202026%20%281%29.pdf) | 19 Feb 2026 | +1 | −1 | 0 | 0 | 0 |
| [Bandung](https://simas.kemenag.go.id/profil/masjid/01.4.13.20.06.000049) | 21 Des 2026 | +1 | −1 | 0 | −5 | 0 |
| [Yogyakarta](https://simas.kemenag.go.id/profil/masjid/01.1.15.05.10.000001) | 21 Des 2026 | 0 | −1 | 0 | 0 | 0 |
| [Surabaya](https://simas.kemenag.go.id/profil/masjid/01.5.16.37.03.000010) | 22 Des 2026 | 0 | −1 | 0 | 0 | 0 |
| [Medan](https://simas.kemenag.go.id/profil/masjid/01.4.02.26.21.000020) | 21 Des 2026 | +1 | −1 | −1 | 0 | 0 |
| [Denpasar](https://jadwal-sholat.tirto.id/kota-denpasar) | 21 Des 2026 | 0 | −1 | 0 | 0 | −1 |
| [Makassar](https://simas.kemenag.go.id/profil/masjid/01.6.26.22.10.000178) | 21 Des 2026 | 0 | −1 | 0 | 0 | 0 |
| [Jayapura](https://simas.kemenag.go.id/profil/masjid/01.4.32.29.03.000001) | 21 Des 2026 | 0 | −2 | 0 | 0 | 0 |

Jakarta memakai baris 1 Ramadan dari Kanwil DKI sesuai [tanggal yang ditetapkan Kemenag](https://dki.kemenag.go.id/berita/pemerintah-tetapkan-1-ramadan-1447-h-jatuh-pada-19-februari-2026-0pIkk). Denpasar memakai tabel Tirto. Enam kota lain memakai jadwal kota dari SIMAS Kemenag yang menampilkan data SIHAT. Halaman harian berubah sesuai tanggal. Data uji disimpan agar perbandingan bisa diulang tanpa jaringan.

Dari 40 waktu, 26 sama persis, 12 berselisih satu menit, satu berselisih dua menit, dan satu berselisih lima menit. Hanya ada satu tanggal per kota. Pemeriksaan terpisah terhadap 25 kota selama 366 hari tahun 2028 menguji urutan waktu dan tanggal setempat.

**Temuan terbuka untuk rilis.** Magrib Bandung 21 Desember menunjukkan 18.06 WIB di Washol dan 18.11 WIB di pembanding. [Tabel bulanan Bandung](https://jadwal-sholat.tirto.id/kota-bandung/2026-12) juga menunjukkan 18.11. Washol memakai sudut −1° tanpa koreksi ketinggian. [Studi kasus Bandung](https://journal.walisongo.ac.id/index.php/ahkam/article/view/1858) membahas pengaruh ketinggian. Penyebab persis selisih ini belum terkonfirmasi. Seluruh sampel Zuhur juga lebih awal satu hingga dua menit. Sebelum menyelaraskan metode, bandingkan koordinat acuan, ketinggian, pembulatan dan tambahan waktu pada beberapa tanggal. Jangan menambahkan lima menit tetap berdasarkan satu sampel.

## Verifikasi aplikasi dan halaman

- Build panel, tiga tes desain dan sepuluh tes Rust lulus. Uji pengaturan mencakup berkas baru, rusak, gagal dibaca, kota manual yang tidak cocok dengan zona atau koordinat, serta pemuatan ulang 25 kota.
- Saat pengaturan rusak, panel meminta konfirmasi lokasi dan indikator menahan hitung mundur. Di Mac, peluncuran biasa membatalkan antrean notifikasi Washol untuk lokasi yang tidak dapat dipastikan. Setelah memilih lokasi, aktifkan kembali pengingat jika diperlukan.
- [Landing page](../landing/index.html) bisa dibuka langsung tanpa server. Seluruh aset dan simulasi ada di folder yang sama. Demo memakai jadwal contoh hasil Washol. Halaman tidak meminta lokasi dan tidak mengirim formulir. Kontrol “Contoh jadwal” dan “Jam simulasi” memakai panel konteks dan pengatur dengan target sentuh 44 CSS px, dukungan keyboard, serta warna fokus yang terlihat.
- Chrome headless menguji halaman pada lebar 320, 375, 768, 1024 dan 1440 piksel. Navigasi, FAQ, pergantian kota, penggeseran jam, hitung mundur per detik, dan peralihan setelah Isya diperiksa; tidak ada gulir horizontal. Simulasi respons Tauri menguji kondisi gagal, pulih, tanggal kedaluwarsa, pengaturan rusak, penolakan lokasi, pilihan manual, serta pembesaran teks sampai 200%.
- Revamp landing diperiksa lagi di Chrome pada lebar 320–1440 CSS px. Parallax bergerak maju dan mundur, animasi ponsel mengikuti guliran biasa, dan preferensi kurangi gerakan menampilkan adegan statis. Demo berfungsi saat GSAP tidak termuat. Saat JavaScript mati, jadwal contoh, FAQ, dan tautan unduhan tetap dapat dibaca. Bagian fitur tambahan diuji tanpa mengubah timeline pembuka.
- Revisi adegan pembuka memisahkan animasi teks saat halaman dibuka dari ilustrasi yang muncul saat digulir. Chrome memeriksa gerakan fajar, masuknya laptop, sorotan Asar, senja, dan gulir balik. Ponsel dan layar pendek mengikuti alur dokumen.
- Uji lanjutan mencakup judul terpusat, perubahan warna latar, gerakan laptop dan panel, serta gradien menuju simulasi. Pada uji gulir desktop dengan CPU Chrome diperlambat 4×, waktu layout kumulatif tercatat 10 ms. Kontrol kota dan jam tetap dapat digunakan melalui tautan langsung dan navigasi keyboard.
- Uji di sistem asli yang tersisa mengacu pada [panduan pengembangan](pengembangan.md). Periksa installer Windows 11 x64, izin lokasi, tray, posisi indikator saat monitor berubah dan setelah mulai ulang. Di Mac, periksa izin, pengiriman pengingat, buka saat masuk, bangun dari tidur dan interaksi Touch Bar pada perangkat yang mendukungnya. Pemeriksaan tanda tangan lokal belum mencakup notarisasi Apple.

### Uji Windows dari arsip sumber

Ekstrak ke folder kosong di Windows 11 x64 dan gunakan [prasyarat build Windows](pengembangan.md#build-lokal). Di PowerShell dari folder hasil ekstraksi, jalankan perintah berikut satu per satu. Hentikan bila salah satu gagal.

```powershell
npm ci
py -3 design-system/washol/test_design.py
npm run win -- --target x86_64-pc-windows-msvc --ci -- --locked
cargo test --locked --release --target x86_64-pc-windows-msvc --manifest-path src-tauri/Cargo.toml
./scripts/check-windows.ps1
```

Tutup sesi Washol lain sebelum menjalankan skrip. Jalankan `./scripts/check-windows.ps1 -TestDrag` hanya pada akun uji karena simulasi menyimpan posisi indikator. Uji juga installer di `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. Catat versi Windows, skala layar, hasil tiap langkah dan selisih dari kriteria di atas.
