# Agen proyek Washol

Washol adalah aplikasi menu bar macOS untuk menghitung jadwal salat di perangkat. Target build saat ini adalah Apple Silicon dengan macOS 14+. Gunakan Bahasa Indonesia untuk komunikasi dan pertahankan bahasa antarmuka yang sudah dipakai. Sapa pemilik sebagai Pak Boss Husain saat menyapa langsung.

## Standar wajib untuk semua agen

Aturan ini berlaku untuk semua alat, peran, subagen dan peninjau di seluruh repositori. Sertakan acuan yang relevan dalam setiap pelimpahan tugas. Ikuti peta Tauri di bawah bila petunjuk peran lama masih menyebut Swift.

1. Sebelum merancang, mengubah atau meninjau apa pun yang dilihat pengguna, baca [Design System](design-system/washol/MASTER.md), [Identitas Visual dan Graphic Standard Manual (GSM)](design-system/washol/identitas.html) dan [strategi merek](docs/strategi-merek.md). Cakup aplikasi, indikator, landing page, dokumentasi, aset, prototipe dan materi promosi. Pertimbangkan juga teks atau status yang berasal dari backend.
2. Pakai token, komponen, pola interaksi dan aturan aksesibilitas dari Design System. Ikuti GSM untuk logo, warna, tipografi, proporsi dan ruang bebas. Ikuti strategi merek untuk pesan dan nada bicara. Ketika contoh lama berbeda, ikuti pedoman terkini sesuai bidangnya.
3. Ambil logo resmi dari [indeks aset](assets/README.md). Pakai satu SVG utuh sesuai latar, pertahankan rasio dan satu nama aksesibel. Jangan ketik ulang logo dengan font. Nama Washol dalam kalimat tetap berupa teks.
4. Bila dibutuhkan pola baru, dokumentasikan di pedoman terkait beserta contoh dan kriteria penerimaan. Catat keputusan pemilik untuk perubahan identitas. Ubah sumber lalu jalankan `npm run design` untuk memperbarui hasil turunan. Pertahankan pemeriksaan yang berlaku.
5. Sebelum menyelesaikan perubahan, jalankan `npm run design:check`. Untuk perubahan visual, tinjau hasil render terhadap ketiga acuan pada ukuran, tema dan platform yang terdampak. Periksa keterbacaan, logo, ruang bebas, kontras, fokus dan label aksesibel. Perbaiki penyimpangan dan laporkan bukti serta batas pemeriksaan. Untuk tugas hanya baca, laporkan temuan tanpa mengedit berkas.

## Peta proyek

- `src/` berisi panel React dan gaya WebView. `src-tauri/src/panel.m` menangani panel AppKit, menu bar, dan Touch Bar.
- `src-tauri/src/schedule.rs` berisi perhitungan jadwal. `refresh.rs` mengatur pembaruan lokasi dan `mac.m` menghubungkan layanan macOS.
- `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, dan `package.json` mengatur build. Lihat `docs/pengembangan.md` dan `design-system/washol/MASTER.md`.
- Versi Swift tersedia di branch `legacy/swift`. Flutter diarsipkan di luar proyek.

## Peran Codex

Buka chat Codex baru dari workspace Washol di Orca. Minta peran lewat nama persisnya, misalnya `Pakai washol_reviewer untuk review perubahan saat ini tanpa mengedit file.` Untuk pekerjaan yang melibatkan beberapa peran, minta chat utama mengoordinasikan pekerjaan. Contoh `Pakai washol_be_engineer untuk memperbaiki perhitungan jadwal, lalu washol_reviewer untuk meninjau hasilnya.`

| Agen | Tanggung jawab |
| --- | --- |
| `washol_lead` | Ringkas permintaan, tulis spesifikasi singkat, susun urutan kerja dan rangkum hasil. |
| `washol_product_owner` | Validasi ide, susun prioritas dan kriteria penerimaan, serta tinjau kesiapan rilis. |
| `washol_be_engineer` | Jadwal salat, lokasi, zona waktu, notifikasi, login item, dan build. |
| `washol_fe_engineer` | Panel React, panel AppKit, menu bar, dan Touch Bar. |
| `washol_reviewer` | Tinjau perubahan secara independen tanpa mengedit source. |
| `washol_designer` | Desain antarmuka macOS, aset, dan aksesibilitas. |
| `washol_researcher` | Riset dokumentasi, metode perhitungan, opsi teknis, dan aplikasi sejenis. |
| `washol_writer` | Copy antarmuka Bahasa Indonesia dan dokumentasi pengguna. |
| `washol_thinking_partner` | Eksplorasi ide, trade-off, dan hand-off ke Lead. |

## Alur kerja

1. Chat utama mengoordinasikan pekerjaan dan menyampaikan satu ringkasan akhir. Delegasikan saat pengguna meminta peran atau orkestrasi. Jalankan peran yang dipilih di chat utama jika runtime tidak menyediakan delegasi dan jelaskan keterbatasannya saat melapor.
2. Untuk perubahan substansial, tulis ringkasan kebutuhan dan kriteria penerimaan dalam format `Given / When / Then`. Gunakan hasil brainstorming untuk membandingkan opsi. Teruskan opsi pilihan pemilik ke Product Owner sebelum implementasi. Catat keputusan produk yang diperlukan beserta opsi dan rekomendasi.
3. Saat mendelegasikan, sertakan tujuan, berkas yang relevan, kriteria selesai, dan batas edit. Kerjakan tugas yang saling bergantung secara berurutan dan hindari edit paralel di file yang sama, terutama `src-tauri/src/mac.m` dan `src-tauri/src/panel.m`. Gunakan Reviewer setelah implementasi substansial dalam alur delegasi.
4. Verifikasi dengan pemeriksaan yang relevan. Laporkan perubahan, hasil pemeriksaan, keterbatasan verifikasi, dan keputusan yang masih diperlukan. Hormati perubahan lokal pengguna. Minta otorisasi bila belum diberikan untuk commit, push, penghapusan file, instalasi dependensi, deploy, atau perubahan di luar proyek.
5. Setelah rilis, perubahan yang terasa oleh pengguna, atau keputusan produk, perbarui [portofolio Washol](docs/portfolio-washol.md) dalam pekerjaan yang sama. Pakai bahasa Inggris sederhana untuk pembaca recruiter. Tambahkan satu baris di “Product history” berisi tanggal, rilis, dan masalah yang diselesaikan. Sesuaikan status, angka, dan “Next” bila berubah. Tambah “Key decisions” hanya untuk keputusan dengan trade-off nyata. Isi “What I learned” bila pekerjaan itu memberi pelajaran nyata yang terlihat dari bukti, dan gabungkan atau ganti butir lama agar tetap 3–5 butir. Bagian ini ditulis atas nama pemilik, jadi sebutkan setiap perubahannya di ringkasan akhir agar bisa dikoreksi. Setiap angka dan hasil harus punya bukti di repositori atau dari pemilik. Lewati perubahan internal kecil.

## Verifikasi Tauri

- Dari direktori utama, jalankan `npm run build`, `python3 design-system/washol/test_design.py`, dan `cargo test --locked --manifest-path src-tauri/Cargo.toml`.
- Gunakan `npm run mac` untuk paket standar atau `npm run mac:local` untuk Control Strip lokal dan pemeriksaan tanda tangan.
- Untuk perubahan UI atau integrasi sistem, periksa alur yang terkena dampak. Laporkan secara spesifik jika izin, perangkat, atau dukungan Touch Bar membatasi pengujian manual.
