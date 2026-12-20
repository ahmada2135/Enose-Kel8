# Kontrak Topik dan Muatan MQTT — v1.0 (Disahkan Bersama 5A Kel 8 & 5C Kel 9)

- **Versi Kontrak:** `1.0`
- **Status:** Disahkan dan terverifikasi integrasi ujung ke ujung (I1–I6) pada `2026-12-17`
- **Kelas 5A:** Kelompok 8 — Khusnul Khuluq Ahmada (`2042241001`), Galen Zahid Wajendra (`2042241044`) (Tugas P2 — Dataset D2: Klasifikasi 6 Gas, Mode `replay`)
- **Kelas 5C:** Kelompok 9 — Melodya Sembiring (`2042241034`), Rizky Wahyu Putra (`2042241049`), Rahma Aprillia Putri (`2042241063`) (EMQX Cloud TLS `8883`, Backend Rust + Azure Cosmos DB)
- **Rujukan:** Lampiran A Dokumen Penugasan Kolaboratif Teknologi IoT

> **Aturan Perubahan:** Setelah ditandatangani pada M2, perubahan pada nama topik, nama medan, satuan, atau tipe data wajib melalui usulan perubahan tertulis yang disetujui perwakilan kedua kelas dan dicatat pada bagian Riwayat Versi.

---

## 1. Pola Topik dan Pengenal

```text
iot5/{tenant}/{device_id}/{kategori}/{subtopik}
```

| Komponen | Nilai / Aturan | Keterangan |
|---|---|---|
| `iot5` | Tetap | Awalan seluruh mata kuliah. |
| `{tenant}` | `kel08` *(disahkan bersama 5C Kel 9)* | Huruf kecil, angka, tanda hubung. |
| `{device_id}` | `g08-b01` *(disahkan bersama 5C Kel 9)* | Unik per papan ESP32-S3, tidak dipakai ulang. |
| `{kategori}` | `telemetry`, `event`, `ota`, `state` | Tidak boleh ada kategori lain tanpa usulan tertulis. |

### Daftar Topik Lengkap

| Subtopik | Penerbit | QoS | Retained | Laju Maksimum |
|---|---|---:|---|---|
| `telemetry/inference` | 5A | 1 | tidak | `1 pesan/detik` |
| `telemetry/raw` | 5A | 0 | tidak | `5 pesan/detik` *(opsional pada mode replay)* |
| `telemetry/health` | 5A | 1 | tidak | `1 pesan/menit` *(atau `1/30 detik` saat demo)* |
| `event/alarm` | 5A | 1 | tidak | Dipicu kejadian, jeda minimum `10 detik` |
| `ota/status` | 5A | 1 | tidak | Dipicu transisi keadaan mesin OTA |
| `ota/ack` | 5A | 1 | tidak | `1 pesan per potongan` |
| `ota/offer` | 5C | 1 | tidak | Dipicu kampanye OTA |
| `ota/chunk` | 5C | 1 | tidak | `20 pesan/detik` |
| `state/online` | 5A | 1 | **ya** | Saat sambung (`boot`), putus normal (`shutdown`), dan LWT (`will`) |

---

## 2. Medan Muatan Bersama (Wajib di Setiap Pesan JSON UTF-8)

| Medan | Tipe | Keterangan |
|---|---|---|
| `schema_version` | `string` | `"1.0"`. Penerima menolak versi tak dikenal ke surat mati. |
| `device_id` | `string` | Harus sama persis dengan `{device_id}` pada topik. |
| `msg_id` | `string` | Unik per perangkat, format implementasi `{device_id}-{boot_id:08x}-{kategori}-{seq:06d}` (mis. `g08-b01-0b8764c9-inf-000284`) agar tetap unik lintas reboot; kompatibel sebagai kunci deduplikasi QoS 1. |
| `ts` | `string` | Penanda waktu UTC ISO 8601 dengan `Z`, mis. `"2026-12-11T08:30:00Z"`. |
| `ts_sync` | `boolean` | `false` bila jam perangkat belum tersinkronisasi (SNTP). Platform memakai waktu terima saat `false`. |
| `uptime_ms` | `integer` | Lama perangkat hidup dalam milidetik (`>= 0`). |
| `fw_version` | `string` | Versi firmware aktif (SemVer), mis. `"0.1.0"`. |
| `mode` | `string` | `"replay"` atau `"live"`. Kelompok 8 menjalankan `"replay"`. |
| `synthetic` | `boolean` | `true` **hanya** untuk penerbit tiruan (`tools/penerbit_tiruan.py`) dan uji beban; `false` untuk data nyata dari papan. Platform **wajib** mengecualikan `synthetic: true` dari statistik laporan akhir. |

---

## 3. Spesifikasi Muatan per Topik

### 3.1 `telemetry/inference` (Tugas P2 — Klasifikasi 6 Gas D2)

Daftar kelas tetap (indeks `0` s.d. `5`):
`0: "etanol"`, `1: "etilena"`, `2: "amonia"`, `3: "asetaldehida"`, `4: "aseton"`, `5: "toluena"`.

```json
{
  "schema_version": "1.0",
  "device_id": "g08-b01",
  "msg_id": "g08-b01-inf-000000001",
  "ts": "2026-12-11T08:30:00Z",
  "ts_sync": true,
  "uptime_ms": 12500,
  "fw_version": "0.1.0",
  "mode": "replay",
  "synthetic": true,
  "model_id": "P2-v1",
  "model_sha256": "<sha256-berkas-bobot>",
  "tugas": "klasifikasi",
  "label": "etanol",
  "label_idx": 0,
  "skor": [0.72, 0.08, 0.05, 0.06, 0.05, 0.04],
  "nilai": null,
  "nilai_satuan": null,
  "latensi_inferensi_us": 420,
  "sumber_cuplikan": "D2:batch08:baris00001"
}
```
*(Contoh di atas bersifat **sintetis/ilustratif** untuk memperagakan format skema.)*

### 3.2 `telemetry/raw`
Opsional pada mode `replay` (tidak menggunakan sensor/ADC fisik). Jika diterbitkan saat uji, memuat medan bersama ditambah `kanal` (array string), `nilai_adc` (array integer, satuan `"LSB"`), `nilai_satuan` (`"LSB"`), `resistansi_kohm` (array float), `suhu_c` (`null`), `kelembapan_rh` (`null`).

### 3.3 `telemetry/health`
Medan tambahan wajib:
- `heap_bebas_byte` (`integer`, byte)
- `rssi_dbm` (`integer`, dBm)
- `reconnect_count` (`integer`)
- `publish_gagal_count` (`integer`)
- `reset_reason` (`string`, mis. `"power_on"`, `"software"`, `"watchdog"`)
- `slot_aktif` (`string`, `"A"` atau `"B"`)

### 3.4 `event/alarm`
Medan tambahan wajib:
- `jenis` (`string`): salah satu dari `"konsentrasi_tinggi"`, `"drift_terdeteksi"`, `"keyakinan_rendah"`, `"sistem_galat"`.
- `tingkat` (`string`): `"info"`, `"peringatan"`, atau `"kritis"`.
- `nilai_pemicu` (`number`)
- `ambang` (`number`)
- `pesan` (`string`, maks 128 karakter, hanya karakter ASCII aman; wajib disanitasi platform sebelum masuk templat laporan).

### 3.5 `state/online` (Retained + Last Will and Testament)
- Saat tersambung (retained): `"status": "online"`, `"alasan": "boot"`, `"slot_aktif": "A"`.
- Saat berhenti terkendali (retained): `"status": "offline"`, `"alasan": "shutdown"`, `"slot_aktif": "A"`.
- Pesan wasiat / LWT yang didaftarkan ke broker (retained): `"status": "offline"`, `"alasan": "will"`, `"slot_aktif": "A"`.

---

## 4. Aturan Validasi di Sisi Platform (5C)
- **V1:** Bukan JSON sah → surat mati (`json_tidak_sah`).
- **V2:** `schema_version != "1.0"` → surat mati (`versi_tidak_dikenal`).
- **V3:** Medan wajib hilang → surat mati (`medan_hilang:<nama_medan>`).
- **V4:** Tipe data tidak sesuai → surat mati (`tipe_salah`).
- **V5:** `device_id` muatan != `{device_id}` topik → surat mati (`id_tidak_cocok`).
- **V6:** Ukuran muatan > **`4096 byte`** → surat mati (`terlalu_besar`), tanpa diproses sebagian.
- **V7:** Pasangan `(device_id, msg_id)` duplikat → dibuang oleh batasan keunikan basis data, dicatat pada penghitung duplikat (bukan penolakan).
- **V8:** Nilai numerik di luar rentang wajar (mis. `skor` di luar `[0, 1]` atau `latensi_inferensi_us < 0`) → disimpan dengan penanda `di_luar_rentang`.

---

## 5. Keamanan dan Hak Akses (ACL)
- Kredensial unik per perangkat; tidak pernah di-commit ke repositori.
- Perangkat `g08-b01` hanya diizinkan:
  - **Publish:** `iot5/kel08/g08-b01/telemetry/#`, `event/#`, `state/online`, `ota/status`, `ota/ack`.
  - **Subscribe:** `iot5/kel08/g08-b01/ota/offer`, `iot5/kel08/g08-b01/ota/chunk`.
- Perangkat **dilarang** menerbitkan ke `ota/offer` dan `ota/chunk`.

---

## 6. Riwayat Versi Kontrak

| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0-draf | 2026-12-11 | 5A (Kel 8) | Draf awal kontrak MQTT v1.0 untuk P2 (Dataset D2, mode `replay`). |
| 1.0 | 2026-12-17 | 5A (Kel 8) & 5C (Kel 9) | Pengesahan kontrak & verifikasi integrasi ujung ke ujung (`I1`, `T-ING-01..05`, `T-MQTT-04`, LWT, TLS 1.3 + CA `DigiCert Global Root CA`, format `msg_id` menyertakan `boot_id` 8-hex lintas reboot). |
| 1.0 (verifikasi lanjut) | 2026-12-20 | 5A (Kel 8) | Rekaman sesi kontinu `I2` (`30,17 mnt`, `1.717/1.717` pesan unik, `0` hilang) dan uji ketahanan `I6` (reset paksa, LWT, putus Wi-Fi). |
