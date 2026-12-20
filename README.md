# Sistem IoT Terintegrasi untuk Inferensi Sensor Gas — Kelas 5A (Edge)

Repositori penugasan kolaboratif Mata Kuliah **Teknologi IoT** (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS).

## 1. Identitas Kelompok dan Pembagian Kerja
- **Kelas:** 5A (Edge, Embedded Rust, TinyML)
- **Nomor Kelompok:** 8 (Pasangan Kelas 5C: **Kelompok 9** — Melodya Sembiring `2042241034`, Rizky Wahyu Putra `2042241049`, Rahma Aprillia Putri `2042241063`)
- **Tugas Pemodelan:** P2 — Dataset D2 (*Gas Sensor Array Drift Dataset at Different Concentrations*, klasifikasi 6 gas, 128 fitur, 10 batch, DOI `10.24432/C5MK6M`, CC BY 4.0). *(Arsip D1 & D3 telah dihapus setelah pembagian tugas P2 agar repositori ringkas.)*
- **Mode Operasi Final:** **`replay-only`** (cuplikan nyata Dataset D2 tertanam di ESP32-S3 dengan `mode: "replay"`, `synthetic: false`; mode `live` / `T-LIV-01` **tidak dijalankan** karena tidak menggunakan sensor gas & ADC eksternal)
- **Jalur Firmware Rust:** Jalur A (`no_std` dengan `esp-hal 1.2.3`)
- **Anggota & Pembagian Kerja:**
  - **Khusnul Khuluq Ahmada** (NRP `2042241001`) — Penyiapan & inspeksi data UCI (M1), pembekuan manifes & pelatihan/validasi model Python anti-kebocoran (M3), kuantisasi & ekspor bobot ke Rust (M4), serta dokumentasi laporan LaTeX, gnuplot, dan audit akhir.
  - **Galen Zahid Wajendra** (NRP `2042241044`) — Perancangan kontrak MQTT/OTA v1.0 & penerbit tiruan (M2), firmware Embedded Rust Jalur A (`esp-hal`, inferensi papan, Wi-Fi/TLS 1.3/MQTT, partisi SPI Flash A/B OTA, persistensi `storage`, *watchdog* & *rollback*, mode `replay`) (M4–M6), serta pengujian perangkat & integrasi 5C.

## 2. Perintah Reproduksi, Build, dan Kompilasi

### A. Lingkungan Python, Data, Pelatihan & Pengujian Unit (M1–M4)
```powershell
python -m venv .venv
.\.venv\Scripts\pip.exe install -r requirements.txt

# 1. Unduh & verifikasi SHA-256 dataset D2 (fail-closed)
.\.venv\Scripts\python.exe tools/unduh_data.py --verifikasi-saja
.\.venv\Scripts\python.exe tools/uji_checksum.py

# 2. Inspeksi mandiri & Kartu Data D2
.\.venv\Scripts\python.exe tools/buat_kartu_data.py

# 3. Uji anti-kebocoran praproses (T-VAL-03) & pelatihan/evaluasi (M3)
.\.venv\Scripts\python.exe tools/uji_praproses.py
.\.venv\Scripts\python.exe src/latih.py

# 4. Kuantisasi G3 (seleksi pada B1-B7, evaluasi B8-B10) & 100 vektor acuan (M4)
.\.venv\Scripts\python.exe tools/ekspor_bobot.py
.\.venv\Scripts\python.exe tools/buat_vektor_acuan.py
```

### B. Firmware ESP32-S3 (Jalur A — `esp-hal` + `esp-radio` + `embassy` + `embedded-tls`)
1. Salin `.env.contoh` menjadi `.env` (diabaikan `.gitignore`) dan isi kredensial lokal Wi-Fi & broker EMQX Cloud (`MQTT_BROKER_PORT=8883` mengaktifkan TLS 1.3 + SNI + verifikasi CA publik `DigiCert Global Root CA` bawaan via fitur `tls-verify`).
2. **Build produksi (NON-destruktif — tidak menulis partisi pasif saat boot normal):**
```powershell
cd firmware
cargo +esp build --release
espflash flash --partition-table partisi.csv --monitor target/xtensa-esp32s3-none-elf/release/iot5-edge
```
3. **Mode uji eksplisit (opsional, terpisah dari build produksi):**
   - Benchmark M4 (100 vektor acuan + 1.000 pengulangan latensi): `cargo +esp build --release --features uji-m4`
   - Uji lokal M5/M6 + uji tulis partisi pasif (hanya di lab, **bukan** produksi): `cargo +esp build --release --features uji-m5m6`
   - Citra uji *rollback* terkendali T-OTA-04 (sengaja menggagalkan *self-test* inferensi): `cargo +esp build --release --features uji-rollback-gagal`
   - Citra uji *watchdog hang* terkendali T-OTA-05 (sengaja menghentikan `wdt.feed()` saat `PendingVerify`): `cargo +esp build --release --features uji-watchdog-hang`

### C. Laporan LaTeX (MiKTeX 25.12 — Terverifikasi 0 Error, 0 Undefined Citation/Ref)
```powershell
.\.venv\Scripts\python.exe tools/bangkit_nilai_5a.py
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
bibtex laporan
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
```

### D. Audit & Pengemasan Arsip Penyerahan (Lampiran F.1–F.3)
```powershell
.\.venv\Scripts\python.exe tools/kemas_arsip.py --milestone 8
```

## 3. Daftar Versi Alat dan Perangkat Keras
- **Papan:** ESP32-S3 (revisi v0.2, kristal 40 MHz, Flash 16 MB — `hasil/bukti_flash_m1.txt`)
- **Datasheet:** *ESP32-S3 Series Datasheet*, Version 2.2 (Espressif Systems, `https://www.espressif.com/documentation/esp32-s3_datasheet_en.pdf`) — CPU Xtensa LX7 240 MHz, SRAM internal 512 KB.
- **Rust (`+esp`):** `rustc 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)`
- **Crate Firmware Utama:** `esp-hal 1.2.3`, `esp-radio 1.0.0-beta.1`, `esp-rtos 0.4.0`, `esp-alloc 0.11.0`, `embassy-executor 0.10.0`, `embassy-net 0.9.1`, `embedded-tls 0.19.0` (`rustpki`, `rsa`, `alloc`), `esp-storage 0.10.0`, `esp-bootloader-esp-idf 0.6.0`, `sha2 0.10.9`, `libm 0.2.16` (lengkap di `firmware/Cargo.lock`).
- **espflash:** `4.5.0` | **Bootloader ESP-IDF:** `ESP-IDF v5.5.1-838-gd66ebb86d2e` (bawaan `espflash 4.5.0`)
- **Broker MQTT (5C):** `EMQX Cloud Serverless` (`TLS 1.3`, port `8883`) | **Basis Data (5C):** `Azure Cosmos DB` (NoSQL API, container `telemetry`)
- **Python:** `3.12.10` (`requirements.txt`) | **gnuplot:** `6.0 patchlevel 4` | **MiKTeX:** `25.12`.

## 4. Peta Berkas Keluaran ke Angka di Laporan
| Tabel / Gambar / Matriks | Berkas Sumber Data | Skrip Pembangkit |
|---|---|---|
| Seluruh angka makro (`dok/nilai.tex`) | `hasil/metrik_P2.json`, `hasil/kuantisasi_simulasi.json`, `hasil/ringkasan_m4.json`, `hasil/ringkasan_m5_m6.json` | `tools/bangkit_nilai_5a.py` |
| Tabel 1 & Gambar 1 (`skor_per_lipatan.pdf`) | `hasil/skor_per_lipatan.csv`, `dok/dat/skor_per_lipatan.dat` | `src/latih.py`, `dok/gnuplot/skor_per_lipatan.gp` |
| Gambar 2 (`skor_jarak_batch.pdf`) | `hasil/skor_jarak_batch.csv`, `dok/dat/skor_jarak_batch.dat` | `src/latih.py`, `dok/gnuplot/skor_jarak_batch.gp` |
| Tabel 2 & Tabel 3 (`tabel_per_kelas.tex`, `tabel_matriks_kerancuan.tex`) | `hasil/metrik_P2.json`, `hasil/matriks_kerancuan.csv` | `src/latih.py`, `tools/bangkit_nilai_5a.py` |
| Tabel 4 (Dampak Kuantisasi) | `hasil/kuantisasi_simulasi.json`, `hasil/uji_acuan_papan.csv`, `hasil/ringkasan_m4.json` | `tools/ekspor_bobot.py`, `tools/tangkap_uji_m4.py` |
| Gambar 3 (`waktu_inferensi_cdf.pdf`) | `hasil/waktu_inferensi.csv`, `dok/dat/waktu_inferensi_cdf.dat` | `tools/tangkap_uji_m4.py`, `dok/gnuplot/waktu_inferensi_cdf.gp` |
| Gambar 4 (`ota_timeline.pdf`) | `hasil/ota_status_T-OTA-01..07.log`, `dok/dat/ota_timeline.dat` | `tools/tangkap_uji_m5_m6.py`, `dok/gnuplot/ota_timeline.gp` |
| Matriks Uji & Audit Final | `hasil/matriks_pengujian_5A.csv`, `hasil/matriks_integrasi_I1_I6.csv`, `hasil/ringkasan_penerimaan_A1_A8.md`, `FINAL_AUDIT_5A.md` | Rekonsiliasi audit M8 |

## 5. Status Integrasi Kelas 5C & Keterbatasan Jujur
- **Verifikasi Fisik ESP32-S3 (`COM4`) Pasca-Audit (2026-12-17 14:15–14:31 UTC):**
  - `hasil/uji_fisik_tls_mqtt_pasca_audit.log`: TLS 1.3 + SNI + CA `DigiCert Global Root CA` lulus, `CONNACK OK`, RSSI dinamis nyata (`-36/-32/-47/-35 dBm`), `reset_reason` nyata (`power_on → software`), `sumber_cuplikan` `D2:batchXX:barisYYYYY`.
  - `hasil/uji_fisik_ota_T-OTA-01.log`: `T-OTA-01` + `T-OTA-07` (`0.1.0` Slot `A` → `0.2.0` Slot `B`, `425/425` potongan, duplikat `seq=0` & tak-berurutan `seq=2` sebelum `seq=1`, persistensi `campaign_id` lintas reboot, `SELF_TEST` 3-butir → `CONFIRMED` → `IDLE`).
  - `hasil/uji_fisik_ota_T-OTA-04_rollback.log`: **`T-OTA-04` / `I4` *rollback* fisik nyata** (`0.2.0` Slot `B` → `0.3.0-failtest` Slot `A` → `SELF_TEST` gagal `inferensi_ok=false` → `ROLLED_BACK` → *bootloader* ESP-IDF otomatis kembali ke `0.2.0` Slot `B` & telemetri pulih).
  - `hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log`: `T-OTA-06` (`FAILED: versi_turun`) & `T-OTA-03` (unduhan terputus aman & pulih ke `IDLE`).
  - `hasil/uji_fisik_ota_T-OTA-05_watchdog.log`: **`T-OTA-05` *hardware watchdog* `TIMG1` MWDT hang & rollback** (`0.2.0` Slot `B` → `0.4.0-wdthang` Slot `A` → `TG1WDT_SYS_RST` 22 dtk → penjaga awal boot `[OTA-WDT]` → kembali otomatis ke `0.2.0` Slot `B`, terkonfirmasi `online` di Azure `/api/devices`).
  - `hasil/uji_fisik_ketahanan_I6.log`: **`I6` uji ketahanan nyata** (reset paksa `4,51 dtk` online / `4,75 dtk` inf / `5,34 dtk` jeda + LWT `offline/will`; putus Wi-Fi `BlackBerry` `18,25 dtk` + `4,07 dtk` TLS/MQTT = `22,32 dtk`, `boot_id` tetap).
  - `hasil/uji_fisik_kontinu_I2_30mnt.log` & `hasil/ringkasan_I2_30mnt.json`: **`I2` sesi kontinu `30,17 menit`** (`1.717/1.717` pesan unik `seq 284..2000`, `0` hilang, `0` reconnect baru, `heap` konstan `42.384 B`, payload maks `542 B`, `RSSI -67..-30 dBm`).
- **Integrasi bersama Kelas 5C Kelompok 9** (`kontrak/berita_acara_integrasi_08.md`, `hasil/matriks_integrasi_I1_I6.csv`):
  - **PASS:** `I1` (kontrak & 5/5 Surat Mati `T-ING-01..05` + dedup `T-MQTT-04`), `I3` (OTA `CONFIRMED` `0.1.0 → 0.2.0`), `I4` (*rollback* fisik `ROLLED_BACK` `0.2.0 → 0.3.0-failtest → 0.2.0`).
  - **PARTIAL:** `I2` (sisi 5A selesai penuh `30,17 mnt`, menunggu ekspor baris permanen Cosmos DB 5C untuk `seq 284..2000`), `I6` (reset paksa, LWT, & putus Wi-Fi terukur lengkap; skenario matikan broker terbatas SaaS EMQX Cloud).
  - **BLOCKED (Dependency 5C):** `I5` (PDF otomatis dari Cosmos DB 5C belum diterima).
- **Mode `live` (`A8` / `T-LIV-01`):** **N/A — TIDAK DIJALANKAN** (ruang lingkup `replay-only`, tanpa sensor gas & ADC eksternal).

## 6. Daftar Pernyataan `[PERLU VERIFIKASI]`
- Ekspor jumlah baris permanen Azure Cosmos DB oleh Kelas 5C untuk sesi `I2` (`msg_seq 284..2000`, `1.717` pesan unik 5A).
- Skenario matikan/hidupkan broker pada `I6` (tidak dapat dijalankan 5A karena EMQX Cloud Serverless adalah layanan SaaS terkelola bersama).
- Pencocokan laporan PDF otomatis periode I2–I4 dari Kelas 5C Kelompok 9 (`I5`).

## 7. Pernyataan Kredensial
Arsip dan repositori ini tidak memuat kredensial, kata sandi, token, maupun kunci privat. Seluruh nilai rahasia ditempatkan pada berkas lokal `.env` (dan biner lokal `ota_bin/*.bin`) yang diabaikan oleh `.gitignore` dan disaring oleh `tools/kemas_arsip.py`.
