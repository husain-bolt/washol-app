# Design System Washol

Versi 1.5.0

Standar desain Washol untuk desktop dan mobile. Gunakan token, komponen, dan pola interaksi bersama agar jadwal salat tetap mudah dibaca dan digunakan di setiap platform.

## Prinsip

- **Jadwal terbaca sekilas.** Utamakan nama salat berikutnya, jam, dan hitung mundur. Simpan daftar harian serta konteks lokasi di bawahnya.
- **Waktu punya konteks.** Sebutkan tanggal jadwal dan tampilkan “besok” saat hitung mundur melewati tengah malam. Tandai lokasi terakhir yang masih dipakai.
- **Interaksi mengikuti perangkat.** Pertahankan makna, urutan informasi, dan status di semua platform. Gunakan kontrol, navigasi, serta izin sistem yang familier pada perangkat pengguna.
- **Status bisa dipahami semua orang.** Lengkapi warna dengan kata atau simbol bermakna. Sediakan jalur pemulihan saat lokasi, jadwal, atau izin belum tersedia.

Washol menggunakan Tauri 2. Panel macOS mengikuti tema sistem. Pola mobile menjadi acuan pengembangan.

## Fondasi

### Logo Washol

Gunakan satu logo untuk panel, halaman unduhan dan dokumentasi. [Panduan identitas visual dan standar grafis](identitas.html) menjelaskan makna Fajar v2, bentuk huruf, ruang bebas, ukuran minimum dan contoh pemakaian. Lihat juga [strategi merek](../../docs/strategi-merek.md) untuk pesan dan nada bicara.

Logo horizontal menggabungkan simbol Fajar v2 dan [huruf Washol](../../assets/Washol/wordmark.svg) dalam satu SVG berasio 4 banding 1. Jalankan `npm run design` untuk menghasilkan varian dari simbol hijau, kurva huruf dan token `color.wordmark`. Perintah `npm run design:check` memeriksa salinan di `public/` dan `landing/`.

| Aset | Penggunaan |
| --- | --- |
| [Logo hijau](../../public/washol.svg) dan [logo putih](../../public/washol-white.svg) | Tinggi 30 pada panel, 36 di navigasi web lebar, 30 di ponsel dan 32 di kaki halaman. Pakai putih di atas bidang gelap. Sediakan ruang bebas minimal seperempat lebar simbol di sekeliling logo. |
| [Simbol hijau](../../assets/Fajar-v2/Washol-Hijau.svg) dan [simbol putih](../../assets/Fajar-v2/Washol-Putih.svg) | Favicon atau indikator yang ruangnya terbatas. Sembunyikan simbol dekoratif dari pembaca layar. |
| [Ikon aplikasi PNG](../../assets/Fajar-v2/Washol-Icon.png) dan [ICNS](../../assets/Fajar-v2/Washol.icns) | Gunakan ICNS di macOS. Pakai sumber master untuk membuat ekspor sesuai mask dan bidang aman sistem target. |
| [Template monokrom 18 pt](../../assets/Fajar-v2/WasholTemplate.png) | Untuk ikon yang diwarnai oleh macOS. Gunakan varian 2× dan 3× sesuai skala. |

Gunakan satu keluarga ikon per permukaan. Ukuran visual umum 16 untuk baris dan 20–24 untuk aksi. Ikon salat di macOS menggunakan SF Symbols `sunrise.fill`, `sun.max.fill`, `sun.haze.fill`, `sunset.fill`, dan `moon.stars.fill`, sesuai urutan salat. Pada platform lain, pilih padanan dengan makna dan bobot visual serupa. Selalu sertakan nama salat dalam teks.

### Token warna semantik

Gunakan nama token sesuai peran dan ikuti tampilan sistem. Definisikan nilai warna pada tema pusat aplikasi. Nilai berikut memakai sRGB. Uji warna aktual setelah efek transparansi, elevasi, dan state berlapis diterapkan. [Apple HIG — Dark Mode](https://developer.apple.com/design/human-interface-guidelines/dark-mode)

| Token | Terang | Gelap | Gunakan untuk |
| --- | --- | --- | --- |
| `color.canvas` | `#FCFAF2` | `#101B15` | Latar dasar panel atau halaman. |
| `color.surface` | `#FFFFFF` | `#17261D` | Latar kartu, daftar, kolom pengaturan, dan dialog. |
| `color.text` | `#1D2C23` | `#F5F3E8` | Teks dan ikon primer pada canvas atau surface. |
| `color.wordmark` | `#214A33` | `#FFFFFF` | Warna seluruh logo horizontal di panel dan di web. |
| `color.schedule` | `#1D2C23` | `#FFFFFF` | Semua jam jadwal serta nama dan ikon salat mendatang, termasuk baris yang disorot. |
| `color.muted` | `#526357` | `#B0BFB2` | Metadata dan teks sekunder pada canvas atau surface. |
| `color.border` | `#D6DFC9` | `#37483E` | Garis pemisah dekoratif. |
| `color.outline` | `#6A7D6E` | `#7D9786` | Batas visual esensial kontrol pada canvas atau surface. |
| `color.brand` | `#214A33` | `#BDE0AF` | Isi kartu hitung mundur dan tombol utama. |
| `color.on-brand` | `#FCFAF2` | `#143220` | Teks dan ikon di atas brand. |
| `color.brand-soft` | `#DEEBCC` | `#263F30` | Latar baris salat berikutnya dan status informatif. |
| `color.on-brand-soft` | `#214A33` | `#D6ECD2` | Teks dan ikon di atas brand-soft. |
| `color.focus` | `#1F642D` | `#C5E995` | Cincin fokus pada canvas atau surface. |
| `color.warning` | `#8A4D12` | `#FFCB84` | Isi status peringatan kuat atau teks peringatan pada warning-soft, canvas, dan surface. |
| `color.on-warning` | `#FFFFFF` | `#3B250C` | Teks dan ikon di atas isi warning. |
| `color.warning-soft` | `#FCEBD5` | `#432F18` | Latar peringatan yang masih memungkinkan penggunaan jadwal, misalnya lokasi terakhir. |
| `color.danger` | `#A22939` | `#FFAEB1` | Isi status gagal yang kuat atau teks gagal pada danger-soft, canvas, dan surface. |
| `color.on-danger` | `#FFFFFF` | `#41171A` | Teks dan ikon di atas isi danger. |
| `color.danger-soft` | `#FCE8E8` | `#402528` | Latar kegagalan yang memerlukan tindakan, misalnya jadwal tak dapat dihitung. |
| `color.indicator` | `#176E42` | `#176E42` | Latar badge status pada permukaan sistem yang mendukung badge terisi. |
| `color.on-indicator` | `#FFFFFF` | `#FFFFFF` | Teks badge indikator. |

Pasangan isi yang dipakai adalah `on-brand / brand`, `on-brand-soft / brand-soft`, `on-warning / warning`, `warning / warning-soft`, `on-danger / danger`, `danger / danger-soft`, dan `on-indicator / indicator`. Semua pasangan isi tersebut mencapai 4,5:1 pada kedua tema. Cincin fokus membutuhkan bidang bersebelahan yang kontras. Sediakan jarak 2 unit dari batas kontrol untuk menampilkan latar di sekeliling cincin, atau gunakan cincin sistem yang sesuai jika kontrol berada pada permukaan khusus. Ukur kembali keterbacaan badge terhadap permukaan host dan gunakan perilaku pewarnaan sistem jika perlu.

### Tipografi

Gunakan font sistem untuk teks, termasuk nama Washol di dalam kalimat. Logo memakai kurva vektor tetap. Pakai rupa rounded sistem macOS untuk hitung mundur bila tersedia. Gunakan angka tabular untuk jam dan durasi agar lebar angka tetap. Ukuran di tabel adalah acuan pada skala teks awal. Gunakan pt di Apple, sp pada teks Android, dan gaya teks setara yang mengikuti skala sistem pada desktop. Untuk dokumentasi web, padankan skala dengan rem.

| Token | Desktop, ukuran dan tinggi baris | Mobile, ukuran dan tinggi baris | Bobot dan peran |
| --- | --- | --- | --- |
| `type.countdown` | 44 / 52 | 48 / 56 | Medium, angka tabular. |
| `type.title` | 20 / 26 | 24 / 32 | Bold, judul layar atau panel. |
| `type.section` | 16 / 22 | 18 / 24 | Semibold, judul bagian. |
| `type.body` | 14 / 20 | 16 / 24 | Regular, isi serta baris jadwal. |
| `type.label` | 13 / 18 | 14 / 20 | Semibold, label tombol dan status. |
| `type.caption` | 12 / 16 | 13 / 18 | Regular, catatan dan metadata. |

### Jarak, bentuk, dan gerak

Gunakan unit logis platform untuk jarak dan geometri. Nilai awal komponen dapat tumbuh mengikuti isi dan ukuran teks. Pengecualian kepadatan berlaku pada permukaan yang ukurannya dikendalikan sistem, seperti menu bar.

| Token | Nilai | Penggunaan |
| --- | --- | --- |
| `space.1`, `space.2`, `space.3`, `space.4` | 4, 8, 12, 16 | Jeda ikon dan label, jarak antarbaris, padding komponen. |
| `space.5`, `space.6`, `space.8`, `space.12` | 20, 24, 32, 48 | Inset panel dan halaman, jarak antarseksi. |
| `radius.small`, `radius.medium`, `radius.large`, `radius.panel` | 6, 12, 20, 24 | Badge ringkas, baris dan tombol, kartu utama, panel. |
| `border.hairline`, `border.focus` | 1, 2 | Pemisah atau garis kontrol dan cincin fokus. |
| `panel.width`, `panel.height` | 334, 522 | Ukuran awal panel Tauri. Batasi tinggi pada area kerja dan izinkan gulir. |
| `indicator.height`, `indicator.padding` | 20, 9 | Tinggi dan inset horizontal badge menu bar. |
| `icon.row`, `icon.action`, `icon.logo` | 16, 20, 30 | Ukuran ikon salat, aksi dan logo. |
| `control.minimum`, `control.height`, `row.height` | 28, 32, 40 | Target minimum desktop, tombol dan baris jadwal pada skala awal. |
| `feedback.hover`, `feedback.press` | 8%, 14% | Campuran warna label pada permukaan tombol. |
| `elevation.base`, `elevation.card`, `elevation.overlay` | Tanpa bayangan, pemisahan dari permukaan, bayangan sistem | Permukaan dasar, kartu dalam halaman, panel atau dialog yang menutupi konten. |
| `motion.feedback`, `motion.reveal`, `motion.panel` | 100 ms, 160 ms, 220 ms | Umpan balik tekan, perubahan status, transisi panel. Gunakan easing keluar untuk masuk dan ikuti durasi komponen sistem jika tersedia. |

Untuk Reduce Motion, hapus gerakan dekoratif, hindari shimmer dan transisi posisi besar, serta tampilkan perubahan status segera. Angka detik berganti tanpa animasi. Jaga tata letak tetap stabil selama pemuatan serta pembaruan lokasi.

### Tata letak adaptif

| Permukaan | Tata letak |
| --- | --- |
| Panel menu bar macOS | Lebar awal 334 pt dan inset 20 pt. Susun merek, kartu salat berikutnya, daftar harian, dan aksi. Batasi panel pada area layar yang terlihat, serta gulirkan isi saat tinggi tersedia berkurang. |
| Jendela desktop | Di bawah 760 unit logis gunakan satu kolom. Mulai 760, kartu jadwal dan konteks lokasi atau pengaturan dapat bersebelahan ketika ruang tersisa mencukupi. Gunakan gutter 24–32 dan lebar isi maksimal 1200. |
| Ponsel | Satu kolom, gutter 16–20 serta ruang aman sistem. Urutan baca dan fokus mengikuti urutan isi pada layar. |
| Tablet | Mulai 760 unit logis, gunakan dua kolom bila isi tetap terbaca pada ukuran teks aktif. Pertahankan satu kolom saat orientasi atau ukuran teks membutuhkan ruang tambahan. |

## Komponen

### Jadwal dan indikator

| Komponen | Anatomi dan varian | Perilaku dan semantik |
| --- | --- | --- |
| Kartu salat berikutnya | Nama salat, jam adzan, hitung mundur tabular, sumber jadwal atau label “Perkiraan”. Varian hari ini dan besok. Radius 20, ruang dalam 16–24. | Kartu bersifat informatif. Baca nama, tanggal relatif, jam, lalu durasi sebagai satu konteks. Ketika salat berganti, perbarui kartu dan sorotan baris bersamaan. |
| Daftar harian | Judul “Jadwal salat”, tanggal lokal, lima baris. Tiap baris berisi ikon, nama, status, dan jam tabular rata kanan. Jarak ikon 12. | Urutkan kronologis. Nama dan jam mendatang memakai semibold dan warna `schedule`. Pertahankan latar `brand-soft` dan label “Berikutnya” pada salat terdekat hari ini. Setelah waktunya lewat, nama dan jam menjadi reguler. Jam tetap memakai `schedule`, sedangkan ikon, nama dan centang memakai `muted`. |
| Indikator menu bar | Simbol Fajar v2 di kiri nama salat dan hitung mundur tabular dalam badge `brand` dengan isi `on-brand`. Tinggi visual acuan 20 pt dan radius 6 pt. Gunakan “Washol” saat jadwal belum tersedia. | Kontrol membuka atau menutup panel. Beri nama aksi dan nilai status yang dapat dibaca saat fokus. Jaga tinggi dan lebar digit stabil. |
| Indikator Touch Bar | App Controls tampil saat panel aktif dan memuat salat, hitung mundur, dan jam. Control Strip memuat nama salat dan jam pada dua baris. Gunakan “Washol” saat jadwal belum tersedia. | Ketuk untuk menukar visibilitas panel. Control Strip adalah integrasi opsional yang bergantung pada perangkat dan macOS serta memakai API privat. Permukaan utama menyediakan jadwal lengkap. |

### Simulasi jadwal contoh

Halaman pengenalan memakai kontrol contoh yang terasa lembut dan menyatu dengan kartu. Kelompokkan pilihan kota, tanggal, dan zona sebagai satu panel konteks; kelompokkan jam simulasi dan rel waktunya sebagai panel pengatur. Gunakan latar sage sangat lembut, sudut membulat, serta chevron dan penanda vektor alih-alih tampilan kontrol formulir mentah. Hindari garis tegas dan tata letak kaku yang memisahkan label dari kontrolnya.

| Komponen | Anatomi dan varian | Perilaku dan semantik |
| --- | --- | --- |
| Panel contoh jadwal | Label kecil “Contoh jadwal”, kontrol pilih lebar penuh dengan chevron kanan, lalu tanggal dan zona waktu dengan penanda titik. Latar sage lembut dan sudut 20 CSS px. | Label terhubung ke kontrol pilih. Tinggi kontrol minimal 44 CSS px; nama kota panjang memakai elipsis dengan `title` utuh. Saat kota berubah, perbarui tanggal, zona, jadwal, penanda, dan hitung mundur bersamaan. |
| Panel jam simulasi | Label “Jam simulasi”, nilai waktu tabular dalam kapsul terang, rel dengan isian `brand` dan lima penanda waktu salat, thumb bulat 24 CSS px di dalam area sentuh 44 CSS px, serta petunjuk singkat. | Slider native mendukung panah keyboard. Menggeser rel menetapkan menit; simulasi langsung berjalan lagi dengan detik. `aria-valuetext` menyebut waktu dan zona. Saat waktu salat tercapai, perbarui kartu, sorotan, dan penanda tanpa hitung mundur negatif. Hormati Reduce Motion dengan mematikan transisi dekoratif. |

Gunakan fokus keyboard yang jelas pada kontrol pilih dan rel; hover atau tekan thumb memakai perubahan skala tanpa menggeser tata letak. Biarkan panel tumbuh dan bungkus label atau petunjuk dengan rapi saat teks diperbesar. Tampilkan jadwal contoh dengan kontrol nonaktif sebelum simulasi siap. Tampilkan petunjuk menggeser jam setelah kontrol aktif.

### Aksi dan umpan balik

| Komponen | Anatomi dan varian | Perilaku dan semantik |
| --- | --- | --- |
| Tombol | Label verba, ikon opsional. Varian utama terisi, sekunder outline, dan tersier teks atau ikon. Radius 12 untuk tombol kustom. | Definisikan default, hover, tekan, fokus, nonaktif, dan sibuk. Umpan balik tekan tidak menggeser layout. Saat permintaan masih diproses, tampilkan progres dan cegah pengiriman ulang. Pakai role tombol serta label untuk aksi ikon. |
| Kontrol lokasi | Ikon lokasi, nama kota, status bila perlu. Label aksi “Perbarui lokasi”. | Saat nama panjang, izinkan pembungkusan. Pada panel ringkas, sediakan nama utuh pada aksesibilitas dan bantuan. Pindahkan aksi lain ke baris berikut saat ruang sempit. |
| Kontrol notifikasi | Ikon lonceng atau sakelar berlabel “Notifikasi”, dengan nilai Aktif atau Nonaktif. | Pakai peran sakelar jika kontrol mengubah preferensi. Jika izin diblokir, tampilkan aksi membuka pengaturan dan jelaskan status. Aksesibilitas menyampaikan nilai dan aksi yang tersedia. |
| Pesan status | Ikon opsional, judul singkat, konteks dan tindakan jika ada. Varian informatif, peringatan, dan gagal. | Tempatkan pesan dekat konten terkait. Pakai teks untuk menyebut status. Pertahankan pesan yang memerlukan tindakan hingga keadaan pulih atau pengguna memilih langkah berikutnya. |
| Dialog atau panel pengaturan | Judul, konten, dan kelompok tindakan dengan label spesifik. Pakai kontrol asli platform. | Saat dibuka, pindahkan fokus ke judul atau kontrol yang paling relevan. Sediakan tutup atau batal. Saat ditutup, kembalikan fokus ke pemicu jika tersedia. |

### Keadaan tombol kustom

Mulai dari `brand` dan `on-brand` untuk tombol utama, `surface` dengan `outline` untuk tombol sekunder, serta teks `brand` di atas permukaan induk untuk tombol tersier. Gunakan satu aksi utama di setiap kelompok. Untuk kontrol bawaan, ikuti umpan balik platform dan periksa kontras dalam tema aktif.

| Keadaan | Perlakuan |
| --- | --- |
| Hover | Pada desktop pointer, campur 8% warna label ke isi tombol. Pada tombol teks gunakan lapisan tipis di permukaan induk. |
| Tekan | Naikkan campuran ke 14% untuk menunjukkan aksi sedang ditekan. Pertahankan ukuran ikon, label, dan area sentuh. |
| Fokus | Pertahankan gaya dasar dan tambahkan cincin `focus` sesuai token `border.focus`. Jaga jarak cincin dari tepi kontrol. |
| Nonaktif | Gunakan label `muted` di atas `surface`, dengan peran nonaktif dari platform. Jelaskan alasan bila pengguna perlu melakukan langkah lain terlebih dahulu. |
| Sibuk | Pertahankan lebar tombol, tampilkan indikator progres dan label tindakan yang sedang berjalan, misalnya “Memperbarui lokasi…”. Umumkan hasil ketika selesai. |

## Pola pengalaman

### Waktu, bahasa, dan tanggal

Gunakan Bahasa Indonesia dan kalimat singkat. Urutan salat adalah **Subuh, Zuhur, Asar, Magrib, Isya**. Tulis jam jadwal dalam format 24 jam `HH:mm` dan hitung mundur visual dalam `HH:mm:ss`. Bacaan durasi menyebut satuan, misalnya “2 jam 14 menit menuju Asar”. Tampilkan “Kementerian Agama Republik Indonesia” untuk jadwal SIHAT dan “Perkiraan” untuk hitungan lokal. Jika sumber Subuh besok berbeda, beri label tersendiri pada daftar hari ini.

Gunakan zona waktu lokasi untuk jam dan tanggal ketika tersedia, serta zona perangkat saat zona lokasi belum diketahui. Ketika yang berikutnya jatuh pada hari berikutnya, tulis “Subuh besok pukul 04:39”. Pertahankan tanggal dan daftar hari ini sampai hari berganti menurut zona jadwal. Setelah tengah malam, bangun ulang daftar dan sorotan. Saat waktu tiba, lanjutkan ke salat berikutnya tanpa hitung mundur negatif. Pada simulasi halaman pengenalan, tampilkan jam berjalan dalam `HH:mm:ss` dan hitung mundur yang turun per detik; umumkan pergantian salat berikutnya secara sopan, bukan setiap detik.

### Status lokasi, jadwal, dan izin

| Kondisi | Tampilan | Tindakan |
| --- | --- | --- |
| Izin lokasi belum diminta | “Izinkan akses lokasi untuk melihat jadwal salat di sekitar perangkat ini.” | Jalankan dialog izin sistem dari tindakan yang relevan. |
| Mencari lokasi atau nama kota | “Mencari lokasi…” saat koordinat belum tersedia. “Mencari kota…” saat nama belum tersedia. | Tampilkan jadwal jika koordinat sudah memadai untuk menghitung. |
| Gagal memperbarui dengan jadwal terakhir | Nama lokasi diikuti “(terakhir)” serta pesan ringkas bahwa tampilan memakai lokasi terakhir. | Tawarkan “Perbarui lokasi”. |
| Lokasi gagal dan belum ada jadwal | “Lokasi belum tersedia.” Berikan petunjuk sesuai perangkat. | Tawarkan “Perbarui lokasi”. |
| Izin lokasi ditolak atau dibatasi | “Lokasi nonaktif.” Jelaskan bahwa izin dibutuhkan untuk menghitung jadwal. | Arahkan ke pengaturan izin yang sesuai platform bila dapat diubah. |
| Data belum cukup untuk menghitung | “Jadwal belum dapat dihitung untuk lokasi ini.” | Sediakan langkah yang relevan, seperti memperbarui lokasi. |
| Notifikasi dimatikan di aplikasi | Kontrol notifikasi menyatakan “Nonaktif”. Jadwal tetap dapat dibaca. | Tawarkan “Aktifkan notifikasi”. |
| Izin notifikasi ditolak oleh sistem | “Notifikasi dinonaktifkan di pengaturan sistem.” | Tawarkan “Buka pengaturan notifikasi”. |

### Notifikasi salat

Beri judul dengan nama salat, seperti “Pengingat Asar”, lalu tulis konteks waktu, seperti “15:10 • Asar • Perkiraan” atau “15:10 • Asar • Kementerian Agama Republik Indonesia”. Gunakan kanal notifikasi sistem dan hormati preferensi pengguna. Pertahankan akses ke jadwal ketika izin ditolak atau notifikasi dibisukan. Saat notifikasi memberi jalan ke aplikasi, arahkan pengguna ke jadwal.

## Panduan platform

| Target | Pemetaan desain dan implementasi |
| --- | --- |
| Tauri 2 di Mac | Gunakan token hasil generator untuk panel React dan gambar native AppKit. Render SF Symbols dari sistem dengan warna teks saat ini. Badge memakai angka tabular dan nama aksi untuk VoiceOver. |
| Tauri 2 di Windows | Sediakan ikon Lucide yang setara dan status lewat tooltip tray. Validasi pada Windows sebelum rilis. |
| iOS dan iPadOS | Gunakan gaya teks yang mengikuti Dynamic Type, area aman, kontrol sistem, dan target sentuh minimal 44 × 44 pt menurut standar Washol. Beri jalur kembali standar dan uji dengan VoiceOver serta orientasi berbeda. |
| Android | Gunakan skala font sistem, inset bilah sistem, kontrol Material yang setara, dan target sentuh minimal 48 × 48 dp. Pertahankan aksi Kembali sistem dan uji urutan baca dengan TalkBack. |
| HTML dokumentasi | Terapkan token lewat properti kustom CSS setempat dengan tema sistem, ukuran teks relatif, heading berurutan, navigasi keyboard, dan tampilan reflow. |


### Panel Tauri

Sejak versi 1.5.0, ganti pasangan simbol dan judul teks dengan satu gambar logo di dalam `h1` dengan `alt="Washol"`. Ikuti tema sistem. Tampilkan hanya centang di kolom status waktu yang lewat. Sediakan keterangan “Waktu sudah lewat” saat penunjuk berada di atas centang dan untuk pembaca layar. Centang menandai waktu, tanpa menyatakan bahwa pengguna sudah salat.

Arsip sebelum perubahan logo memperlihatkan jadwal pada Mac dengan jam simulasi dan pilihan kota manual untuk [tema terang](contoh/terang.png), [tema gelap](contoh/gelap.png), [setelah Isya](contoh/malam.png), dan [indikator menu bar](contoh/indikator.png).

Tombol minus, Escape dan ⌘M menyembunyikan panel. Klik ikon untuk membukanya kembali. Dialog lokasi menerima fokus di pencarian. Escape menutup dialog dahulu lalu fokus kembali ke nama kota. Aksi lokasi meminta izin hanya atas permintaan. Tampilkan “Lokasi otomatis” atau “Pilihan manual” di bawah nama kota. Jelaskan interval pembaruan dan cara berhenti sebelum pengguna mengaktifkan lokasi otomatis. Pertahankan jadwal terakhir jika pencarian gagal.

Di Mac, tombol roda gigi membuka [dialog Pengaturan](contoh/pengaturan.png). Sakelar “Buka saat masuk ke Mac” mengikuti status Item Masuk di macOS. Jika perlu persetujuan, tampilkan tindakan “Buka Item Masuk”. Escape menutup dialog dan mengembalikan fokus ke roda gigi.

Gunakan tombol lonceng sebagai sakelar. Jika izin diblokir, pertahankan jadwal dan sediakan tombol menuju Pengaturan Sistem. Umumkan pergantian salat dan status izin sekali. Saat teks diperbesar dengan ⌘+ atau ⌘− hingga 200%, susun ulang daftar dan aksi, izinkan panel bergulir dan jaga durasi tetap dalam satu baris. ⌘0 mengembalikan ukuran awal.

## Aksesibilitas

- Terapkan kontras minimal 4,5:1 untuk teks biasa dan 3:1 untuk teks besar sesuai definisi WCAG, ikon informatif, dan batas kontrol yang esensial. Uji kedua tema serta pengaturan kontras tinggi. [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [Apple HIG — Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
- Pastikan urutan fokus mengikuti tampilan. Uji Tab, Shift+Tab, Enter, Space, dan Escape pada permukaan yang sesuai. Fokus harus terlihat dan tetap dapat dijangkau ketika navigasi, dialog, atau bilah tetap menutupi sebagian layar.
- Uji reflow dan pembesaran teks hingga 200%. Gunakan ukuran intrinsik yang dapat tumbuh. Siapkan pengujian nama kota yang panjang, tanggal penuh, serta terjemahan label yang lebih lebar.
- Gunakan target minimum Washol 28 × 28 pt untuk kontrol kustom desktop Apple dengan pointer saat geometri produk dapat diatur. Gunakan 44 × 44 pt di iOS dan 48 × 48 dp di Android untuk area sentuh serta sediakan jarak sekitar 8 unit antarkontrol. Pada dokumentasi web, terapkan setidaknya 24 × 24 CSS px untuk kontrol non-inline dan utamakan 44 × 44 CSS px untuk aksi utama. [Apple HIG — Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility), [Android Developers — Accessibility](https://developer.android.com/guide/topics/ui/accessibility/apps), [WCAG 2.2](https://www.w3.org/TR/WCAG22/#target-size-minimum)
- Uji jadwal dengan VoiceOver, TalkBack, atau Narrator sesuai platform. Sertakan nama, nilai, dan peran; sembunyikan hiasan yang menduplikasi label. Sediakan durasi terkini saat dibaca, dan umumkan secara sopan saat salat berikutnya atau status izin berubah. Hindari mengumumkan setiap detik.
- Uji pengaturan Reduce Motion dan pengoperasian tanpa hover atau gestur khusus, termasuk membuka panel, membaca jadwal, memperbarui lokasi, dan mengelola notifikasi.

## Pemeliharaan

### Sinkronisasi Tauri sejak 1.1.0

Tabel warna, tipografi desktop, dan ukuran di dokumen ini menjadi sumber token. Pertahankan nama dan format nilai tabel. Jalankan `npm run design` dari direktori utama proyek untuk menghasilkan [tema CSS](../../src/tokens.css), [konstanta AppKit](../../src-tauri/src/tokens.h), dan [pratinjau](preview.html). Jangan menyunting berkas hasil generator secara manual. Perintah `npm run design:check` memeriksa hasil, referensi CSS, dan kontras. Pemeriksaan yang sama berjalan sebelum build.

Ukuran teks dan tinggi baris desktop dipetakan ke rem dan rasio. Ukuran geometris memakai piksel logis pada WebView dan pt di AppKit. Konsumen versi 1.0 tetap dapat memakai token sebelumnya.

### Alur perubahan

1. Periksa komponen dan token yang sudah ada. Gunakan ulang bila maknanya sama. Tempatkan spesialisasi platform pada lapisan pemetaan atau catatan khusus platform.
2. Saat menambah pola, tulis tujuan, anatomi, varian, state, aturan isi, serta perilaku fokus dan pembaca layar. Ukur kontras pasangan warna yang dipakai. Simpan contoh tema terang dan gelap.
3. Perbarui dokumen ini dan [halaman HTML](preview.html) dalam perubahan yang sama. Dari root repositori, jalankan `python3 design-system/washol/build-preview.py` untuk memperbarui HTML dan `python3 design-system/washol/build-preview.py --check` untuk memeriksa kesesuaiannya. Dari direktori lain, gunakan path yang sesuai untuk menjalankan skrip.
4. Mintakan tinjauan desain dan implementasi, lalu verifikasi pada platform sasaran yang benar-benar berubah. Catat pola target yang masih menunggu implementasi atau pengujian perangkat.
5. Kelola versi dengan patch untuk perbaikan dokumen, minor untuk penambahan kompatibel, serta major untuk perubahan kontrak token atau perilaku. Catat panduan migrasi ketika token atau komponen diganti.

### Kriteria penerimaan

| Given | When | Then |
| --- | --- | --- |
| Panel dan halaman unduhan memakai font sistem berbeda. | Keduanya menampilkan logo. | Bentuk huruf, jarak, dan rasio sama. Setiap logo informatif memiliki satu nama aksesibel “Washol”. |
| Latar logo terang atau gelap. | Tema panel berganti atau halaman dibuka pada lebar 320 px. | Logo hijau di bidang terang dan putih di bidang gelap tetap utuh tanpa menutupi kontrol. |
| Satu salinan logo berubah sendiri. | Pemeriksaan desain berjalan. | Pemeriksaan gagal hingga salinan dibuat ulang dari sumber. |
| Jadwal hari ini tersedia. | Salat berikutnya berubah atau hari berganti. | Nama, sorotan, tanggal, dan hitung mundur konsisten dengan zona jadwal. |
| Baris salat disorot. | Waktu salat tiba. | Nama dan jam berubah dari semibold ke reguler, centang muncul, dan sorotan berpindah jika masih ada jadwal hari ini. |
| Isya sudah lewat. | Panel dibuka sebelum tengah malam. | Kelima baris bercentang dan kartu menunjukkan Subuh besok. |
| Aplikasi pernah memperoleh lokasi. | Pembaruan lokasi gagal. | Jika lokasi terakhir masih valid, jadwal tampil dengan label “(terakhir)” dan aksi pemulihan. |
| Izin notifikasi ditolak. | Pengguna membuka pengaturan Washol. | Status izin dan aksi pemulihan terbaca, serta jadwal yang tersedia dapat digunakan. |
| Tema gelap aktif, teks diperbesar, atau navigasi keyboard dipakai. | Pengguna membaca jadwal dan mengoperasikan kontrol utama. | Isi penting terbaca, fokus terlihat, dan aksi dapat diselesaikan. |
| Tauri di Mac memakai tema terang atau gelap. | Panel dibuka dan ditutup. | Badge hijau tetap terlihat, angka stabil dan sudut panel mengikuti token. |
| Token diubah tanpa regenerasi. | Build Tauri dimulai. | Pemeriksaan gagal dan menunjuk berkas yang perlu diperbarui. |
| Simulasi jadwal contoh terbuka. | Pengguna menggeser jam atau membiarkan detik berjalan. | Jam dan hitung mundur memakai `HH:mm:ss`, salat berikutnya diperbarui, dan fokus keyboard tetap terlihat. |
| Kota dengan nama panjang dipilih pada lebar 320 CSS px. | Pengguna melihat kontrol contoh jadwal. | Kontrol tetap di dalam kartu tanpa gulir horizontal; nama utuh tersedia lewat `title` saat terpotong elipsis. |
| Komponen atau token diperbarui. | Dokumentasi dipublikasikan atau ditinjau. | Markdown dan HTML memakai aturan serta nilai yang sama. |

### Acuan repositori

- [Panduan produk dan build macOS](../../README.md)
- [Lokasi dan notifikasi macOS](../../src-tauri/src/mac.m)
- [Panel AppKit](../../src-tauri/src/panel.m)
- [Perhitungan jadwal salat](../../src-tauri/src/schedule.rs)
- [Aset Fajar v2](../../assets/Fajar-v2/)
- [Panel dan pengembangan Tauri](../../docs/pengembangan.md)
