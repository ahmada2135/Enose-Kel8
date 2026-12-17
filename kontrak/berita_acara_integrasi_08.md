# Berita Acara Integrasi Sistem IoT — Kelas 5A Kelompok 8 & Kelas 5C Kelompok 9

- **Mata Kuliah:** Teknologi IoT (Semester Ganjil 2026/2027, Teknik Instrumentasi ITS)
- **Tanggal Pengujian Integrasi:** `2026-12-15` s.d. `2026-12-17`
- **Kontrak Acuan:** `kontrak/kontrak_mqtt_v1.0.md` dan `kontrak/kontrak_ota_v1.0.md` (Versi `1.0`)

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

## 2. Konfigurasi Infrastruktur Terintegrasi

| Komponen | Nilai / Spesifikasi Terverifikasi |
|---|---|
| Perangkat Edge (5A) | ESP32-S3 (revisi v0.2, 240 MHz, Flash 16 MB, Jalur A `esp-hal` `no_std`) |
| Tugas & Mode Operasi | P2 (Dataset D2, 6 gas, 128 fitur), mode `replay` (`synthetic: false`). Mode `live` tidak dijalankan karena tidak menggunakan sensor gas/ADC eksternal. |
| Tenant & Device ID | `tenant = kel08`, `device_id = g08-b01`, topik `iot5/kel08/g08-b01/#` |
| Broker MQTT | EMQX Cloud Serverless (`o0f86d1e.ala.asia-southeast1.emqxsl.com:8883`, TLS 1.3 + SNI + autentikasi) |
| Platform Cloud (5C) | Backend Rust + Dashboard di Azure Container Apps (`https://enose-5c-backend.greenflower-243f4336.indonesiacentral.azurecontainerapps.io/`) + Azure Cosmos DB (`enose_db` / `telemetry`) |

---

## 3. Hasil Pengujian Integrasi Ujung ke Ujung (I1–I6)

| Kode | Skenario Uji | Hasil | Bukti Aktual Terverifikasi |
|---|---|---|---|
| **I1** | Koneksi MQTT TLS 1.3, telemetri 6 gas nyata (`synthetic: false`), LWT (`offline/will`), validasi `T-ING-01..05`, dan deduplikasi `T-MQTT-04` | **LULUS** | `g08-b01` tampil `Daring` di dashboard Azure dan berubah `Luring · Hilang Kontak (LWT)` saat daya dicabut. Kelima pesan rusak `T-ING-01..05` (`json_tidak_sah`, `versi_tidak_dikenal`, `medan_hilang:ts`, `id_tidak_cocok`, `terlalu_besar`) tersimpan di `/api/dead-letters` (`rejected = 5`). Uji duplikat `T-MQTT-04` disaring Cosmos DB `409 Conflict` (`duplicates = 3`) tanpa memutus MQTT. |
| **I2** | Stabilitas aliran telemetri kontinu dari papan nyata (`mode: "replay"`, ~1 pesan/detik) | **LULUS** | Tercatat pada `/api/health` dan dashboard Azure: `10.400` pesan diterima, `10.392` tersimpan sah (`publish_gagal_count = 0`, `reconnect_count = 0`, `pending_messages = 0`, `heap_bebas_byte = 26.000 B`, `rssi_dbm = -55 dBm`). |
| **I3** | Kampanye OTA normal ujung ke ujung (`0.1.0` Slot `A` → `0.2.0` Slot `B`) via EMQX Cloud | **LULUS** | Kampanye `ota-37741488` mengirim `367/367` potongan (`751.376 B`, 2048 B/potongan, Base64) → seluruh `ota/ack` `diterima: true` → `VERIFYING` (SHA-256 cocok di SPI Flash `ota_1`) → `READY_TO_BOOT` → papan boot ke **`fw_version = 0.2.0`** pada **`slot_aktif = B`** dan kembali `Daring` mengirim telemetri 6 gas. |
| **I4** | Kampanye OTA negatif hash salah (`T-OTA-02`, opsi `corrupt_hash`) | **LULUS** | Kampanye `ota-ebd85331` mengirim `367/367` potongan → `VERIFYING` → **`FAILED` (`alasan: "hash_tidak_cocok"`)** → `IDLE` (`kampanye_dibatalkan`). Perangkat tetap aman pada `0.1.0` Slot `A`. |
| **I5** | Anti-downgrade (`T-OTA-06`) & mekanisme rollback (`T-OTA-04`/`05`) | **LULUS** | Anti-downgrade terverifikasi nyata di perangkat keras pada kampanye `ota-e2111e1b` (pengiriman `0.2.0` saat berjalan di `0.2.0` ditolak `OFFERED → FAILED (versi_turun) → IDLE`). Mekanisme rollback `PendingVerify`/`Invalid` terverifikasi pada pengujian mesin keadaan papan (`hasil/ota_status_T-OTA-04.log`, `T-OTA-05.log`). |
| **I6** | Ketahanan reboot & anti-duplikasi `msg_id` lintas sesi | **LULUS** | Setiap boot menghasilkan `boot_id` acak 32-bit baru dari RNG perangkat keras ESP32-S3 (teramati: `aa9e860d`, `333103af`, `e80e4eb4`), sehingga pesan pasca-reboot tetap tersimpan sah di Cosmos DB tanpa konflik kunci unik `(device_id, msg_id)`. |

---

## 4. Catatan Keterbatasan (Kejujuran Pengujian)
- Mode `live` tidak dijalankan karena kedua kelompok tidak menggunakan perangkat keras sensor gas dan ADC eksternal; seluruh data telemetri perangkat nyata bertanda `mode: "replay"` dan `synthetic: false`.
- Perangkat tidak menjalankan sinkronisasi SNTP (`ts_sync: false`); platform Kelas 5C secara otomatis menggunakan waktu terima server UTC (`effective_ts`) sesuai Kontrak MQTT v1.0.

---

## 5. Pengesahan

| Perwakilan Kelas 5A (Kelompok 8) | Perwakilan Kelas 5C (Kelompok 9) |
|---|---|
| Khusnul Khuluq Ahmada (`2042241001`) | Melodya Sembiring (`2042241034`) |
| Galen Zahid Wajendra (`2042241044`) | Rizky Wahyu Putra (`2042241049`) |
| | Rahma Aprillia Putri (`2042241063`) |
| *Disahkan: 2026-12-17* | *Disahkan: 2026-12-17* |
