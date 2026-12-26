# Logo Washol

Mulai dari [Identitas visual dan standar grafis](../design-system/washol/identitas.html) atau [unduh PDF](../design-system/washol/Identitas-Washol.pdf). Gunakan satu gambar horizontal yang memuat simbol Fajar v2 dan tulisan Washol.

| Bentuk | Hijau untuk latar terang | Putih untuk latar gelap |
| --- | --- | --- |
| Logo SVG untuk aplikasi dan web | [washol.svg](../public/washol.svg) | [washol-white.svg](../public/washol-white.svg) |
| PNG transparan 2.048 × 512 untuk dokumen | [washol.png](Washol/washol.png) | [washol-white.png](Washol/washol-white.png) |
| Simbol untuk bidang persegi | [Washol-Hijau.svg](Fajar-v2/Washol-Hijau.svg) | [Washol-Putih.svg](Fajar-v2/Washol-Putih.svg) |

## Memelihara aset

- Edit sumber [simbol](Fajar-v2/Washol-Hijau.svg) dan [huruf](Washol/wordmark.svg). Keduanya memakai kurva vektor. Warna logo horizontal mengikuti `color.wordmark` di [MASTER.md](../design-system/washol/MASTER.md).
- Jalankan `npm run design` dari direktori utama untuk menghasilkan kedua SVG horizontal di `public/` dan `landing/`. Keduanya perlu menyertakan logo karena paket aplikasi dan situs dapat dibuka terpisah. Periksa dengan `npm run design:check`.
- Saat memperbarui edisi panduan, ekspor ulang kedua logo dari SVG ke PNG transparan, perbarui contoh yang berubah, lalu cetak [sumber HTML](../design-system/washol/identitas.html) ke PDF dengan latar aktif dan tanpa header atau footer browser. PNG dan PDF merupakan ekspor manual.
- Ikon aplikasi dan templat menu bar tetap memakai simbol Fajar v2. Berkas lama berakhiran `-Nama.png` dan pratinjau lama disimpan untuk riwayat desain.

## Arsip konsep awal

Buka [Perbandingan.png](Perbandingan.png) untuk membandingkan ketiga opsi. Baris bawah menyimulasikan tampilan simbol 18 pt di menu bar macOS. Angka penghitung waktu hanya contoh.

- **01 Hilal** menyatukan huruf W, lengkung masjid, dan bulan sabit.
- **02 Mihrab** menggabungkan bentuk mihrab dengan jarum jam untuk menandai waktu salat.
- **03 Fajar** menggambarkan matahari di atas mushaf terbuka. Lima sinarnya mewakili lima waktu salat.

Warna dari App.swift dibulatkan ke sRGB 8 bit. Hijau hutan `#214A33`, krem `#FCFAF2`, dan sage `#DEEBCC`.

### Isi folder bernomor

| Berkas | Kegunaan |
| --- | --- |
| Washol.svg | Simbol vektor yang dapat disunting |
| Washol.png | Simbol transparan 1024 × 1024 untuk latar terang |
| Washol-Nama.png | Simbol dan nama Washol pada latar transparan |
| Washol-Icon.png | Ikon aplikasi 1024 × 1024 beserta latar dan sudut membulat |
| Washol.icns | Ikon macOS dalam 10 ukuran dan skala |
| WasholTemplate*.png | Simbol monokrom 18 pt dengan skala 1×, 2×, dan 3× |

Folder Konsep menyimpan gambar awal dan prompt. Instruksi bundel Swift terdahulu hanya berlaku untuk cabang `legacy/swift`. Ikuti [panduan pengembangan Tauri](../docs/pengembangan.md) untuk aplikasi saat ini.
