# Instruksi Pengerjaan Kelas 5C — Platform Cloud untuk Pasangan Kelas 5A (Kelompok 8)

Dokumen ini ditulis oleh **Kelas 5A Kelompok 8** (Khusnul Khuluq Ahmada, Galen Zahid Wajendra) untuk pasangan **Kelas 5C**.
Tujuannya: 5C dapat membangun platform (HiveMQ Cloud + Azure + backend Rust + frontend bebas) yang **langsung cocok** dengan ESP32-S3 milik 5A, sesuai *Panduan Penugasan IoT 5A & 5C* (disingkat **Panduan**).

> **Cara membaca dokumen ini.** Nomor bagian Panduan ditulis dalam kurung, misalnya (Panduan 9.3). Bagian bertanda **[PERLU VERIFIKASI]** adalah hal yang kami tidak bisa pastikan dari sini (misalnya batas paket gratis layanan cloud); cek sendiri di konsol atau dokumentasi resminya.
> Bagian 12 berisi **batasan firmware 5A saat ini** yang jujur kami tulis supaya 5C tidak menebak-nebak saat ada gejala aneh.

---

## 0. Ringkasan satu halaman

| Hal | Isi |
|---|---|
| Tugas 5C | Penerimaan data (validasi skema, surat mati, deduplikasi), basis data, dasbor, server OTA, statistik, laporan PDF otomatis (Panduan 11–12) |
| Broker | **HiveMQ Cloud**, port **8883 (TLS)**, wajib username + password |
| Cloud | **Azure** (basis data, hosting backend, penyimpanan biner firmware) |
| Backend | **Rust** (wajib) |
| Frontend | Bebas |
| Perangkat 5A | ESP32-S3, `device_id = g08-b01`, `tenant = kel08` (usulan, wajib disepakati) |
| Tugas model 5A | P2: klasifikasi 6 gas (dataset D2), mode `replay` |
| Tenggat penting | Presentasi integrasi **Jumat depan (18 Desember 2026)**; laporan 5A dan 5C **terpisah** |
| Pembeda 5C terhadap 5A | 5C: dasbor, platform, laporan otomatis. 5A: TinyML dan firmware |

**Urutan kerja yang disarankan:** (1) sepakati kontrak → (2) siapkan HiveMQ → (3) uji dengan `penerbit_tiruan.py` → (4) bangun ingestion + basis data → (5) dasbor → (6) OTA server → (7) laporan otomatis → (8) integrasi dengan papan nyata (I1–I6).

---

## 1. Alur sistem ujung ke ujung

```text
ESP32-S3 (5A)                HiveMQ Cloud                 Azure (5C)
  telemetry/inference  ───►  broker TLS :8883  ───►  [Ingestion Rust]
  telemetry/health                                      ├─ validasi skema JSON
  event/alarm                                           ├─ tolak → tabel surat_mati
  state/online (retained+LWT)                           ├─ duplikat → buang + hitung
  ota/status, ota/ack                                   └─ simpan → PostgreSQL
                                                                │
  ota/offer  ◄───────────  broker  ◄───────────  [Server OTA Rust] (registri + pemotong biner)
  ota/chunk  ◄───────────                                       │
                                                  [API Rust] ◄──┴──► [Dasbor / frontend]
                                                  [Laporan otomatis: SQL → stat.json → gnuplot → nilai.tex → pdflatex]
```

Prinsip penting (Panduan 11.1): pesan yang ditolak **tidak boleh dibuang diam-diam**, dan laporan membaca dari **basis data**, bukan dari aliran pesan.

---

## 2. Kesepakatan yang harus dipastikan lebih dulu (Milestone M2)

Sebelum menulis kode, kedua kelas menandatangani **kontrak v1.0** (Panduan 14.2, M2). Berkas dari 5A:

- `kontrak/kontrak_mqtt_v1.0.md`
- `kontrak/kontrak_ota_v1.0.md`
- `tools/penerbit_tiruan.py`

### 2.1 Yang harus 5C berikan ke 5A

| No | Data | Contoh / aturan |
|---|---|---|
| 1 | Nomor kelompok 5C | untuk dicatat di kontrak dan berita acara |
| 2 | `{tenant}` | huruf kecil, angka, tanda hubung. Usulan 5A: `kel08` |
| 3 | `{device_id}` | usulan 5A: `g08-b01` (tetap, unik, tidak dipakai ulang) |
| 4 | Host HiveMQ Cloud | mis. `xxxxxxxx.s1.eu.hivemq.cloud` (nama domain, bukan IP) |
| 5 | Port | `8883` (TLS) |
| 6 | Username + password **khusus perangkat** | dikirim lewat kanal pribadi, **jangan lewat repo/chat grup publik** |

5A memasukkan nilai itu ke berkas lokal `.env` (tidak masuk Git), lalu *build* dan *flash* ulang papan.

### 2.2 Yang harus 5C isi di kontrak

- Nomor kelompok 5C pada baris `Kelas 5C` di kedua berkas kontrak.
- Daftar nilai `jenis` pada `event/alarm` (Panduan A.3.4: "disepakati pada M2"). Usulan 5A: `konsentrasi_tinggi`, `drift_terdeteksi`, `keyakinan_rendah`, `sistem_galat`.
- Ukuran muatan maksimum: **4096 byte** (usulan 5A, sudah dipakai firmware).
- Perubahan setelah ditandatangani hanya lewat **usulan tertulis** dan dicatat di tabel riwayat versi (Panduan 1.5).

---

## 3. Langkah 1 — Siapkan HiveMQ Cloud

1. Buat cluster HiveMQ Cloud. Catat **hostname** dan port TLS **8883**.
2. Buat **kredensial terpisah** (Panduan 9.5: tiap perangkat punya kredensial sendiri):

| Kredensial | Dipakai oleh | Hak terbit (publish) | Hak langganan (subscribe) |
|---|---|---|---|
| `perangkat-g08-b01` | ESP32-S3 5A | `iot5/kel08/g08-b01/telemetry/#`, `iot5/kel08/g08-b01/event/#`, `iot5/kel08/g08-b01/state/online`, `iot5/kel08/g08-b01/ota/status`, `iot5/kel08/g08-b01/ota/ack` | `iot5/kel08/g08-b01/ota/offer`, `iot5/kel08/g08-b01/ota/chunk` |
| `platform-ingestion` | Layanan penerimaan 5C | tidak ada | `iot5/+/+/telemetry/#`, `iot5/+/+/event/#`, `iot5/+/+/state/#`, `iot5/+/+/ota/status`, `iot5/+/+/ota/ack` |
| `platform-ota` | Server OTA 5C | `iot5/+/+/ota/offer`, `iot5/+/+/ota/chunk` | `iot5/+/+/ota/status`, `iot5/+/+/ota/ack` |

   **Aturan keras (Panduan 17.2):** perangkat **tidak boleh** punya hak terbit ke `ota/offer` dan `ota/chunk`. Kalau tingkat layanan HiveMQ yang dipakai tidak mendukung pembatasan per topik, catat itu sebagai keterbatasan di laporan **[PERLU VERIFIKASI di konsol HiveMQ]**.

3. **Jangan memakai `client_id` yang sama dengan perangkat.** Papan 5A memakai `client_id = g08-b01`. Bila backend 5C memakai ID yang sama, broker akan memutus papan. Beri backend ID sendiri, misalnya `5c-ingestion-01` dan `5c-ota-01`.
4. Uji kredensial dengan klien MQTT biasa (MQTTX atau `mosquitto_sub`) **sebelum** menulis kode Rust. Contoh langganan uji:

```bash
mosquitto_sub -h <HOST>.hivemq.cloud -p 8883 -u platform-ingestion -P '<PASSWORD>' \
  --capath /etc/ssl/certs -t 'iot5/#' -v
```

   Di Windows, MQTTX lebih mudah karena tidak perlu mengurus berkas CA.

5. Kirim satu pesan dengan `penerbit_tiruan.py` dari 5A untuk memastikan jalur broker benar:

```bash
pip install paho-mqtt
python penerbit_tiruan.py --host <HOST>.hivemq.cloud --port 8883 --username perangkat-g08-b01 --password '<PASSWORD>' \
  --tenant kel08 --device-id g08-b01 --jumlah 10
```

   Skrip ini mengaktifkan TLS otomatis pada port 8883 dan mengirim `"synthetic": true`.

---

## 4. Langkah 2 — Siapkan Azure

Panduan **tidak mewajibkan** layanan Azure tertentu. Berikut susunan yang masuk akal; **cek harga dan kuota paket pelajar/gratis sendiri [PERLU VERIFIKASI]**.

| Kebutuhan | Pilihan Azure yang wajar |
|---|---|
| Basis data | Azure Database for PostgreSQL (Flexible Server). Alternatif murah: PostgreSQL dalam kontainer pada satu VM |
| Hosting backend Rust | Azure Container Apps, App Service (kontainer), atau satu Azure VM |
| Hosting frontend | Static Web Apps atau disajikan dari backend yang sama |
| Penyimpanan biner firmware | Azure Blob Storage, atau folder di VM beserta hash di basis data |
| Rahasia (password HiveMQ, DB) | Variabel lingkungan / Azure Key Vault. **Tidak** di repo |

Catatan penting untuk laporan otomatis: pembangkit PDF butuh **`pdflatex` dan `gnuplot` terpasang** di mesin tempat rantai laporan berjalan. Pada kontainer, pasang `texlive` secukupnya dan `gnuplot` di *image*. Pada VM, pasang lewat paket sistem.

Firewall: backend hanya perlu **keluar** ke HiveMQ (port 8883). Port masuk hanya untuk web/API (HTTPS).

---

## 5. Langkah 3 — Backend Rust

### 5.1 Struktur repo (wajib mengikuti Panduan Listing 15.2)

```text
IoT5_5C_<no>_M<n>/
├── README.md
├── platform/
│   ├── ingestion/          layanan langganan + penguraian (Rust)
│   ├── skema/muatan_v1.0.json   skema validasi muatan
│   ├── basisdata/skema.sql, basisdata/migrasi/
│   ├── dasbor/             frontend (bebas)
│   ├── ota_server/         registri, pembangkit manifes, pemotong biner (Rust)
│   └── laporan_otomatis/
│       ├── query/*.sql
│       ├── tools/agregasi.py statistik.py bangkit_nilai.py   (boleh Rust atau Python)
│       ├── gnuplot/*.gp
│       ├── templat/laporan.tex, templat/nilai_contoh.tex
│       └── jalankan.sh      satu perintah untuk seluruh rantai
├── hasil/
│   ├── penghitung_penerimaan.csv
│   ├── surat_mati_contoh.csv
│   ├── stat.json + stat.json.sha256
│   ├── dat/*.dat, gbr/*.pdf
│   ├── laporan_YYYYMMDD.pdf + .sha256
│   ├── registri_firmware.csv
│   └── bukti_dedup.log
├── dok/ (laporan.tex, laporan.pdf, referensi.bib, gnuplot/*.gp, dat/*.dat, tangkapan_dasbor/)
└── kontrak/ (kontrak_mqtt_v1.0.md, kontrak_ota_v1.0.md, berita_acara_integrasi_*.md)
```

### 5.2 Pustaka Rust yang disarankan

| Fungsi | Crate |
|---|---|
| Klien MQTT + TLS | `rumqttc` (dengan fitur `use-rustls`) |
| Server web/API | `axum` + `tokio` + `tower-http` |
| Basis data | `sqlx` (PostgreSQL) |
| JSON dan skema | `serde`, `serde_json`, `jsonschema` |
| Waktu | `chrono` |
| Hash dan base64 | `sha2`, `base64` |
| Log | `tracing` |

### 5.3 Layanan penerimaan (ingestion) — spesifikasi

**Koneksi**
- Host dan port dari variabel lingkungan, TLS aktif, username/password dari variabel lingkungan.
- `client_id` tetap (mis. `5c-ingestion-01`) dan **sesi persisten** (`clean_session = false`) agar pesan QoS 1 yang tiba saat layanan mati tetap diterima.
- Langganan (QoS 1): `iot5/+/+/telemetry/#`, `iot5/+/+/event/#`, `iot5/+/+/state/#`, `iot5/+/+/ota/status`, `iot5/+/+/ota/ack`.
- Sambung ulang otomatis dengan jeda bertahap.

**Alur untuk setiap pesan** (Panduan 11.2, A.4):

1. Ukuran > 4096 byte → surat mati, alasan `terlalu_besar`, **tanpa diurai sebagian** (V6).
2. Bukan JSON sah → `json_tidak_sah` (V1).
3. `schema_version` ≠ `"1.0"` → `versi_tidak_dikenal` (V2).
4. Validasi terhadap `skema/muatan_v1.0.json`. Medan wajib hilang → `medan_hilang:<nama>` (V3). Tipe salah → `tipe_salah` (V4).
5. `device_id` di muatan ≠ komponen topik → `id_tidak_cocok` (V5).
6. Nilai numerik dikonversi ke bilangan. Gagal konversi → surat mati (Panduan 11.5). Di luar rentang → simpan dengan penanda `di_luar_rentang` (V8).
7. Simpan. Bila melanggar kunci unik `(device_id, msg_id)` → **duplikat**: dibuang dan hanya menambah penghitung duplikat, **bukan** penolakan (V7).

**Tiga penghitung wajib** (per perangkat dan per jam): `diterima`, `ditolak`, `duplikat`. Keluarkan ke `hasil/penghitung_penerimaan.csv`.

**Surat mati** menyimpan: muatan utuh (teks mentah), alasan, penanda waktu terima, topik asal, dan versi skema yang diharapkan.

### 5.4 Perilaku perangkat 5A yang HARUS diketahui ingestion

Ini hasil membaca firmware 5A; abaikan satu saja dan terjadi penolakan massal:

| Hal | Perilaku nyata papan |
|---|---|
| `ts_sync` | **`false`** (belum ada SNTP). `ts` berisi `"1970-01-01T00:00:00Z"`. Platform **wajib memakai waktu terima server** untuk baris ini (Panduan A.3). **Jangan menolak** karena tahun 1970 |
| Waktu relatif | gunakan `uptime_ms` untuk urutan dalam satu sesi boot |
| `mode` | `"replay"` (tidak ada mode `live`: tugas ini tanpa sensor gas) |
| `synthetic` | papan mengirim `false`; `penerbit_tiruan.py` mengirim `true` |
| Tugas | **klasifikasi**: `nilai` dan `nilai_satuan` bernilai **`null`**. Skema harus mengizinkan `null` |
| `label` | salah satu `etanol`, `etilena`, `amonia`, `asetaldehida`, `aseton`, `toluena`; `label_idx` 0–5 |
| `skor` | larik **6** bilangan desimal, `[0,1]`, jumlah ≈ 1 |
| `sumber_cuplikan` | teks seperti `D2:replay:042` (huruf, angka, titik dua) |
| Laju | `telemetry/inference` **1 pesan/detik**; `telemetry/health` tiap ±30 detik; ada `PINGREQ` keep-alive tiap ±15 detik |
| QoS | semua terbit QoS 1; `state/online` QoS 1 + **retained** |
| Ukuran | muatan inferensi ±525 byte |
| `msg_id` | bentuk `g08-b01-inf-000000001`, `g08-b01-hlth-…`, `g08-b01-state-…`, `g08-b01-ota-…`. **Perlakukan sebagai teks buram**, jangan di-*parse* |
| Pembersihan | `event/alarm.pesan` harus dibersihkan platform sebelum ditampilkan (Panduan A.3.4) |

### 5.5 Skema basis data (contoh PostgreSQL, boleh diubah dengan alasan yang dicatat)

```sql
-- basisdata/skema.sql
CREATE TABLE perangkat (
  device_id     TEXT PRIMARY KEY,
  tenant        TEXT NOT NULL,
  terdaftar_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE telemetri_inference (
  id              BIGSERIAL PRIMARY KEY,
  device_id       TEXT NOT NULL REFERENCES perangkat(device_id),
  msg_id          TEXT NOT NULL,
  schema_version  TEXT NOT NULL,
  mode            TEXT NOT NULL CHECK (mode IN ('replay','live')),
  synthetic       BOOLEAN NOT NULL,
  ts_perangkat    TEXT,                  -- apa adanya dari perangkat
  ts_sync         BOOLEAN NOT NULL,
  ts_efektif      TIMESTAMPTZ NOT NULL,  -- = ts_terima bila ts_sync = false
  ts_terima       TIMESTAMPTZ NOT NULL DEFAULT now(),
  uptime_ms       BIGINT NOT NULL,
  fw_version      TEXT NOT NULL,
  label           TEXT,
  label_idx       SMALLINT,
  skor            DOUBLE PRECISION[],
  latensi_inferensi_us INTEGER,
  sumber_cuplikan TEXT,
  di_luar_rentang BOOLEAN NOT NULL DEFAULT FALSE,
  CONSTRAINT uq_inference UNIQUE (device_id, msg_id)     -- deduplikasi DI BASIS DATA
);
CREATE INDEX ix_inf_dev_waktu ON telemetri_inference (device_id, ts_efektif);
CREATE INDEX ix_inf_filter    ON telemetri_inference (synthetic, mode);

CREATE TABLE telemetri_health (
  id BIGSERIAL PRIMARY KEY, device_id TEXT NOT NULL, msg_id TEXT NOT NULL,
  mode TEXT NOT NULL, synthetic BOOLEAN NOT NULL, schema_version TEXT NOT NULL,
  ts_efektif TIMESTAMPTZ NOT NULL, ts_terima TIMESTAMPTZ NOT NULL DEFAULT now(),
  fw_version TEXT NOT NULL, heap_bebas_byte BIGINT, rssi_dbm INTEGER,
  reconnect_count INTEGER, publish_gagal_count INTEGER,
  reset_reason TEXT, slot_aktif TEXT,
  CONSTRAINT uq_health UNIQUE (device_id, msg_id)
);

CREATE TABLE kejadian_alarm (
  id BIGSERIAL PRIMARY KEY, device_id TEXT NOT NULL, msg_id TEXT NOT NULL,
  mode TEXT NOT NULL, synthetic BOOLEAN NOT NULL, schema_version TEXT NOT NULL,
  ts_efektif TIMESTAMPTZ NOT NULL, jenis TEXT NOT NULL, tingkat TEXT NOT NULL,
  nilai_pemicu DOUBLE PRECISION, ambang DOUBLE PRECISION, pesan TEXT,
  CONSTRAINT uq_alarm UNIQUE (device_id, msg_id)
);

-- PENTING: riwayat keadaan TIDAK boleh memakai UNIQUE(device_id,msg_id), lihat bagian 5.6
CREATE TABLE riwayat_keadaan (
  id BIGSERIAL PRIMARY KEY, device_id TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('online','offline')),
  alasan TEXT NOT NULL CHECK (alasan IN ('boot','shutdown','will')),
  slot_aktif TEXT, fw_version TEXT, ts_terima TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_keadaan ON riwayat_keadaan (device_id, ts_terima DESC);

CREATE TABLE surat_mati (
  id BIGSERIAL PRIMARY KEY, ts_terima TIMESTAMPTZ NOT NULL DEFAULT now(),
  topik TEXT NOT NULL, alasan TEXT NOT NULL, versi_skema_diharapkan TEXT NOT NULL,
  muatan_mentah TEXT NOT NULL
);

CREATE TABLE penghitung_penerimaan (
  device_id TEXT NOT NULL, jam TIMESTAMPTZ NOT NULL,
  diterima BIGINT NOT NULL DEFAULT 0, ditolak BIGINT NOT NULL DEFAULT 0,
  duplikat BIGINT NOT NULL DEFAULT 0, PRIMARY KEY (device_id, jam)
);

CREATE TABLE firmware_registri (
  id BIGSERIAL PRIMARY KEY, versi TEXT NOT NULL, kode_versi INTEGER NOT NULL,
  sha256 TEXT NOT NULL, ukuran_byte INTEGER NOT NULL, diunggah_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
  catatan TEXT, uji_gagal BOOLEAN NOT NULL DEFAULT FALSE,
  UNIQUE (versi), UNIQUE (sha256)
);

CREATE TABLE ota_kampanye (
  campaign_id TEXT PRIMARY KEY, device_id TEXT NOT NULL, firmware_id BIGINT REFERENCES firmware_registri(id),
  dimulai TIMESTAMPTZ NOT NULL DEFAULT now(), selesai TIMESTAMPTZ, hasil TEXT
);
CREATE TABLE ota_status_log (
  id BIGSERIAL PRIMARY KEY, campaign_id TEXT, device_id TEXT NOT NULL, state TEXT NOT NULL,
  state_sebelumnya TEXT, alasan TEXT, chunk_diterima INTEGER, chunk_total INTEGER,
  fw_version_berjalan TEXT, ts_terima TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

Alasan indeks (untuk dijelaskan di laporan, Panduan 11.3): kueri laporan dan dasbor selalu menyaring per `device_id` + rentang waktu, dan menyaring `synthetic`/`mode`.

### 5.6 Dua jebakan deduplikasi yang akan muncul bila tidak ditangani

1. **Pesan keadaan (`state/online`) bukan data deret waktu yang unik per `msg_id`.** Pesan wasiat (LWT) didaftarkan ke broker dengan isi **tetap**, jadi `msg_id` LWT selalu sama (`...-state-000000000`). Papan yang di-*reset* juga mengulang `...-state-000000001`. Jika kolom itu diberi `UNIQUE`, keadaan "hilang kontak" kedua dan seterusnya akan **dibuang sebagai duplikat** dan dasbor salah. Karena itu `riwayat_keadaan` **tanpa** kunci unik `msg_id`; simpan semua kejadian keadaan.
2. **`msg_id` papan dapat berulang setelah papan dihidupkan ulang** (penghitung dimulai lagi dari 1). Lihat bagian 12, butir B1: 5A akan menyesuaikan. Sampai itu selesai, saat menguji I6 (papan dimatikan paksa) **catat** bahwa pesan setelah boot ulang bisa terhitung duplikat, dan jangan menafsirkannya sebagai bug basis data.

### 5.7 API untuk dasbor (saran)

| Endpoint | Isi |
|---|---|
| `GET /api/perangkat` | daftar perangkat + keadaan (3 keadaan) + `fw_version` terakhir dari telemetri |
| `GET /api/inferensi?device_id=&dari=&sampai=` | deret waktu hasil inferensi (default saring `synthetic = false`) |
| `GET /api/ota/kampanye` | daftar kampanye + keadaan sekarang + potongan diterima + lama di keadaan itu |
| `GET /api/penerimaan` | laju masuk, ditolak, duplikat |
| `GET /api/alarm` | alarm aktif dan riwayat |
| `POST /api/ota/firmware` | unggah biner + versi + catatan (hitung SHA-256 di server) |
| `POST /api/ota/kampanye` | mulai kampanye ke satu `device_id` |

Lindungi endpoint tulis (unggah dan mulai kampanye) dengan autentikasi sederhana. Jangan tampilkan password broker di API maupun frontend.

---

## 6. Langkah 4 — Dasbor (D1–D6, Panduan 11.4)

| Kode | Wajib tampil | Sumber data |
|---|---|---|
| D1 | Daftar perangkat dengan **tiga keadaan**: *daring*, *luring terberitahu*, *hilang kontak* | `riwayat_keadaan` (lihat tabel di bawah) |
| D2 | Versi firmware berjalan, **dari telemetri** (bukan dari catatan unggahan) | `fw_version` pada `telemetri_inference` terakhir |
| D3 | Deret waktu hasil inferensi terakhir per perangkat + penyaring rentang waktu | `telemetri_inference` |
| D4 | Kemajuan OTA per perangkat: keadaan sekarang, potongan diterima/total, lama di keadaan itu; perangkat mandek terdeteksi | `ota_status_log` |
| D5 | Penghitung kesehatan penerimaan: laju masuk, laju penolakan, laju duplikat | `penghitung_penerimaan` |
| D6 | Alarm aktif dan riwayatnya | `kejadian_alarm` |

**Cara menentukan tiga keadaan** dari pesan `state/online` terakhir:

| `status` | `alasan` | Tampilkan sebagai |
|---|---|---|
| `online` | `boot` | Daring |
| `offline` | `shutdown` | Luring terberitahu |
| `offline` | `will` | **Hilang kontak** (sambungan putus paksa) |

Dasbor adalah alat operasional. **Angka di laporan harus berasal dari kueri SQL yang tersimpan**, bukan dari tampilan dasbor (Panduan 11.4). Tangkapan layar dasbor hanya boleh jadi bukti bahwa antarmuka ada.

---

## 7. Langkah 5 — Server OTA (Panduan 10, Lampiran B)

### 7.1 Tugas 5C

1. **Registri firmware:** simpan biner + metadata (versi, `kode_versi`, SHA-256, ukuran, tanggal unggah, catatan).
2. **Pembangkit manifes** → terbit ke `iot5/{tenant}/{device_id}/ota/offer` (QoS 1).
3. **Pemotong biner** → terbit ke `.../ota/chunk` (QoS 1) dengan pengendalian laju.
4. **Pemantauan** `ota/status` dan `ota/ack`; tampilkan di dasbor; deteksi perangkat mandek (misalnya tak ada transisi lebih lama dari tenggat).
5. **Riwayat kampanye**, termasuk yang **gagal** (T-OTS-03).

### 7.2 Manifes (`ota/offer`)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-202612-01",
  "device_id": "g08-b01",
  "ts": "2026-12-18T08:30:00Z",
  "fw_version": "0.2.0",
  "fw_version_code": 2,
  "fw_sha256": "<64 heksadesimal: SHA-256 SELURUH biner>",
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

Aturan:
- `chunk_count = ceil(fw_size_byte / chunk_size_byte)`.
- `fw_size_byte` **≤ 3.145.728** (slot OTA 3 MiB). Lebih besar → perangkat menolak (`ukuran_melebihi_slot`).
- `chunk_size_byte = 2048` supaya hasil base64 (±2732 B) + pembungkus JSON tetap **< 4096 B**.
- `fw_version_code` harus **lebih besar** dari versi yang berjalan, kecuali `allow_downgrade = true`.

### 7.3 Potongan (`ota/chunk`)

```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-202612-01",
  "device_id": "g08-b01",
  "seq": 0,
  "total": 59,
  "data": "<2048 byte biner dalam base64>",
  "chunk_sha256": "<SHA-256 potongan mentah (sebelum base64)>"
}
```

- `seq` mulai dari **0**. Perangkat menulis ke offset `seq × chunk_size_byte`, sehingga potongan ganda atau tidak berurutan **tidak merusak** hasil (T-OTA-07).
- Potongan terakhir boleh lebih pendek dari 2048 byte.
- Laju maksimum **20 pesan/detik**; beri jeda ≥ 50 ms antar potongan.
- Biner firmware berasal dari `espflash save-image`/berkas aplikasi ESP32-S3 yang **diberikan 5A**; 5C **tidak** membuat biner sendiri (lihat bagian 12, butir B3).

### 7.4 Status dan konfirmasi dari perangkat

`ota/status` memuat `campaign_id`, `state`, `state_sebelumnya`, `alasan`, `chunk_diterima`, `chunk_total`, `fw_version_berjalan`, `fw_version_sasaran`, `slot_aktif`, `slot_sasaran`.

Sepuluh nilai `state` yang **wajib dipahami persis** oleh platform:

`IDLE`, `OFFERED`, `DOWNLOADING`, `VERIFYING`, `READY_TO_BOOT`, `REBOOTING`, `SELF_TEST`, `CONFIRMED`, `FAILED`, `ROLLED_BACK`.

Nilai `alasan` yang mungkin: `manifes_tidak_sah`, `versi_turun`, `ukuran_melebihi_slot`, `unduh_tidak_lengkap`, `hash_tidak_cocok`, `tulis_flash_gagal`, `self_test_gagal`, `self_test_timeout`, `boot_gagal_watchdog`, `kampanye_selesai`, `kampanye_dibatalkan`.

Dasbor harus melaporkan **kegagalan sebagai kegagalan**: pada skenario gagal, perangkat berakhir `ROLLED_BACK` dan **tidak boleh** ditampilkan sebagai berhasil (I4).

### 7.5 Skenario OTA yang harus dijalankan bersama (Panduan 10.4)

| Kode | Skenario | Cara 5C memicunya |
|---|---|---|
| T-OTA-01 | Berhasil | kampanye normal versi lebih baru |
| T-OTA-02 | Hash salah | manifes dengan `fw_sha256` sengaja salah |
| T-OTA-03 | Unduhan terputus | hentikan pengiriman potongan di tengah |
| T-OTA-04 | Gagal uji mandiri | biner varian `-failtest` dari 5A |
| T-OTA-05 | Gagal boot | biner varian bermasalah dari 5A (papan harus bisa di-*flash* ulang lewat kabel) |
| T-OTA-06 | Penurunan versi | `fw_version_code` lebih rendah |
| T-OTA-07 | Potongan ganda | kirim `seq` yang sama dua kali |

**Jangan** pernah memasukkan biner `-failtest` ke registri yang dipakai kampanye normal; tandai dengan kolom `uji_gagal = TRUE`.

---

## 8. Langkah 6 — Statistik dan laporan PDF otomatis (Panduan 12)

### 8.1 Rantai yang wajib berjalan dengan SATU perintah

```text
1. Kueri (query/*.sql)          → periode, perangkat, saring synthetic=false
2. Agregasi                      → dat/*.dat
3. Statistik                     → hasil/stat.json (+ .sha256)
4. gnuplot                       → gbr/*.pdf  (satu .gp per gambar)
5. Nilai ke LaTeX                → nilai.tex  (\newcommand, dibangkitkan dari stat.json)
6. pdflatex -no-shell-escape     → laporan.pdf
7. Hash                          → laporan_YYYYMMDD.pdf.sha256
```

Aturan emas: **tidak ada angka yang diketik langsung ke `.tex`**. Angka PDF hanya dari `nilai.tex`, dan `nilai.tex` hanya dari `hasil/stat.json`.

### 8.2 Enam kelompok statistik wajib (Tabel 12.1)

| Kelompok | Isi |
|---|---|
| Kesehatan penerimaan | diterima, ditolak, duplikat per perangkat dan per jam; laju penolakan; tabel + grafik deret waktu |
| Ketersediaan perangkat | proporsi waktu daring; jumlah dan lama episode luring; tabel + diagram batang |
| Sebaran hasil inferensi | frekuensi tiap label per perangkat (klasifikasi 6 gas); histogram |
| Kelatenan ujung ke ujung | selisih penanda waktu perangkat dan waktu terima: median, p95, maksimum; grafik CDF. **Catatan:** papan 5A `ts_sync=false`, jadi selisih ini tidak dapat dihitung dari `ts`; pakai `uptime_ms` atau jelaskan keterbatasan ini di laporan |
| Kampanye OTA | per kampanye: sasaran, berhasil, gagal, rollback; lama rata-rata per keadaan; diagram waktu |
| Pembandingan antarperangkat | uji dengan asumsi dinyatakan + ukuran efek. Bila hanya ada satu perangkat, **nyatakan** bahwa pembandingan belum dapat dilakukan, jangan dipaksa |

Aturan uji hipotesis (Panduan 12.2): tulis hipotesis nol dan alternatif dengan kalimat lengkap, nyatakan asumsi dan apakah diperiksa, laporkan **ukuran efek + selang kepercayaan**, nyatakan jumlah pembandingan, dan **jangan menulis "signifikan" tanpa angka**.

### 8.3 Aturan gnuplot

- Terminal `pdfcairo` (bukan PNG). Setiap sumbu punya label dan satuan; legenda bila lebih dari satu deret.
- Bedakan deret dengan jenis garis/penanda, bukan hanya warna (terbaca saat dicetak hitam putih).
- Judul gambar lewat `\caption` di LaTeX, **bukan** di `.gp`. Berkas `.gp` **tidak** memuat angka hasil; angka hanya di `.dat`.
- Tiap gambar harus punya pasangan `.gp` + `.dat` (dinilai pada Mutu Dokumen).

### 8.4 Pencegahan penyuntikan templat (WAJIB, diuji: T-SEC-01..04)

Data dari perangkat **tidak pernah menjadi perintah** (Panduan 11.5, 17.4):

1. Nilai numerik dikonversi ke bilangan di platform; gagal → surat mati.
2. Nilai teks (nama perangkat, `pesan` alarm) disaring dengan **daftar karakter yang diizinkan** (mis. `[A-Za-z0-9 ._:-]`), bukan daftar larangan.
3. Berkas data gnuplot hanya kolom angka. Judul/label dari metadata platform sendiri.
4. Teks yang masuk ke LaTeX dilewatkan penyandi yang menetralkan karakter khusus (`\ { } $ & # ^ _ % ~`).
5. Jalankan `pdflatex` dengan **`-no-shell-escape`**, di direktori kerja sementara tersendiri, dengan **batas waktu**, lalu hapus direktori itu. Panggil proses lewat `std::process::Command` dengan **argumen terpisah** (bukan string perintah shell).
6. Uji dengan muatan yang sengaja berisi karakter LaTeX dan pola perintah shell, simpan log pembuktian.

### 8.5 Reproduktibilitas (Panduan 12.5)

Periode data adalah **parameter perintah**, halaman metadata memuat periode, waktu pembangkitan, versi perangkat lunak, jumlah baris yang dihitung, dan hash `stat.json`. Dua kali jalan atas periode sama harus menghasilkan `stat.json` yang sama. Simpan semua berkas perantara.

---

## 9. Langkah 7 — Pengujian wajib 5C (Lampiran C.2)

Isi kolom bukti dengan **nama berkas nyata**. Baris tanpa bukti dianggap belum selesai.

| Kode | Yang diuji | Bukti |
|---|---|---|
| T-ING-01 | Bukan JSON → `json_tidak_sah` | `hasil/surat_mati_contoh.csv` |
| T-ING-02 | Versi skema tak dikenal ditolak dan tercatat | `hasil/surat_mati_contoh.csv` |
| T-ING-03 | Medan wajib hilang ditolak, nama medan tercatat | `hasil/surat_mati_contoh.csv` |
| T-ING-04 | `device_id` muatan ≠ topik | `hasil/surat_mati_contoh.csv` |
| T-ING-05 | Muatan > 4096 B ditolak tanpa diproses sebagian | `hasil/surat_mati_contoh.csv` |
| T-MQTT-04 | **Deduplikasi QoS 1 dibuktikan**: putuskan jaringan di tengah sesi, lalu jumlah baris tersimpan = jumlah pesan unik terbit | `hasil/bukti_dedup.log` |
| T-DB-01 | Kunci unik ada **di basis data** | `basisdata/skema.sql` |
| T-DB-02 | `mode` dan `synthetic` tersimpan dan dipakai menyaring | kueri laporan + `stat.json` |
| T-DB-03 | Kueri agregasi berjendela waktu berjalan atas volume uji | `query/*.sql` + waktu eksekusi |
| T-DSH-01..03 | Tiga keadaan; versi dari telemetri; kemajuan OTA + deteksi mandek | tangkapan + rekaman |
| T-OTS-01..03 | Manifes lolos pemeriksaan perangkat; pemotongan konsisten; riwayat gagal tercatat | `hasil/registri_firmware.csv` |
| T-STA-01..03 | Enam kelompok statistik terisi; PDF cocok dengan hitungan manual; uji melaporkan asumsi dan ukuran efek | `hasil/stat.json`, perbandingan tertulis |
| T-REP-01..03 | Satu perintah; dua kali jalan statistik sama; halaman metadata | `jalankan.sh`, hash |
| T-SEC-01..04 | LaTeX khusus aman; pola shell tak dieksekusi; tanpa shell-escape; bebas kredensial | log + PDF |

**Cara membuktikan deduplikasi (T-MQTT-04) tanpa menunggu papan:** jalankan `penerbit_tiruan.py`, putuskan jaringan laptop di tengah, sambungkan lagi, lalu bandingkan (a) jumlah `msg_id` unik yang diterbitkan dengan (b) `SELECT count(*)` di tabel. Catat hasilnya di `bukti_dedup.log`.

---

## 10. Langkah 8 — Uji integrasi dengan papan 5A (I1–I6)

Dijalankan **berurutan**; tahap berikut tidak dimulai sebelum tahap sebelumnya terbukti (Panduan 13.3).

| Uji | Yang dilakukan | Yang dicatat |
|---|---|---|
| **I1** Kontrak | Bandingkan dokumen kontrak baris per baris. 5A menerbitkan satu muatan contoh, 5C menguraikannya di depan kedua kelompok | berita acara I1, perbedaan tafsir dan penyelesaiannya |
| **I2** Telemetri | Papan nyata menerbit ≥ **30 menit** kontinu. Platform menyimpan tanpa penolakan | jumlah terbit (sisi 5A, dari hitungan `msg_id`) vs baris tersimpan (sisi 5C), **selisih dijelaskan dengan angka** |
| **I3** OTA berhasil | 5C unggah versi baru, jalankan kampanye. Perangkat sampai `CONFIRMED`, dasbor menampilkan versi baru, telemetri lanjut | rekaman `ota/status` IDLE→CONFIRMED |
| **I4** OTA gagal | Biner uji-gagal. Perangkat `ROLLED_BACK`, kembali melayani telemetri versi lama, dasbor melaporkan **kegagalan** | rekaman status |
| **I5** Laporan PDF | Jalankan rantai laporan atas periode I2–I4. Angka cocok dengan hitungan manual atas `.dat`, data sintetis tersaring | PDF + perbandingan |
| **I6** Ketahanan | Putus jaringan di tengah sesi; matikan broker lalu hidupkan; matikan paksa papan | untuk tiap gangguan: apa yang terjadi, lama pulih, data yang hilang |

**Selisih jumlah pesan hampir selalu ada** (duplikat QoS 1, pesan tiba setelah jendela ditutup). Itu bukan kegagalan; yang dinilai adalah kemampuan **menjelaskan selisih dengan angka**.

### 10.1 Isi berita acara integrasi (satu berkas per sesi: `kontrak/berita_acara_integrasi_<uji>.md`)

```markdown
# Berita Acara Integrasi <I1..I6>
- Tanggal dan tempat:
- Peserta 5A / 5C (nama, NRP):
- Versi kontrak yang berlaku: 1.0
- device_id dan tenant:
- SHA-256 biner firmware yang berjalan (dari 5A):
- Jumlah pesan terbit (5A) / baris tersimpan (5C) / duplikat dibuang / ditolak:
- Penjelasan selisih (dengan angka):
- Temuan dan pihak penanggung jawab:
- Butir yang BELUM selesai:
- Tanda tangan perwakilan 5A:            Tanda tangan perwakilan 5C:
```

---

## 11. Keamanan dan integritas (Panduan 17, dinilai)

- **Tidak ada kredensial di repo atau riwayat commit.** Password HiveMQ/DB hanya di variabel lingkungan atau berkas yang masuk `.gitignore`. Sertakan `.env.contoh` dengan nilai kosong.
- Jika ada rahasia **pernah** ter-commit: menghapusnya di commit berikutnya **tidak cukup**; ganti rahasianya (rotasi password HiveMQ) dan catat di README.
- Pindai arsip **dan** riwayat commit sebelum menyerahkan (cari pola password, token, `BEGIN PRIVATE KEY`).
- Tiap biner firmware dan `stat.json` dan PDF laporan punya hash SHA-256 tercatat.
- Data sintetis (`synthetic: true`) **harus** tersaring dari laporan akhir. Bila bocor ke statistik tanpa penanda, itu dinilai sebagai pelanggaran integritas.
- Laporan **harus LaTeX + gnuplot**. Format Word/DOC/DOCX dikembalikan tanpa dinilai. Grafik bukan tangkapan layar.
- Setiap angka pada laporan harus punya berkas sumber. Angka ilustratif ditandai jelas; hal yang belum bisa diverifikasi ditandai **[PERLU VERIFIKASI]**.
- Laporan akhir memuat halaman **Pernyataan Integritas** (5 butir, Panduan 17.5) yang ditandatangani semua anggota.

---

## 12. Batasan firmware 5A saat ini (jujur, supaya tidak disalahartikan sebagai bug 5C)

Status per 12 Desember 2026. Butir **B** adalah pekerjaan 5A yang belum selesai.

| No | Hal | Dampak ke 5C |
|---|---|---|
| B1 | `msg_id` papan memakai penghitung yang **mulai dari 1 setiap boot**, jadi bisa sama dengan pesan sesi sebelum boot ulang | Setelah papan dihidupkan ulang, pesan baru dapat terbuang sebagai "duplikat". Akan diperbaiki 5A (menambah komponen unik per boot). 5C: jangan mengurai format `msg_id` |
| B2 | Papan **belum membaca** paket masuk dari broker (PUBACK, serta `ota/offer` dan `ota/chunk` hanya di-*subscribe*, belum diproses dari jaringan). Mesin keadaan OTA dan penulisan flash A/B sudah teruji **lokal** di papan | **Kampanye OTA lewat broker (I3, I4) belum dapat berjalan** sampai 5A menyelesaikan penerimaan paket. 5C tetap bisa membangun server OTA dan mengujinya dengan klien simulasi |
| B3 | Biner firmware versi baru dan varian `-failtest` belum dibuat | 5A akan menyediakan biner + SHA-256 untuk registri 5C |
| B4 | Handshake TLS 1.3 papan ke HiveMQ Cloud **belum diuji pada broker nyata** (sudah terkompilasi dan *boot* normal). Papan **belum memverifikasi sertifikat server** | Gejala "gagal TLS" pertama kali bisa muncul saat uji bersama. Cek log serial 5A. Ini dicatat sebagai keterbatasan keamanan di laporan 5A |
| B5 | Jam papan belum sinkron (tanpa SNTP): `ts` = `1970-01-01T00:00:00Z`, `ts_sync=false` | Gunakan waktu terima (lihat 5.4) |
| B6 | Mode `live` tidak dijalankan (tugas tanpa sensor gas/ADC); `telemetry/raw` tidak diterbitkan | Dasbor dan statistik jangan mengharapkan `raw` atau `mode: live`. Tampilkan sebagai "tidak tersedia" |
| B7 | Papan satu buah: `g08-b01` | Statistik pembandingan antarperangkat belum bermakna; nyatakan di laporan |
| B8 | Pembatasan hak akses per perangkat di HiveMQ bergantung paket layanan | **[PERLU VERIFIKASI]** di konsol HiveMQ |

5A akan memberi kabar tertulis setiap satu butir B selesai.

---

## 13. Jadwal kerja yang disarankan (sampai Jumat 18 Desember 2026)

| Hari | Target 5C | Target 5A (bersama) |
|---|---|---|
| Sabtu–Minggu | Tanda tangan kontrak; cluster HiveMQ + kredensial; repo + skema DB; uji `penerbit_tiruan.py` ke broker | Isi `.env` papan setelah kredensial diterima; perbaiki B1, B2 |
| Senin–Selasa | Ingestion lengkap (validasi, surat mati, dedup, penghitung); bukti T-ING dan T-MQTT-04 | Uji papan ke broker: I1 dan awal I2 |
| Rabu | Dasbor D1–D6; server OTA (registri, manifes, pemotong) | I2 ≥ 30 menit; biner OTA + `-failtest` |
| Kamis | Laporan otomatis (rantai penuh + keamanan templat); I3, I4, I5 | I6 |
| Jumat | **Presentasi integrasi**; berita acara ditandatangani | — |

Jika satu tahap tidak tercapai, **laporkan** apa yang jalan, apa yang belum, sebabnya, dan rencana penanganan (Panduan 14.3). Melaporkan "berjalan" padahal belum dinilai negatif.

---

## 14. Pemecahan masalah cepat

| Gejala | Kemungkinan penyebab | Tindakan |
|---|---|---|
| Papan tidak muncul di broker | Wi-Fi 5 GHz atau WPA2-Enterprise | Pakai 2,4 GHz WPA2-Personal / hotspot HP |
| Papan terhubung lalu terputus berulang | `client_id` sama dengan klien backend | Ganti `client_id` backend |
| `CONNACK` ditolak | Username/password salah, atau kredensial tidak berhak | Cek kredensial perangkat di konsol HiveMQ |
| Gagal handshake TLS | Host bukan domain HiveMQ, port bukan 8883, atau kendala TLS papan (butir B4) | Pastikan `MQTT_BROKER_PORT=8883`, kirim log serial ke 5A |
| Banyak surat mati `tipe_salah` | `nilai: null` ditolak skema | Izinkan `null` pada `nilai` dan `nilai_satuan` |
| Banyak surat mati karena tahun 1970 | Validator menolak `ts` lama | Terima; pakai waktu terima untuk `ts_sync=false` |
| Keadaan "hilang kontak" hanya muncul sekali | `UNIQUE(msg_id)` pada tabel keadaan | Hapus kunci unik di `riwayat_keadaan` (bagian 5.6) |
| Pesan setelah papan reboot "hilang" | Pesan terhitung duplikat (butir B1) | Catat; tunggu perbaikan 5A |
| Dasbor menampilkan data uji | Penyaring `synthetic` belum diterapkan | Saring `synthetic = false` pada semua kueri laporan dan dasbor |
| PDF gagal dibuat | `pdflatex` atau `gnuplot` belum terpasang di mesin pembangkit | Pasang keduanya; jalankan dengan `-no-shell-escape` |

---

## 15. Daftar periksa akhir 5C sebelum menyerahkan

- [ ] Kontrak v1.0 ditandatangani; nomor kelompok 5C terisi
- [ ] Keempat penolakan T-ING-01..05 punya contoh baris di `surat_mati_contoh.csv`
- [ ] `bukti_dedup.log` membuktikan baris tersimpan = pesan unik terbit
- [ ] Kunci unik ada di `skema.sql`; `mode`/`synthetic`/`schema_version` tersimpan
- [ ] Dasbor memenuhi D1–D6, dengan tiga keadaan terbedakan
- [ ] Server OTA: manifes, pemotongan berlaju, kemajuan, deteksi mandek, riwayat gagal
- [ ] Enam kelompok statistik terisi dari data nyata; uji hipotesis lengkap atau dinyatakan belum mungkin
- [ ] `jalankan.sh` satu perintah; halaman metadata; `stat.json` + hash
- [ ] Pencegahan penyuntikan templat diuji (T-SEC-01..04)
- [ ] Semua gambar dari gnuplot dengan pasangan `.gp` + `.dat`
- [ ] Laporan LaTeX dapat dikompilasi ulang (0 error, 0 sitasi tak terdefinisi)
- [ ] Berita acara I1–I6 ditandatangani; butir belum selesai ditulis jujur
- [ ] Arsip dan riwayat commit bebas kredensial; README memuat tujuh butir (Panduan 15.2)
- [ ] Halaman Pernyataan Integritas ditandatangani semua anggota

---

*Dokumen ini adalah ringkasan kerja berdasarkan Panduan; bila ada perbedaan, **Panduan dan kontrak v1.0 yang sudah ditandatangani yang berlaku**. Kontak 5A: Khusnul Khuluq Ahmada (NRP 2042241001), Galen Zahid Wajendra (NRP 2042241044).*
