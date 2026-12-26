# Audit jadwal Washol sebelum penyelarasan

Pada 22 Desember 2026, pemeriksaan diperluas dari delapan sampel [fase 1](fase-1.md) ke 915 waktu salat. Pengujian ini mencakup 183 kombinasi kota dan tanggal pada lima kota. Waktu pembanding berasal dari tabel bulanan Tirto yang mencantumkan Kemenag sebagai sumber. Sampel ini berguna untuk mengenali pola dan belum membuktikan kecocokan langsung dengan [SIHAT](https://sihat.kemenag.go.id/jadwal-salat).

## Hasil

[Selisih jadwal](../GLOSSARY.md) dihitung dari jam lokal Washol dikurangi jam lokal pembanding. Setiap angka pada tabel merupakan jumlah hari. Kolom Magrib hanya memuat selisih yang terjadi.

| Kota dan bulan | Hari | Zuhur −1 menit | Zuhur −2 menit | Magrib |
| --- | ---: | ---: | ---: | --- |
| [Bandung, Februari 2026](https://jadwal-sholat.tirto.id/kota-bandung/2026-02) | 28 | 28 | 0 | 25 hari −4 menit, 3 hari −5 menit |
| [Bandung, Desember 2026](https://jadwal-sholat.tirto.id/kota-bandung/2026-12) | 31 | 28 | 3 | 15 hari −4 menit, 16 hari −5 menit |
| [Malang, Desember 2026](https://jadwal-sholat.tirto.id/kota-malang/2026-12) | 31 | 31 | 0 | 30 hari sama, 1 hari −1 menit |
| [Yogyakarta, Desember 2026](https://jadwal-sholat.tirto.id/kota-yogyakarta/2026-12) | 31 | 31 | 0 | 26 hari sama, 5 hari −1 menit |
| [Makassar, Desember 2026](https://jadwal-sholat.tirto.id/kota-makassar/2026-12) | 31 | 31 | 0 | 21 hari sama, 10 hari −1 menit |
| [Jayapura, Desember 2026](https://jadwal-sholat.tirto.id/kota-jayapura/2026-12) | 31 | 23 | 8 | 27 hari sama, 4 hari −1 menit |

| Salat | Lebih awal | Sama | Lebih akhir |
| --- | ---: | ---: | ---: |
| Subuh | 0 | 162 | 21 |
| Zuhur | 183 | 0 | 0 |
| Asar | 15 | 168 | 0 |
| Magrib | 79 | 104 | 0 |
| Isya | 29 | 151 | 3 |

### Apa yang sudah diketahui

- Penambahan satu menit pada Zuhur akan menyamakan 172 dari 183 sampel. Sebelas lainnya masih lebih awal satu menit. [Jurnal Bimas Islam, catatan 33](https://jurnalbimasislam.kemenag.go.id/index.php/jbi/article/download/166/114#page=29) memuat contoh penambahan tiga menit untuk Zuhur. Aturan operasional SIHAT saat ini belum terkonfirmasi dari contoh tersebut.
- Menambahkan lima menit tetap untuk Magrib Bandung akan membuat 40 dari 59 hari justru terlambat satu menit. [Buku Saku Hisab Rukyat, Kemenag](https://simbi.kemenag.go.id/eliterasi/storage/perpustakaan/slims/repository/03f85417caf65e123a2d5f552fdd0102.pdf#page=90) membahas pengaruh ketinggian terhadap kerendahan ufuk. [Studi Bandung](https://journal.walisongo.ac.id/index.php/ahkam/article/view/1858) mencatat perbedaan penerapan koreksi ini. Data di atas belum mengisolasi penyebab selisih.
- [SIHAT](https://sihat.kemenag.go.id/jadwal-salat) membedakan kabupaten/kota dan kecamatan. Membandingkan titik perangkat dengan jadwal kota lain dapat menghasilkan selisih yang tidak berkaitan dengan rumus.
- [Ketentuan API SIHAT](https://sihat.kemenag.go.id/pengembang) mencakup pendaftaran, persetujuan, token pribadi, batas pemakaian dan atribusi. Token pribadi tidak boleh dibundel bersama aplikasi publik.

### Cara memeriksa kembali

Gunakan kota manual dan tanggal Gregorian lokal pada tabel. Perhitungan awal memakai koordinat Washol, deklinasi saat tengah hari, sudut Subuh −20°, Magrib −1°, Isya −18°, faktor Asar satu, pembulatan ke atas dan tambahan dua menit untuk kelima waktu. Bandingkan kolom Subuh, Zuhur, Asar, Magrib dan Isya dari setiap tanggal. Lewati kolom Duha. Hitung selisih dalam menit dan pisahkan selisih awal dan akhir agar keduanya tidak saling meniadakan.
