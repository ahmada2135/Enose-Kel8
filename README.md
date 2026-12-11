# Sistem IoT Terintegrasi untuk Inferensi Sensor Gas — Kelas 5A (Edge)

Repositori penugasan kolaboratif Mata Kuliah **Teknologi IoT** (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS).

## 1. Identitas Kelompok dan Pembagian Kerja
- **Kelas:** 5A (Edge, Embedded Rust, TinyML)
- **Nomor Kelompok:** 2
- **Tugas Pemodelan:** P2 — Dataset D2 (*Gas Sensor Array Drift Dataset at Different Concentrations*, klasifikasi 6 gas, 128 fitur, 10 batch)
- **Mode Operasi:** `replay` (cuplikan Dataset D2 di ESP32-S3; mode `live` tidak dijalankan karena tidak menggunakan sensor gas & ADC eksternal)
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
- Konfirmasi pasangan kelompok Kelas 5C, alamat broker MQTT, `{tenant}`, dan `{device_id}` untuk pengesahan final Kontrak v1.0 (M2).
- Pemasangan distribusi TeX (`pdflatex`/`bibtex`) untuk kompilasi laporan LaTeX.
- Pelatihan model D2 (`manifes_uji.json`, Leave-One-Batch-Out arah maju) — M3.
- Ekspor bobot ke `firmware/src/model.rs`, uji ≥100 vektor acuan & waktu inferensi di ESP32-S3 — M4.
- Klien MQTT, mode `replay`, klien OTA (10 keadaan + *rollback*) — M5 & M6.
- **Mode `live` (tidak dijalankan):** penugasan tidak menggunakan perangkat keras sensor gas & ADC eksternal; keterbatasan ini dicatat eksplisit pada laporan akhir.

## 6. Daftar Pernyataan `[PERLU VERIFIKASI]`
- Nomor revisi dan tanggal unduh *datasheet* resmi papan ESP32-S3 yang digunakan.

## 7. Pernyataan Kredensial
Arsip dan repositori ini tidak memuat kredensial, kata sandi, token, maupun kunci privat. Seluruh nilai rahasia ditempatkan pada berkas lokal yang diabaikan oleh `.gitignore`.
