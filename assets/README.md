# Logo Washol

Buka [Perbandingan.png](Perbandingan.png) untuk membandingkan ketiga opsi. Baris bawah menyimulasikan tampilan simbol 18 pt di menu bar macOS. Angka penghitung waktu hanya contoh.

- **01 Hilal** menyatukan huruf W, lengkung masjid, dan bulan sabit.
- **02 Mihrab** menggabungkan bentuk mihrab dengan jarum jam untuk menandai waktu salat.
- **03 Fajar** menggambarkan matahari di atas mushaf terbuka. Lima sinarnya mewakili lima waktu salat.

Warna dari App.swift dibulatkan ke sRGB 8 bit. Hijau hutan `#214A33`, krem `#FCFAF2`, dan sage `#DEEBCC`.

## Isi tiap folder

| Berkas | Kegunaan |
| --- | --- |
| Washol.svg | Simbol vektor yang dapat disunting |
| Washol.png | Simbol transparan 1024 × 1024 untuk latar terang |
| Washol-Nama.png | Simbol dan nama Washol pada latar transparan |
| Washol-Icon.png | Ikon aplikasi 1024 × 1024 beserta latar dan sudut membulat |
| Washol.icns | Ikon macOS dalam 10 ukuran dan skala |
| WasholTemplate*.png | Simbol monokrom 18 pt dengan skala 1×, 2×, dan 3× |

Untuk mencoba satu opsi di proyek Swift ini, salin aset pilihan ke Contents/Resources di dalam bundel aplikasi sebelum langkah codesign di build.sh. Untuk ikon aplikasi, gunakan Washol.icns dan isi CFBundleIconFile dengan Washol.icns di Info.plist. Untuk menu bar, sertakan berkas WasholTemplate, muat dengan NSImage(named: "WasholTemplate"), lalu atur isTemplate menjadi true agar simbol mengikuti warna menu bar.

Folder Konsep berisi gambar awal ImageGen dan prompt. Gunakan aset di folder bernomor untuk implementasi. Kode dan bundel aplikasi belum diubah.
