# Kontrak Manifes dan Protokol OTA — v1.0 (Disahkan Bersama 5A Kel 8 & 5C Kel 9)

- **Versi Kontrak:** `1.0`
- **Status:** Disahkan dan terverifikasi integrasi ujung ke ujung (I3–I4, T-OTA-02, T-OTA-06) pada `2026-12-17`
- **Kelas 5A:** Kelompok 8 — Khusnul Khuluq Ahmada (`2042241001`), Galen Zahid Wajendra (`2042241044`) (ESP32-S3 Flash 16 MB, Jalur A: `esp-hal` `no_std`, Mode `replay`)
- **Kelas 5C:** Kelompok 9 — Melodya Sembiring (`2042241034`), Rizky Wahyu Putra (`2042241049`), Rahma Aprillia Putri (`2042241063`) (EMQX Cloud TLS `8883`, Backend Rust + Azure Cosmos DB)
- **Rujukan:** Bagian 10 dan Lampiran B Dokumen Penugasan Kolaboratif Teknologi IoT

---

## 1. Manifes OTA (`ota/offer`, 5C → 5A, QoS 1)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-202612-01",
  "device_id": "g08-b01",
  "ts": "2026-12-11T08:30:00Z",
  "fw_version": "0.2.0",
  "fw_version_code": 2,
  "fw_sha256": "<sha256-biner-firmware-64-hex>",
  "fw_size_byte": 120000,
  "chunk_size_byte": 2048,
  "chunk_count": 59,
  "chunk_encoding": "base64",
  "min_fw_version_code": 1,
  "allow_downgrade": false,
  "timeout_unduh_s": 120,
  "timeout_self_test_s": 30
}
```
*(Nilai di atas bersifat **ilustratif**. Ukuran `chunk_size_byte = 2048` dipilih agar hasil sandi base64 ±2732 byte + header JSON tetap berada di bawah batas muatan 4096 byte pada Kontrak MQTT V6.)*

### Pemeriksaan Wajib di Sisi Perangkat (5A)
1. `fw_version_code` harus `>` versi berjalan (kecuali `allow_downgrade == true`). Bila tidak → `FAILED` (`versi_turun`).
2. `fw_version_code` berjalan harus `>= min_fw_version_code`. Bila tidak → `FAILED` (`manifes_tidak_sah`).
3. `fw_size_byte` harus `<= 3145728` byte (ukuran slot `ota_0`/`ota_1` = 3 MB pada `firmware/partisi.csv`). Bila melampaui → `FAILED` (`ukuran_melebihi_slot`) tanpa menghapus slot pasif.
4. Setelah seluruh `chunk_count` potongan diterima, `SHA-256` seluruh biner di slot pasif harus cocok dengan `fw_sha256`. Bila tidak → `FAILED` (`hash_tidak_cocok`).

---

## 2. Muatan Potongan (`ota/chunk`, 5C → 5A, QoS 1)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-202612-01",
  "device_id": "g08-b01",
  "seq": 0,
  "total": 59,
  "data": "<potongan-biner-base64>",
  "chunk_sha256": "<sha256-potongan-mentah>"
}
```

- **Penulisan Idempoten (Wajib — T-OTA-07):** perangkat menulis ke *offset* `seq * chunk_size_byte` di slot pasif, bukan menumpuk secara sekuensial. Potongan ganda atau datang tidak berurutan tetap menghasilkan biner utuh dengan hash cocok.

---

## 3. Muatan Status (`ota/status`) dan Konfirmasi (`ota/ack`, 5A → 5C, QoS 1)

### 3.1 `ota/status`
Memuat medan bersama (`schema_version`, `device_id`, `msg_id`, `ts`, `ts_sync`, `uptime_ms`) ditambah:
`campaign_id`, `state`, `state_sebelumnya`, `alasan`, `chunk_diterima`, `chunk_total`, `fw_version_berjalan`, `fw_version_sasaran`, `slot_aktif`, `slot_sasaran`.

### Sepuluh Keadaan Wajib (Gambar 10.1 & Tabel B.2)
| `state` | Nilai `alasan` yang diizinkan |
|---|---|
| `IDLE` | `null`, `kampanye_selesai`, `kampanye_dibatalkan` |
| `OFFERED` | `null` |
| `DOWNLOADING` | `null` |
| `VERIFYING` | `null` |
| `READY_TO_BOOT` | `null` |
| `REBOOTING` | `null` |
| `SELF_TEST` | `null` |
| `CONFIRMED` | `null`, `rollback_selesai` |
| `FAILED` | `manifes_tidak_sah`, `versi_turun`, `ukuran_melebihi_slot`, `unduh_tidak_lengkap`, `hash_tidak_cocok`, `tulis_flash_gagal` |
| `ROLLED_BACK` | `self_test_gagal`, `self_test_timeout`, `boot_gagal_watchdog` |

### 3.2 `ota/ack`
```json
{
  "schema_version": "1.0",
  "device_id": "g08-b01",
  "msg_id": "g08-b01-ack-000000001",
  "ts": "2026-12-11T08:30:01Z",
  "ts_sync": true,
  "uptime_ms": 13500,
  "fw_version": "0.1.0",
  "mode": "replay",
  "synthetic": false,
  "campaign_id": "ota-202612-01",
  "seq": 0,
  "diterima": true,
  "chunk_hash_cocok": true
}
```

---

## 4. Uji Mandiri Setelah Boot (`SELF_TEST`, Lampiran B.4)

Firmware baru di slot pasif wajib melewati 3 pemeriksaan dalam tenggat `timeout_self_test_s` sebelum menerbitkan `CONFIRMED`:
1. **Kesehatan perangkat & partisi:** karena Kelompok 8 berjalan pada **mode `replay` tanpa sensor gas/ADC eksternal**, pemeriksaan ini memverifikasi integritas pembacaan flash/partisi aktif dan pembacaan sumber cuplikan `replay` berada dalam rentang wajar. *(Dicatat eksplisit sebagai penyesuaian mode `replay`.)*
2. **Inferensi benar:** menjalankan inferensi atas 1 vektor acuan D2 yang ditanam di firmware dan memastikan label & skornya cocok dengan keluaran acuan dalam ambang yang ditetapkan.
3. **Jaringan terbentuk:** sambungan Wi-Fi + MQTT terbentuk dan minimal 1 pesan `ota/status` (`SELF_TEST` → `CONFIRMED`) berhasil diterbitkan.

Bila salah satu gagal atau tenggat habis, perangkat menerbitkan `ROLLED_BACK` (atau dipicu pengawas waktu / *watchdog*) dan kembali ke slot lama.

---

## 5. Tata Letak Slot Partisi A/B (`firmware/partisi.csv`)

Mengacu pada Flash **16 MB** ESP32-S3:
- `nvs`: `0x9000` (24 KiB)
- `otadata`: `0xF000` (8 KiB)
- `phy_init`: `0x11000` (4 KiB)
- `ota_0` (**Slot A**): `0x20000`, ukuran `0x300000` (**3 MiB**)
- `ota_1` (**Slot B**): `0x320000`, ukuran `0x300000` (**3 MiB**)
- `storage` (SPIFFS/data): `0x620000`, ukuran `0x200000` (**2 MiB**)

---

## 6. Riwayat Versi Kontrak

| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0-draf | 2026-12-11 | 5A (Kel 8) | Draf awal kontrak manifes & protokol OTA v1.0. |
| 1.0 | 2026-12-17 | 5A (Kel 8) & 5C (Kel 9) | Pengesahan final dan verifikasi OTA ujung ke ujung (`0.1.0 -> 0.2.0`, slot `A -> B`, `T-OTA-02`, `T-OTA-06`). |
| 1.0 (verifikasi lanjut) | 2026-12-20 | 5A (Kel 8) | Penutupan seluruh `7/7` skenario OTA fisik di ESP32-S3 (`T-OTA-01..07`), termasuk `T-OTA-04` (`self_test_gagal`) dan `T-OTA-05` (`TG1WDT_SYS_RST` + penjaga awal boot `[OTA-WDT]`). |
