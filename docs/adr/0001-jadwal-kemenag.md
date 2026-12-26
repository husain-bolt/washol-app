# Pilih jadwal berdasarkan wilayah dan tanggal setempat

Washol memakai lima waktu dari SIHAT Kementerian Agama Republik Indonesia tanpa koreksi tambahan bila wilayah dan tanggal cocok. Lokasi otomatis yang jelas mengikuti wilayah yang sama dengan pilihan manual. Bila data tidak tersedia, tidak lengkap, atau wilayah ambigu, panel dan pengingat memakai label “Perkiraan” untuk hasil perhitungan lokal.

## Alasan

[Audit jadwal](../audit-jadwal.md) menemukan selisih yang berubah antarhari. Koreksi jumlah menit tetap tidak menjamin kecocokan dengan jadwal yang diterbitkan.

## Pengemasan dan lokasi

Pengembang menyinkronkan data bulanan sebelum membangun aplikasi. Selama akses API belum disetujui, pengujian memakai contoh terpisah dan aplikasi memakai perkiraan. Dengan cara ini jadwal dapat dibaca offline dan token tetap di lingkungan pengembang. Pembaruan data memerlukan build baru.

Pilihan awal dan pilihan manual lama “Jakarta” dengan titik acuan yang sesuai merujuk ke Kota Administrasi Jakarta Pusat. Lokasi otomatis yang hanya menyebut Jakarta tetap ambigu.

## Kriteria penerimaan

| Given | When | Then |
| --- | --- | --- |
| Jadwal SIHAT sah untuk satu wilayah dan tanggal | Panel, hitung mundur dan pengingat memakai tanggal itu | Kelima waktu cocok sampai menit dan sumber dicantumkan. |
| Lokasi otomatis menyebut Kota Bandung secara jelas | Dibandingkan dengan pilihan manual Bandung | Nama wilayah dan waktu sama. Kabupaten Bandung tetap terpisah. |
| Wilayah tidak jelas atau satu waktu hilang | Jadwal dibutuhkan | Kelima waktu hari itu memakai perkiraan dan label yang sesuai, tanpa mencampur dua sumber. |
| Pilihan lama Jakarta dengan koordinat dan zona bawaan | Pengaturan dimuat | Nama lengkap Kota Administrasi Jakarta Pusat tampil. Wilayah DKI lainnya tetap terpisah. |
| Hari ini dan besok memakai sumber berbeda | Isya berlalu | Daftar mengikuti sumber hari ini, hitung mundur dan pengingat Subuh mengikuti sumber besok. |
