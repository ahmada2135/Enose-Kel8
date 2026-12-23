# eNose IoT — Kelas 5A Kelompok 8 (Embedded Rust & TinyML)

> **Tentang Proyek:** Repositori ini berisi implementasi sisi ***Edge*** dari **Sistem IoT Terintegrasi untuk Inferensi Sensor Gas (*eNose*)** kolaborasi **Kelas 5A (Kelompok 8)** dan **Kelas 5C (Kelompok 9)**. Sistem ini melatih model *machine learning* ringan (*TinyML*) di Python menggunakan dataset gas publik UCI (klasifikasi 6 gas: *etanol, etilena, amonia, asetaldehida, aseton, toluena*), menanamkan model hasil kuantisasi `i16` ke mikrokontroler **ESP32-S3** dengan **Embedded Rust (`esp-hal`, `no_std`)**, mengirim hasil inferensi secara aman via **MQTT TLS 1.3** ke **EMQX Cloud & Azure Platform 5C**, serta mendukung pembaruan firmware jarak jauh (**OTA A/B**) lengkap dengan mekanisme ***rollback* otomatis**.

**Mata Kuliah:** Teknologi IoT — Teknik Instrumentasi ITS (Semester Ganjil 2026/2027)  
**Dosen Pengampu:** **Ahmad Radhy, S.Si., M.Si.**  
**Tugas Pemodelan:** P2 — Dataset D2 (*Gas Sensor Array Drift Dataset at Different Concentrations*, 6 gas, 128 fitur, 10 batch `B1–B10`, DOI `10.24432/C5MK6M`, CC BY 4.0)  
**Platform Edge:** ESP32-S3 (rev v0.2, Flash 16 MB, SRAM 512 KB, **Jalur A `esp-hal 1.2.3`, `no_std`**)  
**Mode Operasi:** **`replay-only`** (`mode: "replay"`, `synthetic: false`; mode `live` / `T-LIV-01` tidak dijalankan karena tanpa sensor gas fisik & ADC eksternal)  
**Status Akhir:** **`27/27 PASS`** uji Kelas 5A (`1 N/A`: `T-LIV-01`) · **`A1–A7 = PASS`** (`A8 = N/A`) · **`I1, I3, I4 = PASS`** (`I2, I6 = PARTIAL`, `I5 = BLOCKED` 5C)

---

## 1. Identitas Kelompok & Pembagian Kerja Sebenarnya

| Kelas / Kelompok | Nama Anggota | NRP | Pembagian Kerja Aktual |
|---|---|---|---|
| **5A — Kelompok 8** *(Edge)* | **Khusnul Khuluq Ahmada** | `2042241001` | Unduh & validasi data UCI (`SHA-256` *fail-closed*, kartu data D2), pembekuan manifes uji, pelatihan & validasi ML Python anti-kebocoran (M1, M3), kontrak MQTT/OTA v1.0, penerbit tiruan & klien MQTT ketat (M2, M5), firmware Embedded Rust Jalur A (`replay`, Wi-Fi/TLS 1.3 CA, OTA A/B, persistensi `storage`, *watchdog* `TIMG1` & `[OTA-WDT]`) (M4–M6), pengujian perangkat, integrasi Kelas 5C (I1–I6) & audit akhir |
| **5A — Kelompok 8** *(Edge)* | **Galen Zahid Wajendra** | `2042241044` | Penyiapan data/lingkungan & kebutuhan pengujian, TinyML (pelatihan/kuantisasi `i16`, ekspor `model.rs` & inferensi papan), serta penyusunan laporan LaTeX/gnuplot/TikZ & dokumentasi (M7–M8) |
| **5C — Kelompok 9** *(Cloud)* | **Melodya Sembiring** | `2042241034` | Backend Rust, EMQX Cloud, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |
| **5C — Kelompok 9** *(Cloud)* | **Rizky Wahyu Putra** | `2042241049` | Backend Rust, EMQX Cloud, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |
| **5C — Kelompok 9** *(Cloud)* | **Rahma Aprillia Putri** | `2042241063` | Backend Rust, EMQX Cloud, Azure Cosmos DB, Dashboard & Server OTA *(pasangan integrasi)* |

---

## 2. Blok Diagram Arsitektur Sistem

```mermaid
flowchart LR
    subgraph ML["Offline ML (Python, Kelas 5A)"]
        D2["Dataset D2 (UCI)<br/>13.910 baris, 128 fitur<br/>SHA-256 fail-closed"]
        PY["Pipeline ML Python<br/>Praproses, CV B1–B7<br/>Uji beku B8–B10"]
        Q["Kuantisasi i16<br/>Ekspor model.rs (2.608 B)<br/>+ 100 vektor acuan"]
        D2 --> PY --> Q
    end

    subgraph EDGE["Edge: ESP32-S3 (esp-hal no_std, Kelas 5A)"]
        RPL["Sumber replay<br/>100 cuplikan D2 tertanam<br/>(D2:batchXX:barisYYYYY)"]
        INF["TinyML no_std<br/>LogReg i16, penyangga 536 B<br/>p95 = 0,100 ms"]
        OTA["OTA A/B & WDT<br/>ota_0 / ota_1 (3 MiB/slot)<br/>storage CRC32, [OTA-WDT]"]
        RPL --> INF --> OTA
    end

    subgraph BRK["Broker MQTT"]
        EMQX["EMQX Cloud Serverless<br/>TLS 1.3 + SNI (8883)<br/>CA DigiCert Root CA<br/>ACL + LWT will"]
    end

    subgraph CLD["Platform Cloud (Kelas 5C Kel 9)"]
        ING["Backend Rust (5C)<br/>Validasi V1–V8, dedup 409<br/>dead-letter"]
        DB["Azure Cosmos DB<br/>enose_db / telemetry<br/>Riwayat & health"]
        UI["Dashboard & Server OTA<br/>Status D1–D6, grafik 6 gas<br/>ota/offer & ota/chunk"]
        ING --> DB --> UI
    end

    Q -.->|"model.rs + vektor_acuan.rs"| INF
    INF -->|"tel/inference, health<br/>state/online (QoS 1)"| EMQX
    OTA <-->|"ota/status, ota/ack<br/>ota/offer, ota/chunk"| EMQX
    EMQX -->|"subscribe"| ING
    UI -->|"push OTA (2048 B Base64)"| EMQX
```

---

## 3. Metode & Alur Machine Learning (`src/latih.py`)

```mermaid
flowchart TD
    A["Arsip Mentah D2 (UCI)<br/>13.910 baris, 128 fitur, 6 kelas gas"] --> B["Verifikasi SHA-256 fail-closed<br/>(src/muat.py, data/checksums.sha256)"]
    B --> C["Pembagian Temporal Maju<br/>Leave-One-Batch-Out"]
    C --> D["Latih: B1–B7<br/>(9.546 baris)"]
    C --> E["Uji Beku: B8–B10 (4.364 baris)<br/>Dikunci SHA-256 (commit 7cf1c10)<br/>TIDAK disentuh saat tuning"]
    D --> F["Nested Forward CV (B3–B7)<br/>StandardScaler di-fit HANYA pada latih<br/>(seed = 20262027)"]
    F --> G["Logistic Regression<br/>C in {0.01, 0.1, 1.0, 10.0}<br/>CV Macro-F1: 0.8082 ± 0.0989"]
    F --> H["MLP (128–32–6)<br/>alpha in {0.05, 0.2, 1.0, 5.0}<br/>CV Macro-F1: 0.7985 ± 0.1165"]
    G --> I["Model Utama Terpilih:<br/>Logistic Regression (C = 10.0)<br/>Latih ulang pada seluruh B1–B7"]
    I --> J["Evaluasi Sekali pada Uji Beku B8–B10<br/>(E --> J)<br/>Macro-F1: 0.6402 | BalAcc: 0.6407"]
    E --> J
    I --> K["Gerbang Mutu G3 (B1–B7, ambang <= 0.05)<br/>int8 DITOLAK (0.103580) -> i16 LULUS (0.000667)"]
    K --> L["Ekspor Otomatis ke ESP32-S3<br/>firmware/src/model.rs (2.608 B)<br/>+ 100 vektor acuan (p95 = 100 µs)"]
```

### Detail Metode & Hasil ML
- **Anti-kebocoran data (*anti-data leakage*):** Data uji masa depan (`B8–B10`) dikunci di [`hasil/manifes_uji.json`](hasil/manifes_uji.json) (SHA-256 `c52e2115...`, *commit* `7cf1c10`) sebelum pelatihan dimulai. `PenskalaStandar` ([`src/praproses.py`](src/praproses.py)) hanya di-*fit* pada lipatan latih (dibuktikan oleh [`tools/uji_praproses.py`](tools/uji_praproses.py)). *(Catatan jujur metodologi: commit awal `e8d85cc` sempat membandingkan `int8` vs `i16` pada `B8–B10`; skrip [`tools/ekspor_bobot.py`](tools/ekspor_bobot.py) telah diperbaiki agar seleksi G3 dilakukan di `B1–B7`.)*
- **Hiperparameter & `seed`:** Terpusat di [`src/konfigurasi.yaml`](src/konfigurasi.yaml) (`seed = 20262027`).
  - **Logistic Regression:** *grid* `C ∈ {0.01, 0.1, 1.0, 10.0}`, `max_iter = 1000` → terpilih **`C = 10.0`**.
  - **MLP `(128–32–6)`:** *grid* `alpha ∈ {0.05, 0.2, 1.0, 5.0}`, `batch_size = 128`, `lr = 0.001`, `max_iter = 250` → terpilih **`alpha = 1.0`**.
- **Hasil CV Luar (`B3–B7`):** LogReg **`0.8082 ± 0.0989`** (BalAcc `0.8603`) vs MLP `0.7985 ± 0.1165` (BalAcc `0.8526`) → **LogReg dipilih** (lebih unggul di CV, lebih stabil, bobot jauh lebih kecil). *(Catatan: kelas `toluena` absen pada `B3–B5`.)*
- **Efek *Sensor Drift* pada Uji Beku (`B8–B10`):**
  - `B8` (+1,5 bln): LogReg **`0.8635`** | MLP `0.9204`
  - `B9` (+6,0 bln): LogReg **`0.6013`** | MLP `0.7534`
  - `B10` (+15,0 bln): LogReg **`0.6084`** | MLP `0.6854`
  - **Gabungan `B8–B10` (LogReg):** Macro-F1 **`0.6402`**, Balanced Accuracy **`0.6407`**.
- **Kuantisasi & TinyML di ESP32-S3:**
  - `int8`: **DITOLAK** (selisih maks `0.103580 > 0.05`, `38/4364` beda label).
  - **`i16` simetris per kelas:** **LULUS** (simulasi `B8–B10` selisih maks `0.000667`, `0/4364` beda label; bobot **`2.608 B`** `<= 32 KiB`, penyangga **`536 B`** `<= 8 KiB`).
  - **Uji langsung ESP32-S3 (240 MHz, *cache* panas):** selisih maks papan vs Python `f32` = **`0.0001588`** (`0/100` beda label vs Python; akurasi terhadap **label gas asli D2** = **`73/100`**). Latensi `n = 1.000`: median **`100 µs`**, **p95 `100 µs` (`0.100 ms`)**, maks **`127 µs`** (`<= 10 ms`).

---

## 4. Alur OTA A/B (10 Keadaan) & Rollback

```mermaid
stateDiagram-v2
    [*] --> IDLE
    IDLE --> OFFERED : ota/offer valid
    OFFERED --> FAILED : versi_turun / ukuran_melebihi_slot / invalid
    OFFERED --> DOWNLOADING : mulai unduh ke slot pasif
    DOWNLOADING --> FAILED : timeout / unduhan putus
    DOWNLOADING --> VERIFYING : seluruh chunk diterima (idempoten)
    VERIFYING --> FAILED : hash_tidak_cocok
    VERIFYING --> READY_TO_BOOT : SHA-256 cocok + simpan CRC32 storage
    READY_TO_BOOT --> REBOOTING : tandai slot pasif New & reboot
    REBOOTING --> SELF_TEST : PendingVerify = true (WDT TIMG1 aktif)
    SELF_TEST --> CONFIRMED : 3-butir lulus -> otadata Valid
    SELF_TEST --> ROLLED_BACK : self_test_gagal (T-OTA-04) / TG1WDT_SYS_RST + [OTA-WDT] (T-OTA-05)
    CONFIRMED --> IDLE : hapus storage & lanjut telemetri
    FAILED --> IDLE : slot aktif tetap utuh
    ROLLED_BACK --> IDLE : bootloader balik ke slot lama sehat
```

- **Tata letak partisi Flash 16 MB ([`firmware/partisi.csv`](firmware/partisi.csv)):** `ota_0` (**Slot A**, `3 MiB`), `ota_1` (**Slot B**, `3 MiB`), `storage` (`2 MiB`, menyimpan metadata kampanye ber-CRC32 lintas reboot). Boot produksi bersifat **non-destruktif** (uji flash hanya di `--features uji-m5m6`).
- **Penjaga awal boot `[OTA-WDT]`:** Saat uji fisik `T-OTA-05`, ditemukan *bootloader* bawaan `espflash v5.5.1` (`ESP-IDF v5.5.1-838-gd66ebb86d2e`) tidak mengaktifkan `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE=y`; penjaga di [`firmware/src/main.rs`](firmware/src/main.rs) mendeteksi `pending_verify && reset_reason == "watchdog"`, menandai `otadata = Invalid`, dan me-reset otomatis ke slot valid sebelumnya.
- **Varian biner lokal (`ota_bin/`, diabaikan `.gitignore`):** `0.1.0-prod` (`code=1`, `870.800 B`), `0.2.0-prod` (`code=2`, `870.400 B`), `0.3.0-failtest` (`code=3`, `867.632 B`, `--features uji-rollback-gagal`), `0.4.0-wdthang` (`code=4`, `871.088 B`, `--features uji-watchdog-hang`).

---

## 5. Hasil & Bukti Pengujian Lengkap

| Uji / Milestone | Hasil Aktual | Berkas Bukti |
|---|---|---|
| **M1 — Data (`T-DAT-01..03`)** | `13.910` baris, 0 NaN, selisih K8 tercatat, checksum *fail-closed* `4/4` lulus | [`kartu_data_D2.md`](data/kartu_data_D2.md), [`checksums.sha256`](data/checksums.sha256), [`uji_checksum.py`](tools/uji_checksum.py) |
| **M3 — ML (`T-VAL/MOD`)** | LogReg CV `0.8082 ± 0.0989` vs MLP `0.7985 ± 0.1165`; B8–B10 `0.6402`; 2× run identik | [`metrik_P2.json`](hasil/metrik_P2.json), [`manifes_uji.json`](hasil/manifes_uji.json), [`skor_per_lipatan.csv`](hasil/skor_per_lipatan.csv) |
| **M4 — TinyML (`T-INF-01..03`)** | `i16` `2.608 B`, penyangga `536 B`, beda maks `0.0001588` (`0/100` beda label), p95 `100 µs` | [`kuantisasi_simulasi.json`](hasil/kuantisasi_simulasi.json), [`uji_acuan_papan.csv`](hasil/uji_acuan_papan.csv), [`waktu_inferensi.csv`](hasil/waktu_inferensi.csv) |
| **M5 — TLS/MQTT (`T-MQTT-01..06`, `T-RPL-01`)** | TLS 1.3 + SNI + CA `DigiCert Global Root CA`, `CONNACK OK`, ACK ketat, RSSI `-36..-32 dBm`, `reset_reason` nyata, payload maks `542 B`, `5/5` Surat Mati & dedup `409` di 5C | [`uji_fisik_tls_mqtt_pasca_audit.log`](hasil/uji_fisik_tls_mqtt_pasca_audit.log), [`replay_hasil.csv`](hasil/replay_hasil.csv) |
| **M6 — OTA Normal (`T-OTA-01`, `07`, `I3`)** | `0.1.0` Slot A → `0.2.0` Slot B (`425/425` chunk, duplikat `seq=0` & `seq=2` sebelum `1`), `SELF_TEST` 3-butir → `CONFIRMED` | [`uji_fisik_ota_T-OTA-01.log`](hasil/uji_fisik_ota_T-OTA-01.log) |
| **M6 — OTA Negatif (`T-OTA-02`, `03`, `06`)** | Hash salah → `FAILED: hash_tidak_cocok`; putus/timeout → batal aman; downgrade → `FAILED: versi_turun` | [`ota_status_T-OTA-02.log`](hasil/ota_status_T-OTA-02.log), [`uji_fisik_ota_T-OTA-03_T-OTA-06.log`](hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log) |
| **M6 — Rollback (`T-OTA-04`, `05`, `I4`)** | `0.3.0-failtest` → `self_test_gagal` → balik `0.2.0` Slot B; `0.4.0-wdthang` → `TG1WDT_SYS_RST` (22 dtk) → `[OTA-WDT]` → balik `0.2.0` Slot B | [`uji_fisik_ota_T-OTA-04_rollback.log`](hasil/uji_fisik_ota_T-OTA-04_rollback.log), [`uji_fisik_ota_T-OTA-05_watchdog.log`](hasil/uji_fisik_ota_T-OTA-05_watchdog.log) |
| **Integrasi `I2` (30,17 mnt) & `I6`** | `1.717/1.717` pesan unik (`seq 284..2000`, `0` hilang, heap `42.384 B` konstan, 0 reconnect baru); reset paksa `4,51 dtk` (+LWT), Wi-Fi `18,25 + 4,07 dtk` | [`uji_fisik_kontinu_I2_30mnt.log`](hasil/uji_fisik_kontinu_I2_30mnt.log), [`ringkasan_I2_30mnt.json`](hasil/ringkasan_I2_30mnt.json), [`uji_fisik_ketahanan_I6.log`](hasil/uji_fisik_ketahanan_I6.log) |
| **M7–M8 — Laporan & Audit** | PDF `9` hal. (`0` error/undefined/overflow, blok diagram TikZ, hal. integritas terpisah), ZIP `104` berkas (`0` rahasia) | [`laporan.pdf`](dok/laporan.pdf), [`FINAL_AUDIT_5A.md`](FINAL_AUDIT_5A.md), [`berita_acara_integrasi_08.md`](kontrak/berita_acara_integrasi_08.md) |

> **Matriks & metadata:** [`hasil/matriks_pengujian_5A.csv`](hasil/matriks_pengujian_5A.csv) · [`hasil/matriks_integrasi_I1_I6.csv`](hasil/matriks_integrasi_I1_I6.csv) · [`hasil/ringkasan_penerimaan_A1_A8.md`](hasil/ringkasan_penerimaan_A1_A8.md) · [`hasil/build_metadata.json`](hasil/build_metadata.json)

---

## 6. Cara Menjalankan

### A. Pipeline Python (M1–M4)
> **Catatan:** Struktur `src/` mengikuti **Listing 15.1** panduan; *entry point* training Python adalah **`src/latih.py`** (bukan `main.py`), yang memanggil `muat.py`, `praproses.py`, dan `evaluasi.py`. Estimasi waktu `src/latih.py`: **±9 menit** (uji cepat `uji_checksum.py` & `uji_praproses.py`: **< 2 detik**).
```powershell
python -m venv .venv
.\.venv\Scripts\pip.exe install -r requirements.txt
.\.venv\Scripts\python.exe tools/unduh_data.py --verifikasi-saja
.\.venv\Scripts\python.exe tools/uji_checksum.py
.\.venv\Scripts\python.exe tools/uji_praproses.py
.\.venv\Scripts\python.exe src/latih.py
.\.venv\Scripts\python.exe tools/ekspor_bobot.py
.\.venv\Scripts\python.exe tools/buat_vektor_acuan.py
```

### B. Firmware ESP32-S3 (Jalur A — `esp-hal` `no_std`)
Salin `.env.contoh` → `.env` dan isi kredensial lokal Wi-Fi & EMQX Cloud (`MQTT_BROKER_PORT=8883` otomatis mengaktifkan TLS 1.3 + CA `DigiCert Global Root CA`).
```powershell
cd firmware
cargo +esp build --release
espflash flash --partition-table partisi.csv --monitor target/xtensa-esp32s3-none-elf/release/iot5-edge
```
Feature flag uji eksplisit (tidak aktif pada build produksi): `--features uji-m4`, `--features uji-m5m6`, `--features uji-rollback-gagal`, `--features uji-watchdog-hang`.

### C. Kompilasi Laporan PDF & Audit/Pengemasan Arsip M8
```powershell
.\.venv\Scripts\python.exe tools/bangkit_nilai_5a.py
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex; bibtex laporan; pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex; pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
cd ..
.\.venv\Scripts\python.exe tools/kemas_arsip.py --milestone 8
```

---

## 7. Daftar Versi, Peta Berkas Laporan, Butir Terbuka & Keamanan (Bagian 15.2)

- **Versi Perangkat & Alat:**
  - **Papan:** ESP32-S3 (rev v0.2, kristal 40 MHz, Flash 16 MB, datasheet v2.2 diakses `2026-12-11`).
  - **Rust & Firmware:** `rustc 1.97.0-nightly (+esp)` · `espflash 4.5.0` · **Bootloader:** `ESP-IDF v5.5.1-838-gd66ebb86d2e` · **Crate:** `esp-hal 1.2.3`, `esp-radio 1.0.0-beta.1`, `esp-rtos 0.4.0`, `esp-alloc 0.11.0`, `embassy-executor 0.10.0`, `embassy-net 0.9.1`, `embedded-tls 0.19.0`, `esp-storage 0.10.0`, `esp-bootloader-esp-idf 0.6.0` (lengkap di [`firmware/Cargo.lock`](firmware/Cargo.lock)).
  - **Cloud (5C):** Broker `EMQX Cloud Serverless` (`TLS 1.3`, port `8883`) · Basis Data `Azure Cosmos DB` (NoSQL API, `enose_db/telemetry`).
  - **Python, Grafik & TeX:** `Python 3.12.10` (`numpy 2.5.5`, `scipy 1.18.1`, `scikit-learn 1.10.0`, `PyYAML 6.0.4`, `paho-mqtt 2.2.0` — lengkap di [`requirements.txt`](requirements.txt) & [`hasil/lingkungan.txt`](hasil/lingkungan.txt)) · `gnuplot 6.0.4` · `MiKTeX 25.12`.
- **Peta Berkas Keluaran ke Laporan (`dok/laporan.pdf`):**
  - Seluruh makro angka (`dok/nilai.tex`) dibangkitkan oleh `tools/bangkit_nilai_5a.py` dari `hasil/metrik_P2.json`, `kuantisasi_simulasi.json`, `ringkasan_m4.json`, `ringkasan_m5_m6.json`.
  - **Gambar 1** (blok diagram arsitektur): vektor TikZ di `dok/laporan.tex`.
  - **Gambar 2 & Tabel 1** (`skor_per_lipatan`): `hasil/skor_per_lipatan.csv`, `dok/dat/skor_per_lipatan.dat`, `dok/gnuplot/skor_per_lipatan.gp`.
  - **Gambar 3** (`skor_jarak_batch`): `hasil/skor_jarak_batch.csv`, `dok/dat/skor_jarak_batch.dat`, `dok/gnuplot/skor_jarak_batch.gp`.
  - **Tabel 2 & Tabel 3** (`tabel_per_kelas.tex`, `tabel_matriks_kerancuan.tex`): `hasil/metrik_P2.json`, `hasil/matriks_kerancuan.csv`.
  - **Tabel 4** (kuantisasi & papan): `hasil/kuantisasi_simulasi.json`, `hasil/uji_acuan_papan.csv`, `hasil/ringkasan_m4.json`.
  - **Gambar 4** (`waktu_inferensi_cdf`): `hasil/waktu_inferensi.csv`, `dok/dat/waktu_inferensi_cdf.dat`, `dok/gnuplot/waktu_inferensi_cdf.gp`.
  - **Gambar 5** (`ota_timeline`): `hasil/ota_status_T-OTA-01..07.log`, `dok/dat/ota_timeline.dat`, `dok/gnuplot/ota_timeline.gp`.
  - **Tabel 5** (ringkasan fisik M5–M6 & integrasi): `hasil/uji_fisik_*.log`, `hasil/ota_status_T-OTA-02.log`.
- **Daftar Butir Terbuka & `[PERLU VERIFIKASI]`:**
  1. **`I2` (`PARTIAL`):** sisi 5A selesai penuh (`30,17 mnt`, `1.717/1.717` pesan unik `seq 284..2000`, `0` hilang); tersisa ekspor jumlah baris permanen Azure Cosmos DB oleh Kelas 5C Kel 9 karena counter `/api/health` bersifat *in-memory*.
  2. **`I5` (`BLOCKED`):** PDF otomatis + `stat.json` periode `I2–I4` dari Kelas 5C Kelompok 9 belum diterima untuk verifikasi silang.
  3. **`I6` (`PARTIAL`):** reset paksa (`4,51 dtk` + LWT), cabut daya USB (LWT), dan putus Wi-Fi (`18,25 + 4,07 dtk`) sudah terukur; skenario matikan/hidupkan broker tidak dapat dijalankan 5A karena EMQX Cloud Serverless adalah layanan SaaS terkelola bersama.
  4. **`A8` / `T-LIV-01` (`N/A`):** mode `live` tidak dijalankan (ruang lingkup `replay-only`, tanpa sensor gas fisik & ADC eksternal; tidak ada bukti live fiktif).
- **Pernyataan Kredensial:** Repositori ini dan arsip `IoT5_5A_08_M8.zip` **tidak memuat** kata sandi, token, kunci privat, berkas `.env`, maupun biner `.bin` lokal (`tools/kemas_arsip.py` memindai F.2 secara otomatis).
