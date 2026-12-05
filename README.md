# Sistem IoT Terintegrasi untuk Inferensi Sensor Gas — Kelas 5A (Edge)

Repositori penugasan kolaboratif Mata Kuliah **Teknologi IoT** (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS).

## 1. Identitas Kelompok dan Pembagian Kerja
- **Kelas:** 5A (Edge, Embedded Rust, TinyML)
- **Nomor Kelompok:** [ISI NOMOR KELOMPOK]
- **Tugas Pemodelan:** [BELUM DITENTUKAN — P1 / P2 / P3]
- **Jalur Firmware Rust:** Jalur A (`no_std` dengan `esp-hal`)
- **Anggota & Pembagian Kerja:**
  - [ISI NAMA & NRP] — [ISI PERAN SEBENARNYA]

## 2. Perintah Build dan Kompilasi
### Firmware ESP32-S3 (Jalur A — `esp-hal`)
```powershell
cd firmware
cargo +esp build --release
espflash flash --partition-table partisi.csv --monitor target/xtensa-esp32s3-none-elf/release/iot5-edge
```

### Laporan LaTeX
> Status: Belum dijalankan (`pdflatex` dan `bibtex` belum terpasang di lingkungan saat ini).
```powershell
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
bibtex laporan
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
```

## 3. Daftar Versi Alat dan Perangkat Keras
- **Papan:** ESP32-S3 (revisi v0.2, kristal 40 MHz, Flash 16 MB — hasil `espflash board-info`)
- **Datasheet papan:** [PERLU VERIFIKASI — unduh datasheet resmi modul dan catat nomor revisi + tanggal unduh]
- **Rust (`+esp`):** `rustc 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)`
- **espflash:** `4.5.0`
- **Python:** `3.12.10`
- **gnuplot:** `6.0 patchlevel 4`
- **Distribusi TeX:** Belum terpasang

## 4. Peta Berkas Keluaran ke Angka di Laporan
*(Akan diisi seiring penyelesaian M1–M8.)*

## 5. Daftar Butir yang Belum Selesai (Status Terbuka)
- Penetapan tugas pemodelan (P1/P2/P3), `{tenant}`, `{device_id}`, dan pasangan kelompok Kelas 5C oleh dosen.
- Pembekuan kontrak MQTT & OTA v1.0 bersama Kelas 5C (M2).
- Pemasangan distribusi TeX (`pdflatex`/`bibtex`) untuk kompilasi laporan.
- Pelatihan model, kuantisasi, inferensi vektor acuan, MQTT, OTA, mode *replay*, dan mode *live*.

## 6. Daftar Pernyataan `[PERLU VERIFIKASI]`
- Nomor revisi dan tanggal unduh *datasheet* resmi papan ESP32-S3 yang digunakan.

## 7. Pernyataan Kredensial
Arsip dan repositori ini tidak memuat kredensial, kata sandi, token, maupun kunci privat. Seluruh nilai rahasia ditempatkan pada berkas lokal yang diabaikan oleh `.gitignore`.
