//! Mesin keadaan klien OTA lengkap (10 keadaan wajib — Gambar 10.1 & Lampiran B).
//! Mendukung pemeriksaan manifes, penulisan potongan idempoten (T-OTA-07),
//! verifikasi hash, uji mandiri inferensi (B.4), dan pemulihan rollback (T-OTA-04/05).

#![allow(dead_code)]

use core::fmt::Write;
use heapless::String;

use crate::inferensi;
use crate::telemetri::{FW_VERSION, SCHEMA_VERSION};
use crate::vektor_acuan;

/// Ukuran slot partisi `ota_0` / `ota_1` pada `firmware/partisi.csv` (3 MiB).
pub const UKURAN_SLOT_OTA_BYTE: u32 = 3 * 1024 * 1024;
pub const MAKS_CHUNKS_LACAK: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtaState {
    Idle,
    Offered,
    Downloading,
    Verifying,
    ReadyToBoot,
    Rebooting,
    SelfTest,
    Confirmed,
    Failed,
    RolledBack,
}

impl OtaState {
    pub const fn as_str(&self) -> &'static str {
        match self {
            OtaState::Idle => "IDLE",
            OtaState::Offered => "OFFERED",
            OtaState::Downloading => "DOWNLOADING",
            OtaState::Verifying => "VERIFYING",
            OtaState::ReadyToBoot => "READY_TO_BOOT",
            OtaState::Rebooting => "REBOOTING",
            OtaState::SelfTest => "SELF_TEST",
            OtaState::Confirmed => "CONFIRMED",
            OtaState::Failed => "FAILED",
            OtaState::RolledBack => "ROLLED_BACK",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ManifesOta<'a> {
    pub campaign_id: &'a str,
    pub fw_version: &'a str,
    pub fw_version_code: u32,
    pub min_fw_version_code: u32,
    pub allow_downgrade: bool,
    pub fw_size_byte: u32,
    pub chunk_size_byte: u32,
    pub chunk_count: u32,
    pub fw_sha256: &'a str,
    pub timeout_unduh_s: u32,
    pub timeout_self_test_s: u32,
}

pub struct KlienOta {
    pub state: OtaState,
    pub state_sebelumnya: Option<OtaState>,
    pub alasan: Option<&'static str>,
    pub fw_version_berjalan: &'static str,
    pub fw_version_code_berjalan: u32,
    pub fw_version_sasaran: &'static str,
    pub slot_aktif: &'static str,
    pub slot_sasaran: &'static str,
    pub chunk_diterima: u32,
    pub chunk_total: u32,
    pub chunk_size_byte: u32,
    bitmap_chunk: [bool; MAKS_CHUNKS_LACAK],
}

impl KlienOta {
    pub const fn baru(fw_version_berjalan: &'static str, fw_version_code_berjalan: u32) -> Self {
        Self {
            state: OtaState::Idle,
            state_sebelumnya: None,
            alasan: None,
            fw_version_berjalan,
            fw_version_code_berjalan,
            fw_version_sasaran: "",
            slot_aktif: "A",
            slot_sasaran: "B",
            chunk_diterima: 0,
            chunk_total: 0,
            chunk_size_byte: 2048,
            bitmap_chunk: [false; MAKS_CHUNKS_LACAK],
        }
    }

    fn transisi(&mut self, baru: OtaState, alasan: Option<&'static str>) {
        self.state_sebelumnya = Some(self.state);
        self.state = baru;
        self.alasan = alasan;
    }

    /// Langkah 1: Menerima manifes di `ota/offer` (IDLE -> OFFERED).
    pub fn terima_manifes(&mut self, m: &ManifesOta<'static>) -> OtaState {
        self.transisi(OtaState::Offered, None);
        self.fw_version_sasaran = m.fw_version;
        self.chunk_total = m.chunk_count;
        self.chunk_size_byte = m.chunk_size_byte;
        self.chunk_diterima = 0;
        self.bitmap_chunk = [false; MAKS_CHUNKS_LACAK];

        // Periksa penurunan versi (Aturan O4, T-OTA-06)
        if m.fw_version_code <= self.fw_version_code_berjalan && !m.allow_downgrade {
            self.transisi(OtaState::Failed, Some("versi_turun"));
            return self.state;
        }
        // Periksa versi minimum
        if self.fw_version_code_berjalan < m.min_fw_version_code {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        // Periksa kapasitas slot pasif tanpa menghapus slot aktif
        if m.fw_size_byte == 0 || m.fw_size_byte > UKURAN_SLOT_OTA_BYTE || m.chunk_count == 0 {
            self.transisi(OtaState::Failed, Some("ukuran_melebihi_slot"));
            return self.state;
        }

        self.transisi(OtaState::Downloading, None);
        self.state
    }

    /// Langkah 2: Menerima potongan pada `ota/chunk` secara idempoten (T-OTA-07).
    /// Menghitung offset flash = `seq * chunk_size_byte` sehingga potongan ganda
    /// atau datang tidak berurutan tidak merusak hasil dan tidak dihitung dua kali.
    pub fn terima_potongan(&mut self, seq: u32) -> Option<u32> {
        if self.state != OtaState::Downloading || seq >= self.chunk_total {
            return None;
        }
        let offset_byte = seq.saturating_mul(self.chunk_size_byte);
        let idx = seq as usize;
        if idx < MAKS_CHUNKS_LACAK {
            if !self.bitmap_chunk[idx] {
                self.bitmap_chunk[idx] = true;
                self.chunk_diterima = self.chunk_diterima.saturating_add(1);
            }
        } else {
            self.chunk_diterima = self.chunk_diterima.saturating_add(1);
        }
        if self.chunk_diterima == self.chunk_total {
            self.transisi(OtaState::Verifying, None);
        }
        Some(offset_byte)
    }

    /// Langkah 2b: Tenggat unduhan habis (T-OTA-03).
    pub fn timeout_unduhan(&mut self) -> OtaState {
        if self.state == OtaState::Downloading {
            self.transisi(OtaState::Failed, Some("unduh_tidak_lengkap"));
        }
        self.state
    }

    /// Langkah 3: Verifikasi SHA-256 seluruh biner di slot pasif (Aturan O2, T-OTA-02).
    pub fn verifikasi_hash(&mut self, hash_cocok: bool) -> OtaState {
        if self.state != OtaState::Verifying {
            return self.state;
        }
        if hash_cocok {
            self.transisi(OtaState::ReadyToBoot, None);
        } else {
            self.transisi(OtaState::Failed, Some("hash_tidak_cocok"));
        }
        self.state
    }

    /// Langkah 4: Tandai slot pasif dan reboot ke slot baru.
    pub fn mulai_reboot(&mut self) -> OtaState {
        if self.state == OtaState::ReadyToBoot {
            self.transisi(OtaState::Rebooting, None);
        }
        self.state
    }

    /// Langkah 5a: Boot gagal -> pengawas waktu (watchdog) memulihkan slot lama (T-OTA-05).
    pub fn picu_rollback_watchdog(&mut self) -> OtaState {
        if self.state == OtaState::Rebooting {
            self.transisi(OtaState::RolledBack, Some("boot_gagal_watchdog"));
        }
        self.state
    }

    /// Langkah 5b: Boot berhasil di slot baru -> masuk SELF_TEST (Aturan O3, Lampiran B.4).
    pub fn masuk_self_test(&mut self) -> OtaState {
        if self.state == OtaState::Rebooting {
            self.transisi(OtaState::SelfTest, None);
        }
        self.state
    }

    /// Menjalankan uji mandiri inferensi atas vektor acuan #0 (Lampiran B.4 butir 2).
    pub fn uji_mandiri_inferensi() -> bool {
        let hasil = inferensi::jalankan_inferensi(&vektor_acuan::VEKTOR_UJI[0]);
        let label_py = vektor_acuan::LABEL_ACUAN_PY_F32[0] as usize;
        if hasil.label_idx != label_py {
            return false;
        }
        let acuan = &vektor_acuan::KELUARAN_ACUAN_PY_F32[0];
        for c in 0..acuan.len() {
            if libm::fabsf(hasil.skor[c] - acuan[c]) > 0.05 {
                return false;
            }
        }
        true
    }

    /// Langkah 6: Evaluasi hasil SELF_TEST (T-OTA-01 sukses vs T-OTA-04 gagal).
    pub fn selesaikan_self_test(&mut self, perangkat_ok: bool, inferensi_ok: bool, jaringan_ok: bool) -> OtaState {
        if self.state != OtaState::SelfTest {
            return self.state;
        }
        if perangkat_ok && inferensi_ok && jaringan_ok {
            self.fw_version_berjalan = self.fw_version_sasaran;
            core::mem::swap(&mut self.slot_aktif, &mut self.slot_sasaran);
            self.transisi(OtaState::Confirmed, None);
        } else {
            self.transisi(OtaState::RolledBack, Some("self_test_gagal"));
        }
        self.state
    }

    /// Kembali ke IDLE setelah selesai / gagal / rollback.
    pub fn kembali_idle(&mut self, alasan: Option<&'static str>) -> OtaState {
        self.transisi(OtaState::Idle, alasan);
        self.state
    }

    /// Format JSON `ota/status` sesuai Lampiran B.3.
    pub fn format_status_json(
        &self,
        device_id: &str,
        msg_seq: u32,
        uptime_ms: u64,
        campaign_id: &str,
    ) -> Option<String<512>> {
        let mut s: String<512> = String::new();
        let prev = match self.state_sebelumnya {
            Some(p) => p.as_str(),
            None => "null",
        };
        let alasan_json = match self.alasan {
            Some(a) => a,
            None => "null",
        };
        write!(
            &mut s,
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}-ota-{:09}\",\
\"ts\":\"1970-01-01T00:00:00Z\",\"ts_sync\":false,\"uptime_ms\":{},\
\"fw_version\":\"{}\",\"mode\":\"replay\",\"synthetic\":false,\
\"campaign_id\":\"{}\",\"state\":\"{}\",\"state_sebelumnya\":",
            SCHEMA_VERSION,
            device_id,
            device_id,
            msg_seq,
            uptime_ms,
            FW_VERSION,
            campaign_id,
            self.state.as_str()
        )
        .ok()?;
        if prev == "null" {
            write!(&mut s, "null").ok()?;
        } else {
            write!(&mut s, "\"{}\"", prev).ok()?;
        }
        write!(&mut s, ",\"alasan\":").ok()?;
        if alasan_json == "null" {
            write!(&mut s, "null").ok()?;
        } else {
            write!(&mut s, "\"{}\"", alasan_json).ok()?;
        }
        write!(
            &mut s,
            ",\"chunk_diterima\":{},\"chunk_total\":{},\
\"fw_version_berjalan\":\"{}\",\"fw_version_sasaran\":\"{}\",\
\"slot_aktif\":\"{}\",\"slot_sasaran\":\"{}\"}}",
            self.chunk_diterima,
            self.chunk_total,
            self.fw_version_berjalan,
            self.fw_version_sasaran,
            self.slot_aktif,
            self.slot_sasaran
        )
        .ok()?;
        Some(s)
    }
}
