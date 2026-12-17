# Sistem IoT Terintegrasi untuk Inferensi Sensor Gas — Kelas 5A (Edge)

Repositori penugasan kolaboratif Mata Kuliah **Teknologi IoT** (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS).

## 1. Identitas Kelompok dan Pembagian Kerja
- **Kelas:** 5A (Edge, Embedded Rust, TinyML)
- **Nomor Kelompok:** 8
- **Tugas Pemodelan:** P2 — Dataset D2 (*Gas Sensor Array Drift Dataset at Different Concentrations*, klasifikasi 6 gas, 128 fitur, 10 batch). *(Arsip D1 dan D3 beserta skrip inspeksinya telah dibersihkan setelah pembagian tugas P2 agar repositori ringkas; hanya D2 yang dipertahankan.)*
- **Mode Operasi:** `replay` (cuplikan Dataset D2 di ESP32-S3; mode `live` tidak dijalankan karena tidak menggunakan sensor gas & ADC eksternal)
- **Jalur Firmware Rust:** Jalur A (`no_std` dengan `esp-hal`; `msg_id` menyertakan `boot_id` acak 32-bit perangkat keras serta penerima kampanye OTA langsung via MQTT `ota/offer` & `ota/chunk` ke partisi SPI Flash A/B)
- **Anggota & Pembagian Kerja:**
  - **Khusnul Khuluq Ahmada** (NRP `2042241001`) — Penyiapan & inspeksi data UCI (M1), pembekuan manifes & pelatihan/validasi model Python anti-kebocoran (M3), kuantisasi & ekspor bobot ke Rust (M4), serta dokumentasi laporan LaTeX & gnuplot.
  - **Galen Zahid Wajendra** (NRP `2042241044`) — Perancangan kontrak MQTT/OTA v1.0 & penerbit tiruan (M2), firmware Embedded Rust Jalur A (`esp-hal`, inferensi papan, Wi-Fi/MQTT, partisi SPI Flash A/B OTA, mode `replay`) (M4–M6), serta pengujian perangkat & integrasi 5C.

## 2. Perintah Build dan Kompilasi
### Firmware ESP32-S3 (Jalur A — `esp-hal` + `esp-radio` + `embassy`)
1. Untuk mengaktifkan koneksi Wi-Fi + MQTT nyata ke broker Kelas 5C (mendukung **EMQX port `8883` dengan TLS 1.3 + SNI + auth** maupun port `1883` TCP non-TLS), salin `.env.contoh` menjadi `.env` (diabaikan `.gitignore`) lalu isi `WIFI_SSID`, `WIFI_PASSWORD`, `MQTT_BROKER_HOST` (domain EMQX `*.emqxsl.com` atau IPv4), `MQTT_BROKER_PORT` (`8883` otomatis mengaktifkan TLS 1.3), `MQTT_USERNAME`, `MQTT_PASSWORD`, `MQTT_TENANT`, dan `MQTT_DEVICE_ID`.
2. Build dan *flash*:
```powershell
cd firmware
cargo +esp build --release
espflash flash --partition-table partisi.csv --monitor target/xtensa-esp32s3-none-elf/release/iot5-edge
```

### Laporan LaTeX (MiKTeX 25.12 — Terverifikasi 0 Error, 0 Undefined Citation/Ref)
```powershell
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
bibtex laporan
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
```

### Audit & Pengemasan Arsip Penyerahan (Lampiran F.1–F.3)
```powershell
.\.venv\Scripts\python.exe tools/kemas_arsip.py --milestone 8
```

## 3. Daftar Versi Alat dan Perangkat Keras
- **Papan:** ESP32-S3 (revisi v0.2, kristal 40 MHz, Flash 16 MB — hasil `espflash board-info`)
- **Datasheet papan:** *ESP32-S3 Series Datasheet*, Version 2.2 (Espressif Systems, diakses 2026-12-11, `https://www.espressif.com/documentation/esp32-s3_datasheet_en.pdf`) — CPU Xtensa LX7 240 MHz, SRAM internal 512 KB.
- **Rust (`+esp`):** `rustc 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)`
- **Crate Firmware Utama:** `esp-hal 1.2.3`, `esp-radio 1.0.0-beta.1`, `esp-rtos 0.4.0`, `esp-alloc 0.11.0`, `embassy-executor 0.10.0`, `embassy-net 0.9.1` (DHCP+DNS+TCP), `embedded-tls 0.19.0` (TLS 1.3 + SNI), `esp-storage 0.10.0`, `esp-bootloader-esp-idf 0.6.0`, `sha2 0.10.9`, `libm 0.2.16` (lengkap di `firmware/Cargo.lock`).
- **espflash:** `4.5.0`
- **Python:** `3.12.10`
- **gnuplot:** `6.0 patchlevel 4`
- **Distribusi TeX:** MiKTeX 25.12 (`MiKTeX-pdfTeX 4.23`, `BibTeX 0.99e`)

## 4. Peta Berkas Keluaran ke Angka di Laporan
| Tabel / Gambar / Angka di Laporan | Berkas Sumber Data | Skrip Pembangkit |
|---|---|---|
| Seluruh angka makro (`dok/nilai.tex`) | `hasil/metrik_P2.json`, `hasil/kuantisasi_simulasi.json`, `hasil/ringkasan_m4.json`, `hasil/ringkasan_m5_m6.json` | `tools/bangkit_nilai_5a.py` |
| Tabel 1 (`tabel_per_lipatan.tex`) & Gambar 1 (`skor_per_lipatan.pdf`) | `hasil/skor_per_lipatan.csv`, `dok/dat/skor_per_lipatan.dat` | `src/latih.py`, `dok/gnuplot/skor_per_lipatan.gp` |
| Gambar 2 (`skor_jarak_batch.pdf`) | `hasil/skor_jarak_batch.csv`, `dok/dat/skor_jarak_batch.dat` | `src/latih.py`, `dok/gnuplot/skor_jarak_batch.gp` |
| Tabel 2 (`tabel_per_kelas.tex`) & Tabel 3 (`tabel_matriks_kerancuan.tex`) | `hasil/metrik_P2.json`, `hasil/matriks_kerancuan.csv` | `src/latih.py`, `tools/bangkit_nilai_5a.py` |
| Tabel 4 (Dampak Kuantisasi) | `hasil/kuantisasi_simulasi.json`, `hasil/uji_acuan_papan.csv`, `hasil/ringkasan_m4.json` | `tools/ekspor_bobot.py`, `tools/tangkap_uji_m4.py` |
| Gambar 3 (`waktu_inferensi_cdf.pdf`) | `hasil/waktu_inferensi.csv`, `dok/dat/waktu_inferensi_cdf.dat` | `tools/tangkap_uji_m4.py`, `dok/gnuplot/waktu_inferensi_cdf.gp` |
| Gambar 4 (`ota_timeline.pdf`) | `hasil/ota_status_T-OTA-01..07.log`, `dok/dat/ota_timeline.dat` | `tools/tangkap_uji_m5_m6.py`, `dok/gnuplot/ota_timeline.gp` |

## 5. Status Integrasi Kelas 5C & Butir Keterbatasan
- **Integrasi Ujung ke Ujung (LULUS — `2026-12-17`):** terintegrasi penuh dengan **Kelas 5C Kelompok 9** (Melodya Sembiring `2042241034`, Rizky Wahyu Putra `2042241049`, Rahma Aprillia Putri `2042241063`) melalui broker **EMQX Cloud Serverless** (`o0f86d1e.ala.asia-southeast1.emqxsl.com:8883`, TLS 1.3 + SNI) dan platform **Backend Rust + Azure Cosmos DB** (`https://enose-5c-backend.greenflower-243f4336.indonesiacentral.azurecontainerapps.io/`). Seluruh bukti uji **I1–I6** (termasuk `10.400` pesan diterima, `5/5` Surat Mati `T-ING-01..05`, deduplikasi `409`, LWT, OTA `0.1.0 -> 0.2.0` Slot `A -> B`, `T-OTA-02` `hash_tidak_cocok`, dan `T-OTA-06` `versi_turun`) tercatat pada `kontrak/berita_acara_integrasi_08.md`.
- **Mode `live` (tidak dijalankan):** penugasan tidak menggunakan perangkat keras sensor gas & ADC eksternal; keterbatasan ini dicatat eksplisit pada laporan akhir.

## 6. Daftar Pernyataan `[PERLU VERIFIKASI]`
- Uji *rollback* otomatis berbasis *watchdog* perangkat keras pada citra rusak melalui broker nyata (*rollback* telah diverifikasi pada mesin keadaan papan `hasil/ota_status_T-OTA-04.log` & `T-OTA-05.log`, sedangkan OTA ujung ke ujung `0.1.0 -> 0.2.0`, penolakan hash salah `T-OTA-02`, dan anti-downgrade `T-OTA-06` telah lulus nyata di ESP32-S3 + EMQX Cloud + Azure).

## 7. Pernyataan Kredensial
Arsip dan repositori ini tidak memuat kredensial, kata sandi, token, maupun kunci privat. Seluruh nilai rahasia ditempatkan pada berkas lokal yang diabaikan oleh `.gitignore`.
