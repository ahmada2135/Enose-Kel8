# Berita Acara Integrasi Sistem IoT — Kelas 5A Kelompok 8 & Kelas 5C Kelompok 9

- **Mata Kuliah:** Teknologi IoT (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS)
- **Periode Pengujian Integrasi Tercatat:** `2026-12-15` s.d. `2026-12-20`
- **Kontrak Acuan:** `kontrak/kontrak_mqtt_v1.0.md` dan `kontrak/kontrak_ota_v1.0.md` (Versi `1.0`)
- **Rujukan Definisi I1–I6:** Gambar 13.1 & Tabel C.3 Panduan Penugasan Teknologi IoT 5A & 5C
- **Commit Bukti Integrasi:** Historis `e8d85cc7f93220c98ec91d96545a162f94e99bb5` & **Verifikasi Fisik Pasca-Audit P0/P1** pada ESP32-S3 (`COM4`) tanggal `2026-12-17T14:15Z–14:31Z` (TLS 1.3 CA terverifikasi, RSSI & `reset_reason` aktual, `T-OTA-01/03/04/06/07`, `I3` & `I4` *rollback* nyata).

---

## 1. Identitas Pasangan Kelompok

### Kelas 5A — Kelompok 8 (Edge, Embedded Rust Jalur A, TinyML P2/D2)
1. **Khusnul Khuluq Ahmada** — NRP `2042241001`
2. **Galen Zahid Wajendra** — NRP `2042241044`

### Kelas 5C — Kelompok 9 (Cloud Platform, Backend Rust, Azure Cosmos DB, Dashboard & Server OTA)
1. **Melodya Sembiring** — NRP `2042241034`
2. **Rizky Wahyu Putra** — NRP `2042241049`
3. **Rahma Aprillia Putri** — NRP `2042241063`

---

## 2. Konfigurasi & Hash Firmware Pengujian

| Komponen | Nilai / Spesifikasi Aktual |
|---|---|
| Perangkat Edge (5A) | ESP32-S3 (revisi v0.2, 240 MHz, Flash 16 MB, Jalur A `esp-hal` `no_std`) |
| Tugas & Mode Operasi | P2 (Dataset D2, 6 gas, 128 fitur), **mode `replay-only`** (`synthetic: false`). Mode `live` tidak dijalankan karena tidak menggunakan sensor gas & ADC eksternal. |
| Tenant & Device ID | `tenant = kel08`, `device_id = g08-b01`, topik `iot5/kel08/g08-b01/#` |
| Broker MQTT | EMQX Cloud Serverless (`o0f86d1e.ala.asia-southeast1.emqxsl.com:8883`, TLS 1.3 + SNI + autentikasi) |
| Platform Cloud (5C) | Backend Rust + Dashboard di Azure Container Apps (`https://enose-5c-backend.greenflower-243f4336.indonesiacentral.azurecontainerapps.io/`) + Azure Cosmos DB (`enose_db` / `telemetry`) |
| Hash Firmware Saat Uji I3/I4 (Historis `e8d85cc`) | `v0.2.0` OTA `.bin` (`751.376 B`, `367` potongan, SHA-256: `2577c8755bc43b6f909fd7f6c057bd17a13f6680ce370abbb2cfd84f0ceb0cdf` dan revisi `751.280 B`, SHA-256: `71afd69edda958926975179353f0279e341caa6e1dda911d874f35626066f144`) |
| Hash Firmware Produksi Final Pasca-Audit (Terverifikasi Fisik) | ELF `0.1.0` SHA-256: `e7f6857e82a398cf595a342acc1d102057d0b5a0886e6ec9ddf2e87e573598a9` (`870.800 B`, `27,68%` slot 3 MiB, penjaga `[OTA-WDT]` aktif); App `.bin` `0.1.0` (`4e9b89d3...e56f5`), `0.2.0` (`870.400 B`, `1c336c4e...7481`), `0.3.0-failtest` (`867.632 B`, `14c79edf...d748`), `0.4.0-wdthang` (`871.088 B`, `635bd787...8834`); fitur `tls-verify` aktif (`DigiCert Global Root CA`), `uji-m5m6` destruktif dinonaktifkan |

---

## 3. Hasil Uji Integrasi Ujung ke Ujung (Sesuai Definisi Resmi I1–I6, Tabel C.3)

| Kode | Definisi Resmi (Tabel C.3) | Status | Ringkasan Bukti Aktual & Selisih / Keterbatasan |
|---|---|---|---|
| **I1** | Kontrak diperiksa silang; satu muatan contoh diterbitkan 5A dan diurai 5C | **PASS** | Muatan `state/online`, `telemetry/inference`, `telemetry/health`, `ota/status`, dan `ota/ack` dari papan `g08-b01` diurai dan disimpan sah oleh backend Rust 5C di Azure Cosmos DB. Uji validasi `T-ING-01..05` menghasilkan 5/5 catatan pada `/api/dead-letters` (`json_tidak_sah`, `versi_tidak_dikenal`, `medan_hilang:ts`, `id_tidak_cocok`, `terlalu_besar`); uji `T-MQTT-04` menyaring duplikat via Cosmos DB `409 Conflict` (`duplicates = 3`). |
| **I2** | Telemetri papan nyata `>= 30 menit`; jumlah pesan terbit 5A dibandingkan baris tersimpan 5C; selisih dijelaskan | **PARTIAL** | **Sesi kontinu `30,17 menit` (`1.810,34 dtk`, `2026-12-20 17:28:50Z–17:59:00Z`) selesai penuh:** ESP32-S3 (`boot_id=0b8764c9`, `fw=0.2.0`, Slot `B`) menerbitkan **`1.717` pesan unik beruntun** (`msg_seq 284..2000`; `1.662` inferensi + `55` health; **`0` pesan hilang**, `0` reconnect baru, `0` gagal publish baru, `heap_bebas=42.384 B` konstan, `RSSI -67..-30 dBm`, payload maks `542 B`, `hasil/uji_fisik_kontinu_I2_30mnt.log`). Azure `/api/health` mencatat `rejected = 0`, `duplicates = 0`, laju live `1,1 msg/s`, namun delta counter *in-memory* `+720` (`226 → 946`) karena penghitung *in-memory* Azure Container Apps sempat ter-reset (sebelumnya `13.995` pada `17:11Z`). **Alasan `PARTIAL`:** pencocokan jumlah baris permanen Cosmos DB untuk `msg_seq 284..2000` memerlukan ekspor kueri DB oleh Kelas 5C Kel 9. |
| **I3** | Kampanye OTA berhasil (`CONFIRMED`); dasbor menampilkan versi baru; telemetri berlanjut | **PASS** *(Fisik Pasca-Audit)* | Kampanye fisik `ota-e2e-v020-prod2` (`2026-12-17 14:23–14:26 UTC`, `425/425` potongan, `870.400 B`, sekaligus uji `T-OTA-07` duplikat `seq=0` & tak-berurutan `seq=2` sebelum `seq=1`) di ESP32-S3 + EMQX Cloud TLS 1.3 (CA terverifikasi) memutakhirkan `g08-b01` dari `0.1.0` Slot `A` ke **`0.2.0` Slot `B` (`0x320000`)**. Persistensi `campaign_id` dari partisi `storage` tetap utuh lintas reboot → `SELF_TEST` 3-butir (`perangkat_ok=true`, `inferensi_ok=true`, `jaringan_ok=true`, `tepat_waktu=true`) lulus → **`CONFIRMED`** → `IDLE (kampanye_selesai)` → telemetri 6 gas berlanjut (`hasil/uji_fisik_ota_T-OTA-01.log`). |
| **I4** | Kampanye OTA gagal + **`ROLLED_BACK`**; firmware lama kembali berfungsi; dasbor melaporkan kegagalan | **PASS** *(Fisik Pasca-Audit)* | Kampanye fisik `ota-e2e-v030-rollback` (`2026-12-17 14:26–14:30 UTC`, `424/424` potongan, `867.632 B`, citra `0.3.0-failtest` dengan `--features uji-rollback-gagal`) diunduh ke Slot `A` (`ota_0`), diverifikasi SHA-256, lalu perangkat reboot ke `0.3.0` (`PendingVerify=true`). Pada `SELF_TEST`, `inferensi_ok=false` → firmware menandai `otadata` sebagai `Invalid`, menerbitkan **`ROLLED_BACK (self_test_gagal)`**, lalu reboot → bootloader ESP-IDF otomatis kembali ke **`0.2.0` Slot `B` (`0x320000`)** → memulihkan status dari `storage`, melaporkan `ROLLED_BACK → IDLE`, dan melanjutkan telemetri nyata pada EMQX & Azure (`hasil/uji_fisik_ota_T-OTA-04_rollback.log`). |
| **I5** | Laporan PDF otomatis 5C atas periode I2–I4; angka cocok; data sintetis tersaring | **BLOCKED** *(Dependency 5C)* | Pembangkitan laporan PDF otomatis dari Azure Cosmos DB adalah tanggung jawab Kelas 5C Kelompok 9. Hingga tanggal audit `2026-12-17`, berkas PDF otomatis beserta `stat.json` periode I2–I4 dari 5C belum diterima untuk verifikasi silang. |
| **I6** | Uji ketahanan: jaringan diputus, broker dimatikan, papan dimatikan paksa; lama pemulihan & data hilang tercatat | **PARTIAL** | Tercatat nyata pada `hasil/uji_fisik_ketahanan_I6.log`: (1) **Reset paksa hardware (RTS `COM4`):** LWT `offline/will` terbit, `boot_id` `95652b3b → 0b8764c9`, pulih `online` **`4,51 dtk`**, telemetri #1 **`4,75 dtk`**, jeda telemetri **`5,34 dtk`** (~4 pesan 1 Hz hilang/tertunda); (2) **Cabut daya USB:** dashboard Azure menampilkan `offline_lost` (`will`); (3) **Putus-sambung Wi-Fi `BlackBerry`:** `[WIFI] terputus → tersambung` **`18,25 dtk`** (termasuk jeda hotspot dimatikan), `Wi-Fi → MQTT/TLS` **`4,07 dtk`** (total **`22,32 dtk`**, `boot_id` tetap). **Alasan `PARTIAL`:** skenario mematikan/menyalakan broker tidak dapat dijalankan 5A karena EMQX Cloud Serverless adalah layanan SaaS terkelola bersama. |

---

## 4. Bukti Pengujian OTA Tambahan yang Lulus Ujung ke Ujung (Di Luar Pemetaan I4/I5)

Agar tidak mencampuradukkan pemetaan I1–I6, dua pengujian OTA ujung ke ujung yang lulus di perangkat keras + EMQX Cloud + Azure dicatat tersendiri:
1. **T-OTA-02 (Penolakan Hash Firmware Salah — `END_TO_END_BROKER`):** Kampanye `ota-ebd85331` (2026-12-17 12:14 UTC), `367/367` potongan ditulis ke `ota_1`, `VERIFYING` mendeteksi ketidakcocokan SHA-256 → `FAILED (hash_tidak_cocok)` → `IDLE (kampanye_dibatalkan)`. Perangkat tetap berjalan pada `0.1.0` Slot `A`.
2. **T-OTA-06 (Penolakan Downgrade — `END_TO_END_BROKER`):** Diuji ulang fisik pada `0.2.0` Slot `B` (`ota-e2e-t06-downgrade`, 2026-12-17 14:30 UTC, menawarkan `0.1.0` `code = 1` dengan `allow_downgrade = false`) → ditolak langsung `OFFERED → FAILED (versi_turun) → IDLE` (`hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log`, melengkapi bukti historis `ota-e2111e1b`).
3. **T-OTA-03 (Unduhan Terputus — `END_TO_END_BROKER`):** Diuji fisik pada `0.2.0` Slot `B` (`ota-e2e-t03-timeout`, 2026-12-17 14:30–14:31 UTC, aliran dihentikan setelah potongan `0/4`) → perangkat membatalkan unduhan dengan aman tanpa merusak slot aktif `0.2.0` Slot `B`, pulih ke `IDLE`, dan melanjutkan telemetri nyata di EMQX & Azure (`hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log`).
4. **T-OTA-07 (Potongan Ganda & Tak Berurutan — `END_TO_END_BROKER`):** Diuji fisik dalam kampanye `ota-e2e-v020-prod2` dengan mengirim duplikat `seq=0` (2x) dan urutan terbalik (`seq=2` sebelum `seq=1`) lewat EMQX Cloud → seluruhnya di-ACK idempoten, SHA-256 `870.400 B` di SPI Flash cocok 100%, dan boot `0.2.0` lulus `CONFIRMED` (`hasil/uji_fisik_ota_T-OTA-01.log`).
5. **T-OTA-05 (Hardware Watchdog `TIMG1` MWDT Hang & Rollback — `END_TO_END_BROKER`):** Diuji fisik pada `2026-12-20 17:03–17:08 UTC` (`ota-e2e-v040-wdthang2`, `426/426` potongan `871.088 B`, citra `0.4.0-wdthang` dengan `--features uji-watchdog-hang`, `wdt_ms=20000`) → macet saat `PendingVerify` → reset hardware `rst:0x8 (TG1WDT_SYS_RST)` setelah 22 detik → penjaga awal boot `[OTA-WDT]` (`if pending_verify && reset == "watchdog"`) menandai `otadata = Invalid` & reset → bootloader kembali otomatis ke `0.2.0` Slot `B` (`0x320000`), pulih, dan terkonfirmasi `online` di Azure `/api/devices` (`hasil/uji_fisik_ota_T-OTA-05_watchdog.log`).

---

## 5. Butir Terbuka, Penanggung Jawab, dan Keterbatasan

| Butir Terbuka | Penanggung Jawab | Tindakan Lanjutan |
|---|---|---|
| Ekspor kueri baris permanen Cosmos DB untuk `msg_seq 284..2000` (menutup **I2**) | Kelas 5C Kel 9 | Ekspor jumlah baris tersimpan untuk sesi `2026-12-20 17:28:50Z–17:59:00Z` (`boot_id=0b8764c9`) untuk dicocokkan terhadap `1.717` pesan unik 5A. |
| Laporan PDF otomatis + `stat.json` periode I2–I4 untuk menutup **I5** | Kelas 5C Kel 9 | Minta 5C menjalankan rantai `laporan_otomatis/` atas data Cosmos DB nyata (`synthetic = false`) lalu cocokkan angka bersama 5A. |
| Skenario hentikan broker pada **I6** | Keterbatasan SaaS (EMQX Cloud) | Sudah dicatat jujur; reset paksa & putus-sambung Wi-Fi sudah diukur lengkap di `hasil/uji_fisik_ketahanan_I6.log`. |
| Mode `live` (A8 / T-LIV-01) | Ruang lingkup `replay-only` | Tidak dijalankan karena penugasan tidak menggunakan sensor gas & ADC eksternal; tidak diklaim sebagai lulus. |

---

## 6. Status Pengesahan

*Dokumen ini direkonsiliasi secara jujur terhadap bukti pengujian aktual hingga `2026-12-20`. Kolom tanda tangan/pengesahan akhir diisi bersama perwakilan kedua kelompok setelah seluruh butir terbuka di atas ditinjau bersama.*

| Perwakilan Kelas 5A (Kelompok 8) | Perwakilan Kelas 5C (Kelompok 9) |
|---|---|
| Khusnul Khuluq Ahmada (`2042241001`) | Melodya Sembiring (`2042241034`) |
| Galen Zahid Wajendra (`2042241044`) | Rizky Wahyu Putra (`2042241049`) |
| | Rahma Aprillia Putri (`2042241063`) |
| *Status: Menunggu verifikasi bersama revisi pasca-audit* | *Status: Menunggu verifikasi bersama revisi pasca-audit* |
