# FINAL AUDIT REPORT — ENOSE KELAS 5A KELOMPOK 8

- **Mata Kuliah:** Teknologi IoT — Teknik Instrumentasi ITS
- **Kelas / Kelompok:** 5A — Kelompok 08 (Khusnul Khuluq Ahmada `2042241001`, Galen Zahid Wajendra `2042241044`)
- **Pasangan Kelas 5C:** Kelompok 09 (Melodya Sembiring `2042241034`, Rizky Wahyu Putra `2042241049`, Rahma Aprillia Putri `2042241063`)
- **Ruang Lingkup:** Tugas P2 — Dataset D2 (UCI Drift, 6 gas, 128 fitur), Embedded Rust Jalur A (`esp-hal` `no_std`), **Mode `replay-only`**.
- **Baseline Commit:** `e8d85cc7f93220c98ec91d96545a162f94e99bb5`
- **Tanggal Audit & Rekonsiliasi:** `2026-12-17`

---

## 1. Ringkasan Eksekutif

**Status Keseluruhan:** **`READY WITH LIMITATIONS`** *(untuk ruang lingkup `replay-only` dan kondisi papan ESP32-S3 tidak terhubung saat audit akhir)*.

Seluruh temuan teknis P0–P3 dari audit baseline `e8d85cc` telah diperbaiki pada kode sumber, diverifikasi melalui pengujian Python dan kompilasi target `xtensa-esp32s3-none-elf` (termasuk seluruh *feature flag* uji), serta direkonsiliasi secara jujur di laporan LaTeX, Berita Acara, dan matriks pengujian tanpa fabrikasi data maupun penggelembungan status.

---

## 2. Pelacakan Perbaikan Temuan Audit (Masalah → Akar Masalah → Perbaikan → Bukti)

| # | Masalah | Akar Masalah | Perbaikan | Berkas Berubah | Bukti Validasi | Status |
|---|---|---|---|---|---|---|
| 1 | Uji flash destruktif (`uji_flash_partisi_nyata`) jalan pada boot normal | Fungsi uji lokal M5/M6 dipanggil langsung di `main.rs` selama tidak `PendingVerify`, berisiko menimpa firmware cadangan A/B | Diisolasi penuh di balik `#[cfg(feature = "uji-m5m6")]`; boot produksi tidak pernah menulis ke slot pasif | `firmware/Cargo.toml`, `firmware/src/main.rs`, `firmware/src/ota.rs` | Build produksi (`default`) & `cargo check --features uji-m5m6` lulus (`hasil/build_metadata.json`) | **FIXED (BUILD VERIFIED)** |
| 2 | `tunggu_balasan_mqtt` bisa mengembalikan `Ok(())` tanpa menerima ACK & tidak cek `SUBACK` RC | Loop 32 iterasi berakhir dengan `Ok(())` bawaan; `SUBACK` tidak memeriksa byte kode balik `0x80` | Ditambahkan batas waktu eksplisit 10 detik, wajib cocok `PUBACK(pid)` / `SUBACK(pid, rc<=2)` / `PINGRESP`, dan mengembalikan `Err(())` bila tidak diterima; LWT memakai `msg_seq` unik tiap reconnect | `firmware/src/jaringan.rs` | Kompilasi `release` bersih (0 error, 0 warning Rust) | **FIXED (BUILD VERIFIED; HW RETEST NEEDED)** |
| 3 | TLS 1.3 memakai `UnsecureProvider` (tanpa verifikasi identitas broker) | `embedded-tls` sebelumnya hanya diaktifkan tanpa fitur `rustpki`/`rsa` | Mengaktifkan `tls-verify` bawaan (`rustpki`, `rsa`, `alloc`) + `VerifiedTlsProvider` berbasis `embedded_tls::pki::CertVerifier` dan Root CA publik `DigiCert Global Root G2` (`914 B` DER); rantai EMQX diverifikasi cocok di Python `ssl` (`CHAIN_VERIFY_OK`) | `firmware/Cargo.toml`, `firmware/src/ca_emqx.rs`, `firmware/src/jaringan.rs` | Kompilasi `release` (`870.352 B`, 27,67% slot) + verifikasi rantai CA host | **FIXED (BUILD VERIFIED; NoClock karena ts_sync=false; HW RETEST NEEDED)** |
| 4 | Metadata kampanye OTA hilang pasca-reboot (`ota-boot-verify`) & `SELF_TEST` pakai `true` hardcoded | `KlienOta` hanya di RAM dan `selesaikan_self_test(true, inf_ok, true)` tidak memverifikasi perangkat/jaringan secara nyata | Persistensi struct ber-CRC32 (`PersistenKampanyeOta`) pada partisi `storage` (`0x620000`); `SELF_TEST` 3-butir nyata (`uji_kesehatan_perangkat`, 4-vektor `uji_mandiri_inferensi`, dan `PUBACK` status `SELF_TEST`); `CONFIRMED` hanya terbit jika `konfirmasi_slot_aktif_flash` berhasil | `firmware/src/ota.rs`, `firmware/src/jaringan.rs`, `firmware/src/akuisisi.rs` | Kompilasi `release` bersih; `--features uji-rollback-gagal` lulus check | **FIXED (BUILD VERIFIED; HW RETEST NEEDED)** |
| 5 | Belum ada *watchdog* perangkat keras & penegakan `timeout_self_test_s` | Tidak ada inisialisasi `MWDT` maupun batas waktu pada fase `PendingVerify` | Mengaktifkan `TIMG1` `Wdt` (`timeout_self_test_s` saat `PendingVerify`, 60 dtk operasional) + batas waktu perangkat lunak + pelaporan `ROLLED_BACK (boot_gagal_watchdog)` otomatis dari `storage` bila kembali ke slot lama | `firmware/src/main.rs`, `firmware/src/jaringan.rs`, `firmware/src/ota.rs` | Kompilasi `release` bersih | **FIXED (BUILD VERIFIED; HW RETEST NEEDED)** |
| 6 | Validasi `ota/offer` longgar (`.unwrap_or`) & `chunk_sha256` hilang dianggap cocok | Parser `no_std` memakai fallback default dan mengizinkan `chunk_sha256` opsional | Seluruh 14 medan `ota/offer` wajib hadir, 64-hex valid, `chunk_count == ceil(size/chunk)`, status `OFFERED` diterbitkan eksplisit; `ota/chunk` mewajibkan `chunk_sha256`, panjang eksak termasuk chunk terakhir, serta melewati tulis ulang bila `seq` sudah di bitmap | `firmware/src/jaringan.rs`, `firmware/src/ota.rs` | Kompilasi `release` bersih | **FIXED (BUILD VERIFIED)** |
| 7 | Placeholder `-55 dBm` & `"power_on"` di `telemetry/health`, serta `D2:replay:003` | Belum memanggil `controller.rssi()`, `esp_hal::system::reset_reason()`, dan belum menanam `SUMBER_CUPLIKAN` | Membaca RSSI aktual berkala ke `AtomicI32`, memetakan `SocResetReason` aktual, dan menanam 100 ID `D2:batchXX:barisYYYYY` di `firmware/src/vektor_acuan.rs` | `firmware/src/jaringan.rs`, `firmware/src/main.rs`, `firmware/src/akuisisi.rs`, `tools/buat_vektor_acuan.py` | `buat_vektor_acuan.py` & build `release` lulus | **FIXED (BUILD VERIFIED; HW RETEST NEEDED)** |
| 8 | `src/muat.py` tidak *fail-closed* saat berkas/entri checksum hilang | Cabang `if checksum_path.exists()` langsung `return actual` bila gagal menemukan file/entri | Mengubah `verifikasi_sha256_arsip` agar melempar `FileNotFoundError` / `ValueError` | `src/muat.py`, `tools/uji_checksum.py` | `tools/uji_checksum.py` lulus 4/4 kasus | **PASS** |
| 9 | Seleksi kuantisasi `int8` vs `i16` di `ekspor_bobot.py` memakai holdout `B8–B10` & header CSV `py_int8_*` | Skrip langsung mengevaluasi `B8–B10` untuk keputusan G3; nama kolom CSV tertinggal dari skema awal `int8` | Seleksi G3 dipindah ke `B1–B7` terlebih dahulu sebelum evaluasi `B8–B10` (dengan catatan kejujuran historis), header CSV diubah ke `py_i16_*`, dan `MODEL_WEIGHTS_SHA256` ditambahkan | `tools/ekspor_bobot.py`, `tools/buat_vektor_acuan.py`, `hasil/kuantisasi_simulasi.json`, `hasil/vektor_acuan.csv`, `firmware/src/model.rs` | Kedua skrip berjalan exit code 0; bobot `i16` tetap `2.608 B`, `selisih_maks = 0.000667` | **PASS** |
| 10 | Mode benchmark M4 tidak terpisah / hilang dari `main.rs` | Kode M4 sebelumnya ditimpa oleh kode M5/M6 | Dipulihkan secara eksplisit di balik `#[cfg(feature = "uji-m4")]` | `firmware/src/main.rs`, `firmware/Cargo.toml` | `cargo check --release --features uji-m4` lulus | **FIXED (BUILD VERIFIED)** |
| 11 | Pemetaan `I4/I5/I6` Berita Acara tidak sesuai Tabel C.3 & kontradiksi Ringkasan `laporan.tex` | `I4` diisi hash mismatch, `I5` diisi anti-downgrade; Ringkasan `laporan.tex` lupa diperbarui | Direkonsiliasi 100% terhadap Tabel C.3 (`I1..I6`), dibuat `hasil/matriks_pengujian_5A.csv`, `hasil/matriks_integrasi_I1_I6.csv`, `hasil/ringkasan_penerimaan_A1_A8.md`, serta `dok/laporan.tex` & `README.md` diselaraskan | `kontrak/berita_acara_integrasi_08.md`, `hasil/matriks_*.csv`, `dok/laporan.tex`, `README.md` | Kompilasi `dok/laporan.pdf` (`0 error, 0 undefined citation/ref`) | **PASS** |

---

## 3. Status Build, Milestone (M1–M8), Penerimaan (A1–A8), dan Integrasi (I1–I6)

- **Build Firmware Produksi (`default = ["tls-verify"]`):** `PASS` — ELF SHA-256 `78bf44e02ebd3861058599eea34a8033976b9d08fa570306976f294a445e12e0`, image `.bin` `870.352 B` (`27,67%` dari slot `ota_0`/`ota_1` 3 MiB), `destructive_boot_test_disabled_in_production = true`.
- **Milestone M1–M4:** `PASS` (dataset, manifes beku, CV & holdout, kuantisasi `i16`, dan bukti papan historis 100 vektor + 1.000 benchmark).
- **Milestone M5–M6:** `PARTIAL` (bukti perangkat keras & integrasi historis `e8d85cc` lulus untuk replay, MQTT, LWT, OTA `0.1.0 -> 0.2.0` Slot `A -> B`, `T-OTA-02`, `T-OTA-06`, `T-OTA-07`; build pasca-audit P0 terkompilasi penuh tetapi belum diuji ulang pada papan fisik & belum ada uji fisik `ROLLED_BACK` lewat broker).
- **Milestone M7–M8:** `PASS` (laporan LaTeX + gnuplot `0` error, matriks lengkap, audit keamanan F.2 bersih, arsip `IoT5_5A_08_M8.zip` terverifikasi).
- **Kriteria A1–A8:** `A1..A5 = PASS`, `A6..A7 = PARTIAL`, `A8 = N/A (replay-only)`. Rincian di `hasil/ringkasan_penerimaan_A1_A8.md`.
- **Integrasi I1–I6:** `I1, I3 = PASS`; `I2, I4, I6 = PARTIAL`; `I5 = BLOCKED` (*dependency* Kelas 5C Kelompok 9). Rincian di `hasil/matriks_integrasi_I1_I6.csv`.

---

## 4. Blocker & Langkah Lanjutan Saat ESP32-S3 Terhubung

1. **Sisi 5A (ketika ESP32-S3 tersambung ke USB `COM4`):**
   - Flash firmware produksi baru (`tls-verify`, non-destruktif) dan verifikasi handshake TLS 1.3 + CA DigiCert G2, bacaan RSSI aktual, `reset_reason`, serta `sumber_cuplikan` `D2:batchXX:barisYYYYY`.
   - Rekam sesi kontinu `>= 30 menit` dengan pencatatan counter terbit 5A vs jumlah baris DB 5C untuk menutup **I2**.
   - Bangun citra uji `--features uji-rollback-gagal` dan dorong via OTA Server 5C untuk membuktikan **T-OTA-04 / I4 (`ROLLED_BACK`)** fisik ujung ke ujung.
   - Jalankan uji 3 gangguan berstempel waktu (putus Wi-Fi, gangguan broker, cabut daya) untuk menutup **I6**.
2. **Sisi 5C Kelompok 9 (Dependency Eksternal):**
   - Menjalankan rantai `laporan_otomatis/` atas data Cosmos DB nyata (`synthetic = false`) periode I2–I4 untuk menutup **I5**.
3. **Keterbatasan Permanen Ruang Lingkup:**
   - Mode `live` (`A8` / `T-LIV-01`) tidak dijalankan karena tidak menggunakan sensor gas fisik & ADC eksternal.
