# Laporan Akhir Teknologi IoT — Kelas 5A, Kelompok 8

**Judul:** Implementasi TinyML Berbasis Embedded Rust pada ESP32-S3 untuk Klasifikasi Gas dan Evaluasi Sensor Drift

Naskah utama: `laporan.tex`. PDF hasil kompilasi: `laporan.pdf`. Format IEEEtran journal, A4, 10 pt, dua kolom.

## Kompilasi ulang

Ekstrak seluruh ZIP agar struktur direktori tetap utuh. Gunakan TeX Live atau MiKTeX dengan paket IEEEtran, PGF/TikZ, AMS, fontenc, graphicx, booktabs, tabularx, array, xcolor/colortbl, cite, hyperref, url, dan font Times. Jalankan di direktori berisi laporan.tex:

```sh
python tools/bangkit_tabel.py
pdflatex -no-shell-escape -halt-on-error -interaction=nonstopmode laporan.tex
bibtex laporan
pdflatex -no-shell-escape -halt-on-error -interaction=nonstopmode laporan.tex
pdflatex -no-shell-escape -halt-on-error -interaction=nonstopmode laporan.tex
```

Tabel dan makro numerik sudah tersedia, sehingga langkah Python opsional jika bukti tidak berubah. Pemanggilan skrip memvalidasi checksum manifes uji dan membaca JSON hasil. Diagram arsitektur, pembagian temporal, alur pelatihan, inferensi, partisi flash dan FSM OTA ditulis dalam TikZ di dalam naskah.

## Aset

- `gbr/`: empat grafik PDF asli dari repositori dan ilustrasi referensi resmi papan. Grafik sudah tersedia, tidak perlu gnuplot untuk kompilasi.
- `dat/` dan `gnuplot/`: sumber data olahan dan skrip grafik repositori. Untuk merender ulang, gunakan gnuplot dengan pdfcairo dan font Arial, dari direktori ini: `gnuplot gnuplot/skor_per_lipatan.gp`, `gnuplot gnuplot/skor_jarak_batch.gp`, `gnuplot gnuplot/waktu_inferensi_cdf.gp`, `gnuplot gnuplot/ota_timeline.gp`.
- `bukti/`: salinan tekstual bukti hasil, kartu dataset, dan kontrak. Tautan dalam PDF menunjuk commit tetap repositori: https://github.com/ahmada2135/Enose-Kel8/tree/7b1ebf2f02bd7e2c3373797d45969524d18b3f65 . Salinan teks melalui konektor dapat memiliki perbedaan akhir baris; manifes telah diverifikasi terhadap SHA-256 yang dicatat repositori. Dataset mentah tidak didistribusikan ulang dalam paket ini.
- `referensi.bib` dan `laporan.bbl`: pustaka dan keluaran BibTeX.
- `IEEEtran.cls` dan `IEEEtran.bst`: kelas/style IEEEtran dengan pemberitahuan lisensi asli di berkas; disertakan untuk kompilasi yang konsisten.

Ilustrasi papan: Espressif Systems, ESP32-S3-DevKitC-1 v1.1, sumber resmi [user guide](https://documentation.espressif.com/esp-dev-kits/en/latest/esp32s3/esp32-s3-devkitc-1/user_guide_v1.1.html) dan [berkas gambar](https://github.com/espressif/esp-dev-kits/blob/a9e289927c5e8ebdf6fa2a7c729dc743643a28a3/docs/_static/esp32-s3-devkitc-1/esp32-s3-devkitc-1-v1.1-isometric.png). Ini adalah ilustrasi referensi perangkat sekeluarga, bukan foto dokumentasi unit kelompok.

Naskah ini disusun dari kode dan bukti pada snapshot tersebut, bukan pelaksanaan ulang eksperimen sensor atau pengujian fisik baru.

## Verifikasi akhir

- Angka Macro-F1, balanced accuracy, akurasi gabungan dihitung ulang dari matriks kerancuan 6 kelas; hasil cocok dengan JSON. Perbandingan dua pelatihan mencakup seluruh bagian CV, holdout gabungan dan per batch. Nilai per batch menggunakan JSON dan CSV langsung, bukan angka rekap lama di baris T-MOD-02.
- Sebanyak 100 baris CSV acuan papan dan 1.000 baris CSV latensi dihitung ulang. Data hasil memenuhi ringkasan yang dicantumkan.
- Bukti I2 menyertakan log ringkasan/sampel aktual, bukan rekaman mentah lengkap seluruh paket. Baris permanen database dan keluaran otomatis I5 berada di sisi 5C.
- Berkas kode terkait, Cargo.lock, partisi.csv, checksum dataset dan metadata build dilampirkan di bukti/ sebagai salinan sumber rujukan, bukan pengganti checkout lengkap untuk menjalankan firmware. Untuk membangun proyek IoT lengkap, gunakan snapshot repositori yang tercantum di atas.
- Panduan mata kuliah digunakan sebagai acuan lingkup dan kriteria teknis; halaman **Pernyataan Integritas** (5 butir wajib Bagian 17.5 panduan beserta kolom tanda tangan anggota) telah ditambahkan pada halaman akhir laporan.
