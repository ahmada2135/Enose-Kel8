# eNose IoT — Kelas 5A Kelompok 8 (Embedded Rust & TinyML)

**Mata Kuliah:** Teknologi IoT — Teknik Instrumentasi ITS (Semester Ganjil 2026/2027)  
**Tugas:** P2 — Dataset D2 (*Gas Sensor Array Drift*, 6 gas, 128 fitur, DOI `10.24432/C5MK6M`, CC BY 4.0)  
**Platform:** ESP32-S3 (`esp-hal 1.2.3`, `no_std` Jalur A) · **Mode:** `replay-only` (`synthetic: false`; mode `live` / `T-LIV-01` tidak dijalankan)

### Anggota & Pembagian Kerja
| Kelas / Kelompok | Nama | NRP | Peran Utama |
|---|---|---|---|
| **5A — Kelompok 8** *(Edge)* | **Khusnul Khuluq Ahmada** | `2042241001` | Data UCI & checksum (M1), validasi/pelatihan ML Python (M3), kuantisasi & ekspor bobot (M4), laporan LaTeX/gnuplot & audit (M7–M8) |
| **5A — Kelompok 8** *(Edge)* | **Galen Zahid Wajendra** | `2042241044` | Kontrak MQTT/OTA v1.0 & penerbit tiruan (M2), firmware Rust ESP32-S3 (`replay`, TLS 1.3, MQTT, OTA A/B, WDT/rollback) (M4–M6), uji integrasi 5C |
| **5C — Kelompok 9** *(Cloud)* | **Melodya Sembiring** | `2042241034` | Backend Rust, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |
| **5C — Kelompok 9** *(Cloud)* | **Rizky Wahyu Putra** | `2042241049` | Backend Rust, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |
| **5C — Kelompok 9** *(Cloud)* | **Rahma Aprillia Putri** | `2042241063` | Backend Rust, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |

---

## Ringkasan Fitur
- **Data & ML Anti-Kebocoran:** Verifikasi SHA-256 *fail-closed*, pembagian temporal `B1–B7` latih (`9.546`) vs `B8–B10` uji beku (`4.364`), `PenskalaStandar` per lipatan, LogReg vs MLP, kuantisasi `i16` simetris (keputusan G3 pada `B1–B7`).
- **TinyML di ESP32-S3 (`no_std`):** Bobot `2.608 B` (`<= 32 KiB`), penyangga `536 B` (`<= 8 KiB`), inferensi `p95 = 0,100 ms` (`<= 10 ms`), `100` vektor acuan + `1.000` benchmark.
- **Jaringan & Keamanan:** Wi-Fi + DHCP + DNS + **TLS 1.3 + SNI + verifikasi CA `DigiCert Global Root CA`** (`tls-verify`, `NoClock` karena `ts_sync: false`), validasi ketat `PUBACK`/`SUBACK`/`PINGRESP`, LWT `offline/will`, RSSI & `reset_reason` aktual, `sumber_cuplikan` `D2:batchXX:barisYYYYY`.
- **OTA A/B & Rollback Aman:** Partisi `ota_0`/`ota_1` (`3 MiB`/slot) + persistensi CRC32 partisi `storage` (`2 MiB`), boot produksi **non-destruktif**, validasi ketat `ota/offer` & `ota/chunk` (`chunk_sha256` wajib, idempoten), `SELF_TEST` 3-butir nyata, *watchdog* `TIMG1` MWDT + penjaga awal boot **`[OTA-WDT]`**.

---

## Hasil & Bukti Pengujian
**Status Keseluruhan:** **`27/27 PASS`** uji Kelas 5A (`1 N/A`: `T-LIV-01`) · **`A1–A7 = PASS`** (`A8 = N/A`) · **`I1, I3, I4 = PASS`** (`I2, I6 = PARTIAL`, `I5 = BLOCKED` 5C).

| Pengujian / Metrik | Hasil Aktual | Bukti Utama |
|---|---|---|
| **Data D2 (M1, `T-DAT-01..03`)** | `13.910` baris, `0` NaN, checksum *fail-closed* 4/4 lulus | [`kartu_data_D2.md`](data/kartu_data_D2.md), [`checksums.sha256`](data/checksums.sha256) |
| **Model P2 (M3, `T-VAL/MOD`)** | CV `B3–B7` LogReg `0.8082 ± 0.0989` vs MLP `0.7985 ± 0.1165`; holdout `B8–B10` Macro-F1 `0.6402`, BalAcc `0.6407` | [`metrik_P2.json`](hasil/metrik_P2.json), [`manifes_uji.json`](hasil/manifes_uji.json) |
| **TinyML ESP32-S3 (M4, `T-INF-01..03`)** | Selisih maks vs Python `f32`: `0.0001588` (`0/100` beda label, `73/100` label asli); median/p95 `100 µs`, maks `127 µs` | [`uji_acuan_papan.csv`](hasil/uji_acuan_papan.csv), [`waktu_inferensi.csv`](hasil/waktu_inferensi.csv) |
| **TLS 1.3 + MQTT + Health (`T-MQTT-01..06`, `T-RPL-01`)** | CA DigiCert Root OK, `CONNACK OK`, RSSI dinamis `-36..-32 dBm`, `reset_reason` nyata, payload maks `542 B`, `5/5` Surat Mati & dedup `409` di 5C | [`uji_fisik_tls_mqtt_pasca_audit.log`](hasil/uji_fisik_tls_mqtt_pasca_audit.log), [`replay_hasil.csv`](hasil/replay_hasil.csv) |
| **OTA Normal + Duplikat/OOO (`T-OTA-01`, `07`, `I3`)** | `0.1.0` Slot `A` → `0.2.0` Slot `B` (`425/425` chunk, `seq=0` ganda & `seq=2` sebelum `1`), `SELF_TEST` lulus → `CONFIRMED` | [`uji_fisik_ota_T-OTA-01.log`](hasil/uji_fisik_ota_T-OTA-01.log) |
| **OTA Negatif (`T-OTA-02`, `03`, `06`)** | Hash salah → `FAILED: hash_tidak_cocok`; putus unduhan → batal aman; downgrade → `FAILED: versi_turun` | [`ota_status_T-OTA-02.log`](hasil/ota_status_T-OTA-02.log), [`uji_fisik_ota_T-OTA-03_T-OTA-06.log`](hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log) |
| **Rollback Self-Test (`T-OTA-04`, `I4`)** | `0.2.0` Slot `B` → `0.3.0-failtest` Slot `A` → `inferensi_ok=false` → `ROLLED_BACK` → kembali ke `0.2.0` Slot `B` | [`uji_fisik_ota_T-OTA-04_rollback.log`](hasil/uji_fisik_ota_T-OTA-04_rollback.log) |
| **Rollback Watchdog (`T-OTA-05`)** | `0.4.0-wdthang` hang saat `PendingVerify` → `TG1WDT_SYS_RST` (22 dtk) → `[OTA-WDT]` → kembali ke `0.2.0` Slot `B` | [`uji_fisik_ota_T-OTA-05_watchdog.log`](hasil/uji_fisik_ota_T-OTA-05_watchdog.log) |
| **Kontinu `I2` & Ketahanan `I6`** | `30,17 mnt` (`1.717/1.717` pesan unik `seq 284..2000`, `0` hilang, heap `42.384 B` konstan); reset paksa `4,51 dtk` (+LWT); Wi-Fi `18,25 + 4,07 dtk` | [`uji_fisik_kontinu_I2_30mnt.log`](hasil/uji_fisik_kontinu_I2_30mnt.log), [`uji_fisik_ketahanan_I6.log`](hasil/uji_fisik_ketahanan_I6.log) |
| **Laporan & Audit Final** | PDF `7` halaman (`0` error/undefined), ZIP `104` berkas (`0` rahasia), berita acara & matriks lengkap | [`laporan.pdf`](dok/laporan.pdf), [`FINAL_AUDIT_5A.md`](FINAL_AUDIT_5A.md), [`berita_acara_integrasi_08.md`](kontrak/berita_acara_integrasi_08.md) |

> **Matriks lengkap:** [`hasil/matriks_pengujian_5A.csv`](hasil/matriks_pengujian_5A.csv) · [`hasil/matriks_integrasi_I1_I6.csv`](hasil/matriks_integrasi_I1_I6.csv) · [`hasil/ringkasan_penerimaan_A1_A8.md`](hasil/ringkasan_penerimaan_A1_A8.md) · [`hasil/build_metadata.json`](hasil/build_metadata.json)

---

## Cara Menjalankan

### 1. Python, Data, Pelatihan & Kuantisasi (M1–M4)
```powershell
python -m venv .venv
.\.venv\Scripts\pip.exe install -r requirements.txt
.\.venv\Scripts\python.exe tools/unduh_data.py --verifikasi-saja
.\.venv\Scripts\python.exe tools/uji_checksum.py
.\.venv\Scripts\python.exe tools/buat_kartu_data.py
.\.venv\Scripts\python.exe tools/uji_praproses.py
.\.venv\Scripts\python.exe src/latih.py
.\.venv\Scripts\python.exe tools/ekspor_bobot.py
.\.venv\Scripts\python.exe tools/buat_vektor_acuan.py
```

### 2. Firmware ESP32-S3 (Jalur A — `esp-hal`)
Salin `.env.contoh` → `.env` dan isi kredensial Wi-Fi & EMQX Cloud (`MQTT_BROKER_PORT=8883` otomatis mengaktifkan TLS 1.3 + CA `DigiCert Global Root CA`).
```powershell
cd firmware
cargo +esp build --release
espflash flash --partition-table partisi.csv --monitor target/xtensa-esp32s3-none-elf/release/iot5-edge
```
Mode uji eksplisit (non-aktif pada build produksi):
- `--features uji-m4` (benchmark 100 vektor + 1.000 latensi)
- `--features uji-m5m6` (uji lokal tulis partisi pasif — lab saja)
- `--features uji-rollback-gagal` (citra uji `T-OTA-04`)
- `--features uji-watchdog-hang` (citra uji `T-OTA-05`)

### 3. Kompilasi Laporan PDF & Pengemasan Arsip M8
```powershell
.\.venv\Scripts\python.exe tools/bangkit_nilai_5a.py
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex; bibtex laporan; pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex; pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
cd ..
.\.venv\Scripts\python.exe tools/kemas_arsip.py --milestone 8
```

---

## Versi Alat, Peta Berkas & Keterbatasan
- **Perangkat & Toolchain:** ESP32-S3 (rev v0.2, 16 MB Flash, datasheet v2.2) · `rustc 1.97.0-nightly (+esp)` · `espflash 4.5.0` · **Bootloader:** `ESP-IDF v5.5.1-838-gd66ebb86d2e` · **Crate:** `esp-hal 1.2.3`, `esp-radio 1.0.0-beta.1`, `esp-rtos 0.4.0`, `embedded-tls 0.19.0`, `esp-storage 0.10.0`, `esp-bootloader-esp-idf 0.6.0` (`firmware/Cargo.lock`).
- **Cloud (5C):** Broker `EMQX Cloud Serverless` (`TLS 1.3:8883`) · DB `Azure Cosmos DB` (`enose_db/telemetry`).
- **Analisis & Dokumen:** `Python 3.12.10` (`requirements.txt`, `hasil/lingkungan.txt`) · `gnuplot 6.0.4` · `MiKTeX 25.12`.
- **Peta Sumber Laporan (`dok/nilai.tex`):** Seluruh angka dibangkitkan oleh `tools/bangkit_nilai_5a.py` dari `hasil/metrik_P2.json`, `kuantisasi_simulasi.json`, `ringkasan_m4.json`, `ringkasan_m5_m6.json`. Grafik (`dok/gnuplot/*.gp` + `dok/dat/*.dat`): `skor_per_lipatan`, `skor_jarak_batch`, `waktu_inferensi_cdf`, `ota_timeline`.
- **Butir Terbuka & `[PERLU VERIFIKASI]`:**
  1. `I2` (`PARTIAL`): ekspor jumlah baris permanen Cosmos DB 5C untuk `msg_seq 284..2000` (counter `/api/health` 5C bersifat *in-memory*).
  2. `I5` (`BLOCKED`): PDF otomatis + `stat.json` periode I2–I4 dari Kelas 5C Kelompok 9.
  3. `I6` (`PARTIAL`): skenario matikan/hidupkan broker tidak dapat dijalankan 5A karena EMQX Cloud Serverless adalah layanan SaaS terkelola bersama.
  4. `A8` / `T-LIV-01` (`N/A`): mode `live` tidak dijalankan (ruang lingkup `replay-only`, tanpa sensor gas & ADC eksternal).
- **Keamanan Kredensial:** Repositori dan arsip `IoT5_5A_08_M8.zip` **tidak memuat** kata sandi, token, kunci privat, `.env`, maupun `.bin` lokal (`tools/kemas_arsip.py` memindai F.2 otomatis).
