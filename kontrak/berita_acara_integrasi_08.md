# Berita Acara Integrasi Sistem IoT — Kelas 5A Kelompok 8 & Kelas 5C Kelompok 9

- **Mata Kuliah:** Teknologi IoT (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS)
- **Periode Pengujian Integrasi Tercatat:** `2026-12-15` s.d. `2026-12-17`
- **Kontrak Acuan:** `kontrak/kontrak_mqtt_v1.0.md` dan `kontrak/kontrak_ota_v1.0.md` (Versi `1.0`)
- **Rujukan Definisi I1–I6:** Gambar 13.1 & Tabel C.3 Panduan Penugasan Teknologi IoT 5A & 5C
- **Commit Bukti Integrasi Historis:** `e8d85cc7f93220c98ec91d96545a162f94e99bb5` *(revisi pasca-audit P0 telah dikompilasi dan menunggu uji ulang fisik ketika papan ESP32-S3 tersambung kembali)*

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
| Hash Firmware Produksi Pasca-Audit P0 | ELF SHA-256: `78bf44e02ebd3861058599eea34a8033976b9d08fa570306976f294a445e12e0` (`870.352 B` app `.bin`, `27,67%` slot 3 MiB, fitur `tls-verify` aktif, `uji-m5m6` destruktif dinonaktifkan) |

---

## 3. Hasil Uji Integrasi Ujung ke Ujung (Sesuai Definisi Resmi I1–I6, Tabel C.3)

| Kode | Definisi Resmi (Tabel C.3) | Status | Ringkasan Bukti Aktual & Selisih / Keterbatasan |
|---|---|---|---|
| **I1** | Kontrak diperiksa silang; satu muatan contoh diterbitkan 5A dan diurai 5C | **PASS** | Muatan `state/online`, `telemetry/inference`, `telemetry/health`, `ota/status`, dan `ota/ack` dari papan `g08-b01` diurai dan disimpan sah oleh backend Rust 5C di Azure Cosmos DB. Uji validasi `T-ING-01..05` menghasilkan 5/5 catatan pada `/api/dead-letters` (`json_tidak_sah`, `versi_tidak_dikenal`, `medan_hilang:ts`, `id_tidak_cocok`, `terlalu_besar`); uji `T-MQTT-04` menyaring duplikat via Cosmos DB `409 Conflict` (`duplicates = 3`). |
| **I2** | Telemetri papan nyata `>= 30 menit`; jumlah pesan terbit 5A dibandingkan baris tersimpan 5C; selisih dijelaskan | **PARTIAL** | Pada sisi 5C (`/api/health`, 2026-12-17 19:29 WIB) tercatat `10.400` pesan diterima, `10.392` baris valid tersimpan, `5` ditolak (uji `T-ING-01..05`), `3` duplikat (uji `T-MQTT-04`), serta `publish_gagal_count = 0` & `reconnect_count = 0` pada `g08-b01` (selisih `10.400 - 10.392 = 8` berasal tepat dari `5` pesan uji rusak + `3` duplikat uji). **Alasan `PARTIAL`:** pencatatan penghitung terbit sisi 5A dengan penanda waktu awal–akhir untuk satu sesi kontinu `>= 30 menit` belum direkam dalam berkas log terpisah yang dipasangkan dengan ekspor DB 5C. |
| **I3** | Kampanye OTA berhasil (`CONFIRMED`); dasbor menampilkan versi baru; telemetri berlanjut | **PASS** *(historis `e8d85cc`)* | Kampanye `ota-37741488` mengirim `367/367` potongan (`751.376 B`) ke `g08-b01` → seluruh `ota/ack` `diterima: true` → `VERIFYING` (SHA-256 cocok di `ota_1`) → `READY_TO_BOOT` → perangkat berpindah ke **`fw_version = 0.2.0`** pada **`slot_aktif = B`** dan kembali `Daring` mengirim telemetri 6 gas di dashboard Azure. *(Catatan: transisi `CONFIRMED` pasca-reboot dengan persistensi `campaign_id` dan `tls-verify` telah diperbaiki pada kode pasca-audit P0 dan siap diuji ulang saat papan terhubung.)* |
| **I4** | Kampanye OTA gagal + **`ROLLED_BACK`**; firmware lama kembali berfungsi; dasbor melaporkan kegagalan | **PARTIAL** | Uji negatif OTA ujung ke ujung yang telah lulus pada perangkat keras + Azure meliputi **T-OTA-02** (`ota-ebd85331`, `367/367` potongan → `FAILED: hash_tidak_cocok`, tetap aman di `0.1.0` Slot `A`) dan **T-OTA-06** (`ota-e2111e1b`, anti-downgrade `0.2.0 → 0.2.0` → `FAILED: versi_turun`). Mekanisme `ROLLED_BACK` telah diverifikasi pada mesin keadaan papan (`hasil/ota_status_T-OTA-04.log`, `T-OTA-05.log`) serta diimplementasikan penuh dengan *watchdog* `TIMG1`, persistensi partisi `storage`, dan fitur `--features uji-rollback-gagal`. **Alasan `PARTIAL`:** eksekusi fisik *rollback* ujung ke ujung melalui broker nyata (`0.2.0` → citra `uji-rollback-gagal` → `ROLLED_BACK` kembali ke `0.2.0`) belum dijalankan saat papan sedang tidak terhubung. |
| **I5** | Laporan PDF otomatis 5C atas periode I2–I4; angka cocok; data sintetis tersaring | **BLOCKED** *(Dependency 5C)* | Pembangkitan laporan PDF otomatis dari Azure Cosmos DB adalah tanggung jawab Kelas 5C Kelompok 9. Hingga tanggal audit `2026-12-17`, berkas PDF otomatis beserta `stat.json` periode I2–I4 dari 5C belum diterima untuk verifikasi silang. |
| **I6** | Uji ketahanan: jaringan diputus, broker dimatikan, papan dimatikan paksa; lama pemulihan & data hilang tercatat | **PARTIAL** | Dua mekanisme ketahanan telah terverifikasi nyata: (a) cabut daya papan memicu LWT broker (`Luring · Hilang Kontak (LWT)` di dashboard Azure); (b) reboot papan menghasilkan `boot_id` acak 32-bit baru (`aa9e860d` → `333103af` → `e80e4eb4`) sehingga telemetri pulih tanpa bentrok kunci unik Cosmos DB. **Alasan `PARTIAL`:** pengukuran waktu pemulihan (detik) dan jumlah pesan hilang secara formal untuk ketiga skenario gangguan (putus Wi-Fi, hentikan broker EMQX, dan cabut daya paksa) belum direkam dalam log berstempel waktu. |

---

## 4. Bukti Pengujian OTA Tambahan yang Lulus Ujung ke Ujung (Di Luar Pemetaan I4/I5)

Agar tidak mencampuradukkan pemetaan I1–I6, dua pengujian OTA ujung ke ujung yang lulus di perangkat keras + EMQX Cloud + Azure dicatat tersendiri:
1. **T-OTA-02 (Penolakan Hash Firmware Salah — `END_TO_END_BROKER`):** Kampanye `ota-ebd85331` (2026-12-17 12:14 UTC), `367/367` potongan ditulis ke `ota_1`, `VERIFYING` mendeteksi ketidakcocokan SHA-256 → `FAILED (hash_tidak_cocok)` → `IDLE (kampanye_dibatalkan)`. Perangkat tetap berjalan pada `0.1.0` Slot `A`.
2. **T-OTA-06 (Penolakan Downgrade — `END_TO_END_BROKER`):** Kampanye `ota-e2111e1b` (2026-12-17 12:26 UTC), penawaran `0.2.0` (`code = 2`, `allow_downgrade = false`) saat perangkat berjalan di `0.2.0` (`code = 2`) langsung ditolak pada tahap `OFFERED → FAILED (versi_turun) → IDLE`.

---

## 5. Butir Terbuka, Penanggung Jawab, dan Keterbatasan

| Butir Terbuka | Penanggung Jawab | Tindakan Lanjutan |
|---|---|---|
| Rekaman log terpasangan `>= 30 menit` (5A counter vs 5C DB) untuk menutup **I2** | 5A Kel 8 & 5C Kel 9 | Jalankan ESP32-S3 dengan firmware produksi pasca-audit selama 30 menit nonstop, catat counter `msg_seq`/PUBACK 5A dan bandingkan terhadap ekspor DB 5C. |
| Uji fisik *rollback* ujung ke ujung (`--features uji-rollback-gagal`) untuk menutup **I4** | 5A Kel 8 & 5C Kel 9 | Bangun citra `.bin` `v0.3.0` dengan `--features uji-rollback-gagal`, dorong lewat OTA Server 5C, catat `ROLLED_BACK` dan pemulihan otomatis ke `v0.2.0`. |
| Laporan PDF otomatis + `stat.json` periode I2–I4 untuk menutup **I5** | Kelas 5C Kel 9 | Minta 5C menjalankan rantai `laporan_otomatis/` atas data Cosmos DB nyata (`synthetic = false`) lalu cocokkan angka bersama 5A. |
| Pengukuran waktu pulih & pesan hilang 3-gangguan untuk menutup **I6** | 5A Kel 8 & 5C Kel 9 | Lakukan putus Wi-Fi, gangguan broker, dan cabut daya paksa secara berurutan dengan pencatatan timestamp pemulihan. |
| Mode `live` (A8 / T-LIV-01) | Ruang lingkup `replay-only` | Tidak dijalankan karena penugasan tidak menggunakan sensor gas & ADC eksternal; tidak diklaim sebagai lulus. |

---

## 6. Status Pengesahan

*Dokumen ini direkonsiliasi secara jujur terhadap bukti pengujian aktual hingga `2026-12-17`. Kolom tanda tangan/pengesahan akhir diisi bersama perwakilan kedua kelompok setelah seluruh butir terbuka di atas ditinjau bersama.*

| Perwakilan Kelas 5A (Kelompok 8) | Perwakilan Kelas 5C (Kelompok 9) |
|---|---|
| Khusnul Khuluq Ahmada (`2042241001`) | Melodya Sembiring (`2042241034`) |
| Galen Zahid Wajendra (`2042241044`) | Rizky Wahyu Putra (`2042241049`) |
| | Rahma Aprillia Putri (`2042241063`) |
| *Status: Menunggu verifikasi bersama revisi pasca-audit* | *Status: Menunggu verifikasi bersama revisi pasca-audit* |
