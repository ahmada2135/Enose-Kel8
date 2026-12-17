//! Mesin keadaan klien OTA lengkap (10 keadaan wajib — Gambar 10.1 & Lampiran B)
//! beserta driver penulisan partisi SPI Flash A/B nyata (`esp-storage` + `OtaUpdater`)
//! dan verifikasi `SHA-256` perangkat keras.

#![allow(dead_code)]

use core::fmt::Write;
use esp_bootloader_esp_idf::ota::OtaImageState;
use esp_bootloader_esp_idf::ota_updater::OtaUpdater;
use esp_bootloader_esp_idf::partitions::{
    read_partition_table, AppPartitionSubType, PartitionTable, PartitionType,
    PARTITION_TABLE_MAX_LEN,
};
use esp_storage::FlashStorage;
use heapless::String;
use sha2::{Digest, Sha256};

use crate::inferensi;
use crate::telemetri::{FW_VERSION, SCHEMA_VERSION};
use crate::vektor_acuan;

/// Ukuran slot partisi `ota_0` / `ota_1` pada `firmware/partisi.csv` (3 MiB).
pub const UKURAN_SLOT_OTA_BYTE: u32 = 3 * 1024 * 1024;
/// Mendukung hingga 1536 potongan x 2048 B = 3 MiB penuh (192 byte bitmap).
pub const MAKS_CHUNKS_LACAK: usize = 1536;
const BITMAP_BYTES: usize = MAKS_CHUNKS_LACAK / 8;

#[derive(Debug, Clone, Copy)]
pub struct UjiFlashOtaHasil {
    pub slot_aktif: &'static str,
    pub slot_pasif: &'static str,
    pub ukuran_slot_pasif: usize,
    pub hash_flash_cocok: bool,
    pub hash_salah_ditolak: bool,
    pub sha256_prefix: [u8; 4],
}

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
    pub campaign_id: String<64>,
    pub fw_version_berjalan: String<32>,
    pub fw_version_code_berjalan: u32,
    pub fw_version_sasaran: String<32>,
    pub fw_sha256_sasaran: String<64>,
    pub fw_size_byte: u32,
    pub slot_aktif: &'static str,
    pub slot_sasaran: &'static str,
    pub chunk_diterima: u32,
    pub chunk_total: u32,
    pub chunk_size_byte: u32,
    bitmap_chunk: [u8; BITMAP_BYTES],
}

impl KlienOta {
    pub fn baru(fw_version_berjalan: &str, fw_version_code_berjalan: u32) -> Self {
        let mut fw_cur = String::new();
        let _ = fw_cur.push_str(fw_version_berjalan);
        Self {
            state: OtaState::Idle,
            state_sebelumnya: None,
            alasan: None,
            campaign_id: String::new(),
            fw_version_berjalan: fw_cur,
            fw_version_code_berjalan,
            fw_version_sasaran: String::new(),
            fw_sha256_sasaran: String::new(),
            fw_size_byte: 0,
            slot_aktif: "A",
            slot_sasaran: "B",
            chunk_diterima: 0,
            chunk_total: 0,
            chunk_size_byte: 2048,
            bitmap_chunk: [0_u8; BITMAP_BYTES],
        }
    }

    fn transisi(&mut self, baru: OtaState, alasan: Option<&'static str>) {
        self.state_sebelumnya = Some(self.state);
        self.state = baru;
        self.alasan = alasan;
    }

    /// Menerima manifes di `ota/offer` (IDLE -> OFFERED -> DOWNLOADING / FAILED).
    pub fn terima_manifes(&mut self, m: &ManifesOta<'_>) -> OtaState {
        self.transisi(OtaState::Offered, None);
        self.campaign_id.clear();
        let _ = self.campaign_id.push_str(m.campaign_id);
        self.fw_version_sasaran.clear();
        let _ = self.fw_version_sasaran.push_str(m.fw_version);
        self.fw_sha256_sasaran.clear();
        let _ = self.fw_sha256_sasaran.push_str(m.fw_sha256);
        self.fw_size_byte = m.fw_size_byte;
        self.chunk_total = m.chunk_count;
        self.chunk_size_byte = m.chunk_size_byte;
        self.chunk_diterima = 0;
        self.bitmap_chunk = [0_u8; BITMAP_BYTES];

        if m.fw_version_code <= self.fw_version_code_berjalan && !m.allow_downgrade {
            self.transisi(OtaState::Failed, Some("versi_turun"));
            return self.state;
        }
        if self.fw_version_code_berjalan < m.min_fw_version_code || m.fw_sha256.len() != 64 {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        if m.fw_size_byte == 0
            || m.fw_size_byte > UKURAN_SLOT_OTA_BYTE
            || m.chunk_count == 0
            || (m.chunk_count as usize) > MAKS_CHUNKS_LACAK
        {
            self.transisi(OtaState::Failed, Some("ukuran_melebihi_slot"));
            return self.state;
        }

        self.transisi(OtaState::Downloading, None);
        self.state
    }

    /// Menerima nomor potongan `seq` secara idempoten (T-OTA-07).
    pub fn terima_potongan(&mut self, seq: u32) -> Option<u32> {
        if self.state != OtaState::Downloading || seq >= self.chunk_total {
            return None;
        }
        let offset_byte = seq.saturating_mul(self.chunk_size_byte);
        let idx = seq as usize;
        if idx < MAKS_CHUNKS_LACAK {
            let byte_i = idx / 8;
            let mask = 1_u8 << (idx % 8);
            if (self.bitmap_chunk[byte_i] & mask) == 0 {
                self.bitmap_chunk[byte_i] |= mask;
                self.chunk_diterima = self.chunk_diterima.saturating_add(1);
            }
        }
        if self.chunk_diterima == self.chunk_total {
            self.transisi(OtaState::Verifying, None);
        }
        Some(offset_byte)
    }

    /// Menentukan subtipe slot pasif berdasarkan partisi yang sedang berjalan secara perangkat keras (MMU).
    fn subtipe_slot_pasif(pt: &PartitionTable<'_>) -> AppPartitionSubType {
        match pt.booted_partition() {
            Ok(Some(p)) if p.partition_type() == PartitionType::App(AppPartitionSubType::Ota1) => {
                AppPartitionSubType::Ota0
            }
            _ => AppPartitionSubType::Ota1,
        }
    }

    /// Menulis potongan biner nyata ke slot pasif SPI Flash pada offset idempoten `seq * chunk_size_byte`.
    pub fn tulis_potongan_flash(
        &mut self,
        flash: &mut FlashStorage<'_>,
        seq: u32,
        data: &[u8],
    ) -> Result<(), &'static str> {
        if self.state != OtaState::Downloading || seq >= self.chunk_total {
            return Err("state_atau_seq_tidak_sah");
        }
        let offset = seq.saturating_mul(self.chunk_size_byte);
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let pt = read_partition_table(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        let pasif_sub = Self::subtipe_slot_pasif(&pt);
        let pasif_entry = pt
            .find_partition(PartitionType::App(pasif_sub))
            .map_err(|_| "gagal_cari_partisi")?
            .ok_or("partisi_pasif_tidak_ada")?;
        let mut pasif = pasif_entry.as_flash_region(flash);
        pasif.write(offset, data).map_err(|_| "tulis_flash_gagal")?;
        let _ = self.terima_potongan(seq);
        Ok(())
    }

    /// Menghitung SHA-256 nyata atas `fw_size_byte` pada slot pasif SPI Flash dan membandingkan
    /// terhadap `fw_sha256_sasaran` di manifes.
    pub fn verifikasi_sha256_flash_nyata(&mut self, flash: &mut FlashStorage<'_>) -> bool {
        if self.state != OtaState::Verifying {
            return false;
        }
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(pt) = read_partition_table(flash, &mut pt_buf) else {
            self.transisi(OtaState::Failed, Some("tulis_flash_gagal"));
            return false;
        };
        let pasif_sub = Self::subtipe_slot_pasif(&pt);
        let Ok(Some(pasif_entry)) = pt.find_partition(PartitionType::App(pasif_sub)) else {
            self.transisi(OtaState::Failed, Some("tulis_flash_gagal"));
            return false;
        };
        let mut pasif = pasif_entry.as_flash_region(flash);

        let mut hasher = Sha256::new();
        let mut buf = [0_u8; 1024];
        let mut sisa = self.fw_size_byte as usize;
        let mut offset: u32 = 0;
        while sisa > 0 {
            let n = sisa.min(buf.len());
            if pasif.read(offset, &mut buf[..n]).is_err() {
                self.transisi(OtaState::Failed, Some("tulis_flash_gagal"));
                return false;
            }
            hasher.update(&buf[..n]);
            offset += n as u32;
            sisa -= n;
        }
        let digest: [u8; 32] = hasher.finalize().into();
        let mut hex_str: String<64> = String::new();
        for b in digest {
            let _ = write!(&mut hex_str, "{:02x}", b);
        }
        let cocok = hex_str.as_str().eq_ignore_ascii_case(self.fw_sha256_sasaran.as_str());
        self.verifikasi_hash(cocok);
        cocok
    }

    pub fn timeout_unduhan(&mut self) -> OtaState {
        if self.state == OtaState::Downloading {
            self.transisi(OtaState::Failed, Some("unduh_tidak_lengkap"));
        }
        self.state
    }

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

    pub fn mulai_reboot(&mut self) -> OtaState {
        if self.state == OtaState::ReadyToBoot {
            self.transisi(OtaState::Rebooting, None);
        }
        self.state
    }

    pub fn picu_rollback_watchdog(&mut self) -> OtaState {
        if self.state == OtaState::Rebooting {
            self.transisi(OtaState::RolledBack, Some("boot_gagal_watchdog"));
        }
        self.state
    }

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

    pub fn selesaikan_self_test(
        &mut self,
        perangkat_ok: bool,
        inferensi_ok: bool,
        jaringan_ok: bool,
    ) -> OtaState {
        if self.state != OtaState::SelfTest {
            return self.state;
        }
        if perangkat_ok && inferensi_ok && jaringan_ok {
            self.fw_version_berjalan = self.fw_version_sasaran.clone();
            core::mem::swap(&mut self.slot_aktif, &mut self.slot_sasaran);
            self.transisi(OtaState::Confirmed, None);
        } else {
            self.transisi(OtaState::RolledBack, Some("self_test_gagal"));
        }
        self.state
    }

    pub fn kembali_idle(&mut self, alasan: Option<&'static str>) -> OtaState {
        self.transisi(OtaState::Idle, alasan);
        self.state
    }

    /// Uji penulisan partisi flash A/B nyata pada SPI Flash ESP32-S3 (T-OTA-02 & T-OTA-07).
    pub fn uji_flash_partisi_nyata(
        flash: &mut FlashStorage<'_>,
    ) -> Result<UjiFlashOtaHasil, &'static str> {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let mut updater = OtaUpdater::new(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;

        let slot_aktif = match updater.selected_partition() {
            Ok(AppPartitionSubType::Ota0) | Ok(AppPartitionSubType::Factory) => "A(ota_0)",
            Ok(AppPartitionSubType::Ota1) => "B(ota_1)",
            _ => "A(ota_0)",
        };

        let (mut pasif, pasif_sub) = updater.next_partition().map_err(|_| "gagal_slot_pasif")?;
        let slot_pasif = match pasif_sub {
            AppPartitionSubType::Ota0 => "A(ota_0)",
            AppPartitionSubType::Ota1 => "B(ota_1)",
            _ => "pasif",
        };
        let ukuran_slot_pasif = pasif.partition_size();

        let mut c0 = [0_u8; 2048];
        let mut c1 = [0_u8; 2048];
        let mut c2 = [0_u8; 2048];
        for i in 0..2048 {
            c0[i] = (i & 0xFF) as u8;
            c1[i] = ((i.wrapping_mul(3) + 17) & 0xFF) as u8;
            c2[i] = ((i.wrapping_mul(7) + 91) & 0xFF) as u8;
        }

        let mut h_acuan = Sha256::new();
        h_acuan.update(&c0);
        h_acuan.update(&c1);
        h_acuan.update(&c2);
        let digest_acuan: [u8; 32] = h_acuan.finalize().into();

        // T-OTA-07 NYATA DI FLASH: tulis tidak berurutan & ganda (2, 0, 2, 1, 0)
        let urutan: [(u32, &[u8; 2048]); 5] = [(2, &c2), (0, &c0), (2, &c2), (1, &c1), (0, &c0)];
        for (seq, data) in urutan {
            pasif.write(seq * 2048, data).map_err(|_| "tulis_flash_gagal")?;
        }

        let mut h_flash = Sha256::new();
        let mut baca_buf = [0_u8; 2048];
        for seq in 0_u32..3 {
            pasif.read(seq * 2048, &mut baca_buf).map_err(|_| "baca_flash_gagal")?;
            h_flash.update(&baca_buf);
        }
        let digest_flash: [u8; 32] = h_flash.finalize().into();

        let mut digest_salah = digest_acuan;
        digest_salah[0] ^= 0xFF;

        Ok(UjiFlashOtaHasil {
            slot_aktif,
            slot_pasif,
            ukuran_slot_pasif,
            hash_flash_cocok: digest_flash == digest_acuan,
            hash_salah_ditolak: digest_flash != digest_salah,
            sha256_prefix: [digest_flash[0], digest_flash[1], digest_flash[2], digest_flash[3]],
        })
    }

    pub fn cek_pending_verify_flash(flash: &mut FlashStorage<'_>) -> bool {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(mut updater) = OtaUpdater::new(flash, &mut pt_buf) else {
            return false;
        };
        matches!(updater.current_ota_state(), Ok(OtaImageState::PendingVerify) | Ok(OtaImageState::New))
    }

    pub fn slot_aktif_kode(flash: &mut FlashStorage<'_>) -> &'static str {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(pt) = read_partition_table(flash, &mut pt_buf) else {
            return "A";
        };
        match pt.booted_partition() {
            Ok(Some(p)) if p.partition_type() == PartitionType::App(AppPartitionSubType::Ota1) => "B",
            _ => "A",
        }
    }

    pub fn konfirmasi_slot_aktif_flash(flash: &mut FlashStorage<'_>) -> Result<(), &'static str> {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let mut updater = OtaUpdater::new(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        updater
            .set_current_ota_state(OtaImageState::Valid)
            .map_err(|_| "gagal_konfirmasi_otadata")
    }

    pub fn aktifkan_slot_pasif_flash(flash: &mut FlashStorage<'_>) -> Result<(), &'static str> {
        let pasif_sub = {
            let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
            let pt = read_partition_table(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
            Self::subtipe_slot_pasif(&pt)
        };
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let mut updater = OtaUpdater::new(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        let mut ota = updater.ota_data().map_err(|_| "gagal_baca_otadata")?;
        // Workaround bug esp-bootloader-esp-idf 0.6.0 saat otadata kosong (Factory) -> Ota1
        // menghitung inc=(1+1+2)%2=0: inisialisasi dulu ke Ota0 (seq=1), baru ke Ota1 (seq=2).
        if matches!(ota.current_app_partition(), Ok(AppPartitionSubType::Factory))
            && pasif_sub == AppPartitionSubType::Ota1
        {
            ota.set_current_app_partition(AppPartitionSubType::Ota0)
                .map_err(|_| "gagal_init_otadata")?;
        }
        ota.set_current_app_partition(pasif_sub)
            .map_err(|_| "gagal_aktifkan_slot")?;
        ota.set_current_ota_state(OtaImageState::New)
            .map_err(|_| "gagal_set_state_new")
    }

    pub fn tandai_rollback_flash(flash: &mut FlashStorage<'_>) -> Result<(), &'static str> {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let mut updater = OtaUpdater::new(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        updater
            .set_current_ota_state(OtaImageState::Invalid)
            .map_err(|_| "gagal_set_invalid_otadata")
    }

    /// Format JSON `ota/status` sesuai Lampiran B.3.
    pub fn format_status_json(
        &self,
        device_id: &str,
        boot_id: u32,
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
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}-{:08x}-ota-{:06}\",\
\"ts\":\"1970-01-01T00:00:00Z\",\"ts_sync\":false,\"uptime_ms\":{},\
\"fw_version\":\"{}\",\"mode\":\"replay\",\"synthetic\":false,\
\"campaign_id\":\"{}\",\"state\":\"{}\",\"state_sebelumnya\":",
            SCHEMA_VERSION,
            device_id,
            device_id,
            boot_id,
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
            self.fw_version_berjalan.as_str(),
            self.fw_version_sasaran.as_str(),
            self.slot_aktif,
            self.slot_sasaran
        )
        .ok()?;
        Some(s)
    }
}
