# FINAL AUDIT REPORT — ENOSE KELAS 5A KELOMPOK 8

- **Mata Kuliah:** Teknologi IoT — Teknik Instrumentasi ITS
- **Kelas / Kelompok:** 5A — Kelompok 08 (Khusnul Khuluq Ahmada `2042241001`, Galen Zahid Wajendra `2042241044`)
- **Pasangan Kelas 5C:** Kelompok 09 (Melodya Sembiring `2042241034`, Rizky Wahyu Putra `2042241049`, Rahma Aprillia Putri `2042241063`)
- **Ruang Lingkup:** Tugas P2 — Dataset D2 (UCI Drift, 6 gas, 128 fitur), Embedded Rust Jalur A (`esp-hal` `no_std`), **Mode `replay-only`**.
- **Baseline Commit:** `e8d85cc7f93220c98ec91d96545a162f94e99bb5`
- **Tanggal Audit & Rekonsiliasi:** `2026-12-17`

---

## 1. Ringkasan Eksekutif

**Status Keseluruhan:** **`READY WITH LIMITATIONS`** *(untuk ruang lingkup `replay-only`; seluruh **27/27 butir uji Kelas 5A** — termasuk **7/7 skenario OTA `T-OTA-01..07`** — telah berstatus **`PASS`** fisik pada ESP32-S3 `COM4`, dengan sisa butir terbuka hanya pada integrasi bersama `I2`, `I6`, dependency `I5` 5C, dan `A8`/`T-LIV-01` `N/A`)*.

Seluruh temuan teknis P0–P3 dari audit baseline `e8d85cc` telah diperbaiki pada kode sumber, dikompilasi bersih, **dan diverifikasi langsung pada papan fisik ESP32-S3 (`COM4`) terhubung ke EMQX Cloud TLS 1.3 (CA `DigiCert Global Root CA`) dan Azure Platform 5C** pada `2026-12-17T14:15Z–14:31Z`. Seluruh berkas bukti baru disimpan apa adanya tanpa fabrikasi.

---

## 2. Pelacakan Perbaikan Temuan Audit (Masalah → Akar Masalah → Perbaikan → Bukti)

| # | Masalah | Akar Masalah | Perbaikan | Berkas Berubah | Bukti Validasi | Status |
|---|---|---|---|---|---|---|
| 1 | Uji flash destruktif (`uji_flash_partisi_nyata`) jalan pada boot normal | Fungsi uji lokal M5/M6 dipanggil langsung di `main.rs` selama tidak `PendingVerify`, berisiko menimpa firmware cadangan A/B | Diisolasi penuh di balik `#[cfg(feature = "uji-m5m6")]`; boot produksi tidak pernah menulis ke slot pasif | `firmware/Cargo.toml`, `firmware/src/main.rs`, `firmware/src/ota.rs` | `hasil/uji_fisik_tls_mqtt_pasca_audit.log` (boot produksi 0 uji flash destruktif; rollback `ota_1` tetap utuh) | **PASS (HW VERIFIED)** |
| 2 | `tunggu_balasan_mqtt` bisa mengembalikan `Ok(())` tanpa menerima ACK & tidak cek `SUBACK` RC | Loop 32 iterasi berakhir dengan `Ok(())` bawaan; `SUBACK` tidak memeriksa byte kode balik `0x80` | Batas waktu eksplisit 10 detik, wajib cocok `PUBACK(pid)` / `SUBACK(pid, rc<=2)` / `PINGRESP`; LWT memakai `msg_seq` unik tiap reconnect | `firmware/src/jaringan.rs` | `hasil/uji_fisik_tls_mqtt_pasca_audit.log`, `hasil/uji_fisik_ota_T-OTA-01.log` | **PASS (HW VERIFIED)** |
| 3 | TLS 1.3 memakai `UnsecureProvider` (tanpa verifikasi identitas broker) | `embedded-tls` sebelumnya tanpa `rustpki`/`rsa`; rantai wire EMQX mengirim 3 sertifikat berujung `DigiCert Global Root G2` *cross-signed* oleh `DigiCert Global Root CA` | Mengaktifkan `tls-verify` bawaan (`rustpki`, `rsa`, `alloc`) + `VerifiedTlsProvider` (`CertVerifier<..., 4608>`) dengan Root CA publik `DigiCert Global Root CA` (`947 B` DER, SHA-256 `4348a0e9...`) | `firmware/Cargo.toml`, `firmware/src/ca_emqx.rs`, `firmware/src/jaringan.rs` | `hasil/uji_fisik_tls_mqtt_pasca_audit.log` (`[TLS] Handshake TLS 1.3 + SNI ... (CA DigiCert Root terverifikasi) berhasil!`) | **PASS (HW VERIFIED; NoClock karena ts_sync=false)** |
| 4 | Metadata kampanye OTA hilang pasca-reboot (`ota-boot-verify`) & `SELF_TEST` pakai `true` hardcoded | `KlienOta` hanya di RAM dan `selesaikan_self_test(true, inf_ok, true)` tidak memverifikasi perangkat/jaringan secara nyata | Persistensi struct ber-CRC32 (`PersistenKampanyeOta`) di partisi `storage` (`0x620000`); `SELF_TEST` 3-butir nyata (`uji_kesehatan_perangkat`, 4-vektor `uji_mandiri_inferensi`, `PUBACK` jaringan); `CONFIRMED` hanya pasca `otadata Valid` | `firmware/src/ota.rs`, `firmware/src/jaringan.rs`, `firmware/src/akuisisi.rs` | `hasil/uji_fisik_ota_T-OTA-01.log` (`campaign='ota-e2e-v020-prod2'` utuh lintas reboot → `CONFIRMED`) & `hasil/uji_fisik_ota_T-OTA-04_rollback.log` (`ROLLED_BACK` nyata ke `0.2.0` Slot B) | **PASS (HW VERIFIED)** |
| 5 | Belum ada *watchdog* perangkat keras & penegakan `timeout_self_test_s` | Tidak ada inisialisasi `MWDT` maupun batas waktu pada fase `PendingVerify`; *bootloader* bawaan `espflash v5.5.1` juga tanpa `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE=y` | `TIMG1` `Wdt` (`wdt_ms=20000/45000` saat `PendingVerify`, `60000` normal) + **penjaga awal boot `[OTA-WDT]`** (`if pending_verify && reset == "watchdog"` → `otadata=Invalid` + reset) + pelaporan `ROLLED_BACK` otomatis dari `storage` | `firmware/src/main.rs`, `firmware/Cargo.toml`, `firmware/src/jaringan.rs`, `firmware/src/ota.rs` | `hasil/uji_fisik_ota_T-OTA-05_watchdog.log` (`TG1WDT_SYS_RST` → `[OTA-WDT]` → kembali ke `0.2.0` Slot `B`) | **PASS (HW VERIFIED)** |
| 6 | Validasi `ota/offer` longgar (`.unwrap_or`) & `chunk_sha256` hilang dianggap cocok | Parser `no_std` memakai fallback default dan mengizinkan `chunk_sha256` opsional | Seluruh 14 medan `ota/offer` wajib hadir, 64-hex valid, `chunk_count == ceil(size/chunk)`, status `OFFERED` diterbitkan eksplisit; `ota/chunk` wajib `chunk_sha256`, panjang eksak, idempoten lewat bitmap | `firmware/src/jaringan.rs`, `firmware/src/ota.rs` | `hasil/uji_fisik_ota_T-OTA-01.log` (`T-OTA-07` duplikat/OOO), `hasil/uji_fisik_ota_T-OTA-03_T-OTA-06.log` | **PASS (HW VERIFIED)** |
| 7 | Placeholder `-55 dBm` & `"power_on"` di `telemetry/health`, serta `D2:replay:003` | Belum memanggil `controller.rssi()`, `esp_hal::system::reset_reason()`, dan belum menanam `SUMBER_CUPLIKAN` | Membaca RSSI aktual berkala ke `AtomicI32`, memetakan `SocResetReason` aktual, dan menanam 100 ID `D2:batchXX:barisYYYYY` di `firmware/src/vektor_acuan.rs` | `firmware/src/jaringan.rs`, `firmware/src/main.rs`, `firmware/src/akuisisi.rs`, `tools/buat_vektor_acuan.py` | `hasil/uji_fisik_tls_mqtt_pasca_audit.log` (`rssi_dbm: -36/-32/-47/-35`, `reset_reason: power_on -> software`, `D2:batch10:baris01244`) | **PASS (HW VERIFIED)** |
| 8 | `src/muat.py` tidak *fail-closed* saat berkas/entri checksum hilang | Cabang `if checksum_path.exists()` langsung `return actual` bila gagal menemukan file/entri | Mengubah `verifikasi_sha256_arsip` agar melempar `FileNotFoundError` / `ValueError` | `src/muat.py`, `tools/uji_checksum.py` | `tools/uji_checksum.py` lulus 4/4 kasus | **PASS** |
| 9 | Seleksi kuantisasi `int8` vs `i16` di `ekspor_bobot.py` memakai holdout `B8–B10` & header CSV `py_int8_*` | Skrip langsung mengevaluasi `B8–B10` untuk keputusan G3; nama kolom CSV tertinggal dari skema awal `int8` | Seleksi G3 dipindah ke `B1–B7` terlebih dahulu sebelum evaluasi `B8–B10` (dengan catatan kejujuran historis), header CSV diubah ke `py_i16_*`, dan `MODEL_WEIGHTS_SHA256` ditambahkan | `tools/ekspor_bobot.py`, `tools/buat_vektor_acuan.py`, `hasil/kuantisasi_simulasi.json`, `hasil/vektor_acuan.csv`, `firmware/src/model.rs` | Kedua skrip berjalan exit code 0; bobot `i16` tetap `2.608 B`, `selisih_maks = 0.000667` | **PASS** |
| 10 | Mode benchmark M4 tidak terpisah / hilang dari `main.rs` | Kode M4 sebelumnya ditimpa oleh kode M5/M6 | Dipulihkan secara eksplisit di balik `#[cfg(feature = "uji-m4")]` | `firmware/src/main.rs`, `firmware/Cargo.toml` | `cargo check --release --features uji-m4` lulus | **FIXED (BUILD VERIFIED)** |
| 11 | Pemetaan `I4/I5/I6` Berita Acara tidak sesuai Tabel C.3 & kontradiksi Ringkasan `laporan.tex` | `I4` diisi hash mismatch, `I5` diisi anti-downgrade; Ringkasan `laporan.tex` lupa diperbarui | Direkonsiliasi 100% terhadap Tabel C.3 (`I1..I6`), dibuat `hasil/matriks_pengujian_5A.csv`, `hasil/matriks_integrasi_I1_I6.csv`, `hasil/ringkasan_penerimaan_A1_A8.md`, serta `dok/laporan.tex` & `README.md` diselaraskan | `kontrak/berita_acara_integrasi_08.md`, `hasil/matriks_*.csv`, `dok/laporan.tex`, `README.md` | Kompilasi `dok/laporan.pdf` (`0 error, 0 undefined citation/ref`) | **PASS** |

---

## 3. Status Build, Milestone (M1–M8), Penerimaan (A1–A8), dan Integrasi (I1–I6)

- **Build Firmware Produksi (`default = ["tls-verify"]`):** `PASS` — ELF `0.1.0` SHA-256 `e7f6857e82a398cf595a342acc1d102057d0b5a0886e6ec9ddf2e87e573598a9`, App `.bin` `0.1.0` (`870.800 B`), `0.2.0` (`870.400 B`), `0.3.0-failtest` (`867.632 B`), `0.4.0-wdthang` (`871.088 B`, `27,68%` slot 3 MiB), `destructive_boot_test_disabled_in_production = true`, `early_boot_watchdog_rollback_guard = true`.
- **Milestone M1–M6:** `PASS` — seluruh **27/27 butir uji Kelas 5A** (termasuk **`T-OTA-01..07`** & kedua *rollback* fisik `T-OTA-04`/`T-OTA-05`) lulus nyata.
- **Milestone M7–M8:** `PASS` (laporan LaTeX + gnuplot `0` error, `7` halaman dengan **Halaman Pernyataan Integritas** tersendiri, matriks 5A `27 PASS / 1 N/A`, audit keamanan F.2 bersih, arsip `IoT5_5A_08_M8.zip` terverifikasi).
- **Kriteria A1–A8:** **`A1..A7 = PASS`**, `A8 = N/A (replay-only)`. Rincian di `hasil/ringkasan_penerimaan_A1_A8.md`.
- **Integrasi I1–I6:** `I1, I3, I4 = PASS`; `I2, I6 = PARTIAL`; `I5 = BLOCKED` (*dependency* Kelas 5C Kelompok 9). Rincian di `hasil/matriks_integrasi_I1_I6.csv`.

---

## 4. Sisa Blocker & Keterbatasan Jujur

1. **Integrasi Bersama 5A & 5C (sisa verifikasi eksternal):**
   - `I2`: sisi 5A selesai penuh (`30,17 menit`, `1.717/1.717` pesan unik `seq 284..2000`, `0` hilang, `0` reconnect baru, `heap` konstan `42.384 B` pada `hasil/uji_fisik_kontinu_I2_30mnt.log`); tersisa ekspor jumlah baris permanen Cosmos DB oleh Kelas 5C Kel 9 karena penghitung `/api/health` Azure bersifat *in-memory*.
   - `I6`: reset paksa (`4,51 dtk` online / `4,75 dtk` inf + LWT), cabut daya USB (LWT), dan putus-sambung Wi-Fi (`18,25 dtk` + `4,07 dtk` TLS/MQTT = `22,32 dtk`) sudah terukur penuh pada `hasil/uji_fisik_ketahanan_I6.log`; skenario matikan/hidupkan broker tidak dapat dijalankan 5A karena EMQX Cloud Serverless adalah layanan SaaS terkelola bersama.
2. **Sisi 5C Kelompok 9 (Dependency Eksternal):**
   - `I5`: menjalankan rantai `laporan_otomatis/` atas data Cosmos DB nyata (`synthetic = false`) periode I2–I4 dan verifikasi silang dengan 5A.
3. **Keterbatasan Permanen Ruang Lingkup:**
   - Mode `live` (`A8` / `T-LIV-01`) tidak dijalankan karena tidak menggunakan sensor gas fisik & ADC eksternal.
