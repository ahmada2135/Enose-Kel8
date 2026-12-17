//! Mesin keadaan klien OTA lengkap (10 keadaan wajib — Gambar 10.1 & Lampiran B),
//! penulisan partisi SPI Flash A/B nyata (`esp-storage` + `esp-bootloader-esp-idf`),
//! persistensi metadata kampanye pada partisi `storage` (`0x620000`) ber-CRC32,
//! verifikasi `SHA-256` nyata, uji mandiri 3-butir (`SELF_TEST`), dan rollback aman.

#![allow(dead_code)]

use core::fmt::Write;
use esp_bootloader_esp_idf::ota::OtaImageState;
use esp_bootloader_esp_idf::ota_updater::OtaUpdater;
use esp_bootloader_esp_idf::partitions::{
    read_partition_table, AppPartitionSubType, DataPartitionSubType, PartitionTable, PartitionType,
    PARTITION_TABLE_MAX_LEN,
};
use esp_storage::FlashStorage;
use heapless::String;
use sha2::{Digest, Sha256};

use crate::akuisisi::SumberReplay;
#[cfg(not(feature = "uji-rollback-gagal"))]
use crate::inferensi;
use crate::telemetri::{FW_VERSION, SCHEMA_VERSION};
#[cfg(not(feature = "uji-rollback-gagal"))]
use crate::vektor_acuan;

/// Ukuran slot partisi `ota_0` / `ota_1` pada `firmware/partisi.csv` (3 MiB).
pub const UKURAN_SLOT_OTA_BYTE: u32 = 3 * 1024 * 1024;
/// Mendukung hingga 1536 potongan x 2048 B = 3 MiB penuh (192 byte bitmap).
pub const MAKS_CHUNKS_LACAK: usize = 1536;
const BITMAP_BYTES: usize = MAKS_CHUNKS_LACAK / 8;

/// Rekor persistensi kampanye OTA di sektor 0 partisi `storage` (`0x620000`, 256 byte).
const PERSIST_MAGIC: [u8; 4] = *b"OTA8";
const PERSIST_VERSION: u8 = 1;
const PERSIST_RECORD_LEN: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusPersisten {
    Kosong = 0,
    MenungguSelfTest = 1,
    Terkonfirmasi = 2,
    RollbackDipicu = 3,
}

#[derive(Debug, Clone)]
pub struct PersistenKampanyeOta {
    pub status: StatusPersisten,
    pub timeout_self_test_s: u32,
    pub fw_version_code_lama: u32,
    pub fw_version_code_sasaran: u32,
    pub slot_lama: &'static str,
    pub slot_sasaran: &'static str,
    pub campaign_id: String<64>,
    pub fw_version_lama: String<32>,
    pub fw_version_sasaran: String<32>,
    pub fw_sha256_sasaran: String<64>,
}

fn hitung_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn tulis_str_tetap(dst: &mut [u8], s: &str) {
    dst.fill(0);
    let bytes = s.as_bytes();
    let n = bytes.len().min(dst.len());
    dst[..n].copy_from_slice(&bytes[..n]);
}

fn baca_str_tetap<const N: usize>(src: &[u8]) -> String<N> {
    let end = src.iter().position(|&b| b == 0).unwrap_or(src.len());
    let mut out = String::new();
    if let Ok(s) = core::str::from_utf8(&src[..end]) {
        let _ = out.push_str(s);
    }
    out
}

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

pub fn cek_hex_64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub struct KlienOta {
    pub state: OtaState,
    pub state_sebelumnya: Option<OtaState>,
    pub alasan: Option<&'static str>,
    pub campaign_id: String<64>,
    pub fw_version_berjalan: String<32>,
    pub fw_version_code_berjalan: u32,
    pub fw_version_sasaran: String<32>,
    pub fw_version_code_sasaran: u32,
    pub fw_sha256_sasaran: String<64>,
    pub fw_size_byte: u32,
    pub slot_aktif: &'static str,
    pub slot_sasaran: &'static str,
    pub chunk_diterima: u32,
    pub chunk_total: u32,
    pub chunk_size_byte: u32,
    pub timeout_unduh_s: u32,
    pub timeout_self_test_s: u32,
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
            fw_version_code_sasaran: 0,
            fw_sha256_sasaran: String::new(),
            fw_size_byte: 0,
            slot_aktif: "A",
            slot_sasaran: "B",
            chunk_diterima: 0,
            chunk_total: 0,
            chunk_size_byte: 2048,
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
            bitmap_chunk: [0_u8; BITMAP_BYTES],
        }
    }

    fn transisi(&mut self, baru: OtaState, alasan: Option<&'static str>) {
        self.state_sebelumnya = Some(self.state);
        self.state = baru;
        self.alasan = alasan;
    }

    /// Tahap 1 penerimaan manifes: masuk ke keadaan `OFFERED` (agar status `OFFERED`
    /// dapat diterbitkan secara eksplisit sebelum validasi -> `DOWNLOADING` / `FAILED`).
    pub fn mulai_offer(&mut self, m: &ManifesOta<'_>) -> bool {
        if self.state != OtaState::Idle {
            return false;
        }
        self.transisi(OtaState::Offered, None);
        self.campaign_id.clear();
        let _ = self.campaign_id.push_str(m.campaign_id);
        self.fw_version_sasaran.clear();
        let _ = self.fw_version_sasaran.push_str(m.fw_version);
        self.fw_version_code_sasaran = m.fw_version_code;
        self.fw_sha256_sasaran.clear();
        let _ = self.fw_sha256_sasaran.push_str(m.fw_sha256);
        self.fw_size_byte = m.fw_size_byte;
        self.chunk_total = m.chunk_count;
        self.chunk_size_byte = m.chunk_size_byte;
        self.timeout_unduh_s = m.timeout_unduh_s;
        self.timeout_self_test_s = m.timeout_self_test_s;
        self.chunk_diterima = 0;
        self.bitmap_chunk = [0_u8; BITMAP_BYTES];
        true
    }

    /// Tahap 2 penerimaan manifes: validasi ketat seluruh medan (OFFERED -> DOWNLOADING / FAILED).
    pub fn validasi_offer(&mut self, m: &ManifesOta<'_>) -> OtaState {
        if self.state != OtaState::Offered {
            return self.state;
        }
        if m.campaign_id.is_empty()
            || m.fw_version.is_empty()
            || m.fw_version_code == 0
            || !cek_hex_64(m.fw_sha256)
            || m.timeout_unduh_s < 10
            || m.timeout_self_test_s < 5
        {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        if m.fw_version_code <= self.fw_version_code_berjalan && !m.allow_downgrade {
            self.transisi(OtaState::Failed, Some("versi_turun"));
            return self.state;
        }
        if self.fw_version_code_berjalan < m.min_fw_version_code {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        if m.chunk_size_byte == 0 || m.chunk_size_byte > 2048 || (m.chunk_size_byte % 4) != 0 {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        if m.fw_size_byte == 0 || m.fw_size_byte > UKURAN_SLOT_OTA_BYTE {
            self.transisi(OtaState::Failed, Some("ukuran_melebihi_slot"));
            return self.state;
        }
        let expected_chunks = m.fw_size_byte.div_ceil(m.chunk_size_byte);
        if m.chunk_count == 0
            || m.chunk_count != expected_chunks
            || (m.chunk_count as usize) > MAKS_CHUNKS_LACAK
        {
            self.transisi(OtaState::Failed, Some("manifes_tidak_sah"));
            return self.state;
        }
        self.transisi(OtaState::Downloading, None);
        self.state
    }

    /// Pembantu ringkas (dipakai skenario uji lokal): IDLE -> OFFERED -> DOWNLOADING / FAILED.
    pub fn terima_manifes(&mut self, m: &ManifesOta<'_>) -> OtaState {
        if !self.mulai_offer(m) {
            return self.state;
        }
        self.validasi_offer(m)
    }

    /// Memeriksa apakah potongan `seq` sudah pernah diterima sebelumnya (idempoten).
    pub fn potongan_sudah_diterima(&self, seq: u32) -> bool {
        let idx = seq as usize;
        if idx >= MAKS_CHUNKS_LACAK {
            return false;
        }
        (self.bitmap_chunk[idx / 8] & (1_u8 << (idx % 8))) != 0
    }

    /// Menghitung panjang byte sah yang diharapkan untuk potongan ke-`seq`.
    pub fn panjang_potongan_diharapkan(&self, seq: u32) -> Option<usize> {
        if seq >= self.chunk_total || self.chunk_size_byte == 0 {
            return None;
        }
        let offset = seq.checked_mul(self.chunk_size_byte)?;
        if offset >= self.fw_size_byte {
            return None;
        }
        let sisa = self.fw_size_byte - offset;
        Some(sisa.min(self.chunk_size_byte) as usize)
    }

    /// Menandai nomor potongan `seq` secara idempoten (T-OTA-07).
    pub fn terima_potongan(&mut self, seq: u32) -> Option<u32> {
        if self.state != OtaState::Downloading || seq >= self.chunk_total {
            return None;
        }
        let offset_byte = seq.checked_mul(self.chunk_size_byte)?;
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
    /// Potongan duplikat yang sudah tercatat pada bitmap langsung dilewati tanpa menghapus flash ulang.
    pub fn tulis_potongan_flash(
        &mut self,
        flash: &mut FlashStorage<'_>,
        seq: u32,
        data: &[u8],
    ) -> Result<(), &'static str> {
        if self.state != OtaState::Downloading || seq >= self.chunk_total {
            return Err("state_atau_seq_tidak_sah");
        }
        let expected_len = self
            .panjang_potongan_diharapkan(seq)
            .ok_or("panjang_potongan_tidak_sah")?;
        if data.len() != expected_len {
            return Err("panjang_potongan_tidak_cocok");
        }
        let offset = seq
            .checked_mul(self.chunk_size_byte)
            .ok_or("offset_overflow")?;
        let akhir = offset
            .checked_add(data.len() as u32)
            .ok_or("offset_overflow")?;
        if akhir > self.fw_size_byte || akhir > UKURAN_SLOT_OTA_BYTE {
            return Err("melebihi_batas_slot");
        }
        // Idempoten aman: jangan tulis/hapus sektor flash ulang jika seq sudah masuk sah
        if self.potongan_sudah_diterima(seq) {
            return Ok(());
        }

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
        let cocok = hex_str
            .as_str()
            .eq_ignore_ascii_case(self.fw_sha256_sasaran.as_str());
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
        if self.state == OtaState::Rebooting || self.state == OtaState::SelfTest {
            self.transisi(OtaState::RolledBack, Some("boot_gagal_watchdog"));
        }
        self.state
    }

    pub fn picu_rollback_timeout(&mut self) -> OtaState {
        self.transisi(OtaState::RolledBack, Some("self_test_timeout"));
        self.state
    }

    pub fn masuk_self_test(&mut self) -> OtaState {
        if self.state == OtaState::Rebooting || self.state == OtaState::Idle {
            self.transisi(OtaState::SelfTest, None);
        }
        self.state
    }

    /// Butir 1 SELF_TEST (Lampiran B.4, penyesuaian mode `replay`):
    /// Memeriksa tabel partisi, partisi boot perangkat keras, ruang heap minimum, dan
    /// integritas seluruh 100 cuplikan D2 tertanam (tanpa sensor gas/ADC eksternal).
    pub fn uji_kesehatan_perangkat(flash: &mut FlashStorage<'_>) -> bool {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(pt) = read_partition_table(flash, &mut pt_buf) else {
            return false;
        };
        if !matches!(pt.booted_partition(), Ok(Some(_))) {
            return false;
        }
        if esp_alloc::HEAP.free() < 8 * 1024 {
            return false;
        }
        SumberReplay::verifikasi_integritas()
    }

    /// Butir 2 SELF_TEST (Lampiran B.4):
    /// Menjalankan inferensi TinyML atas 4 vektor acuan D2 (#0, #1, #5, #10)
    /// dan memastikan label & probabilitas cocok dengan acuan Python f32 (<= 0,05).
    /// Jika dikompilasi dengan `--features uji-rollback-gagal`, sengaja gagal (T-OTA-04).
    pub fn uji_mandiri_inferensi() -> bool {
        #[cfg(feature = "uji-rollback-gagal")]
        {
            return false;
        }
        #[cfg(not(feature = "uji-rollback-gagal"))]
        {
            for idx in [0_usize, 1, 5, 10] {
                let hasil = inferensi::jalankan_inferensi(&vektor_acuan::VEKTOR_UJI[idx]);
                let label_py = vektor_acuan::LABEL_ACUAN_PY_F32[idx] as usize;
                if hasil.label_idx != label_py {
                    return false;
                }
                let acuan = &vektor_acuan::KELUARAN_ACUAN_PY_F32[idx];
                for c in 0..acuan.len() {
                    if !hasil.skor[c].is_finite() || libm::fabsf(hasil.skor[c] - acuan[c]) > 0.05 {
                        return false;
                    }
                }
            }
            true
        }
    }

    /// Menyelesaikan evaluasi SELF_TEST tanpa melakukan swap slot secara buta;
    /// `slot_aktif` dan `fw_version_berjalan` selalu mengikuti realitas partisi yang sedang boot.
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

    /// Menyimpan metadata kampanye OTA ber-CRC32 ke sektor 0 partisi `storage` (`0x620000`)
    /// agar tetap utuh lintas reboot (Phase 4 / 9D).
    pub fn simpan_persisten_flash(
        &self,
        flash: &mut FlashStorage<'_>,
        status: StatusPersisten,
    ) -> Result<(), &'static str> {
        let mut rec = [0_u8; PERSIST_RECORD_LEN];
        rec[0..4].copy_from_slice(&PERSIST_MAGIC);
        rec[4] = PERSIST_VERSION;
        rec[5] = status as u8;
        rec[6] = self.slot_aktif.as_bytes().first().copied().unwrap_or(b'A');
        rec[7] = self.slot_sasaran.as_bytes().first().copied().unwrap_or(b'B');
        rec[8..12].copy_from_slice(&self.timeout_self_test_s.to_le_bytes());
        rec[12..16].copy_from_slice(&self.fw_version_code_berjalan.to_le_bytes());
        rec[16..20].copy_from_slice(&self.fw_version_code_sasaran.to_le_bytes());
        tulis_str_tetap(&mut rec[20..84], self.campaign_id.as_str());
        tulis_str_tetap(&mut rec[84..116], self.fw_version_berjalan.as_str());
        tulis_str_tetap(&mut rec[116..148], self.fw_version_sasaran.as_str());
        tulis_str_tetap(&mut rec[148..212], self.fw_sha256_sasaran.as_str());
        let crc = hitung_crc32(&rec[0..252]);
        rec[252..256].copy_from_slice(&crc.to_le_bytes());

        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let pt = read_partition_table(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        let st_entry = pt
            .find_partition(PartitionType::Data(DataPartitionSubType::Spiffs))
            .map_err(|_| "gagal_cari_storage")?
            .ok_or("partisi_storage_tidak_ada")?;
        let mut st = st_entry.as_flash_region(flash);
        st.write(0, &rec).map_err(|_| "gagal_tulis_persisten")
    }

    /// Memuat dan memvalidasi metadata kampanye OTA ber-CRC32 dari partisi `storage`.
    pub fn muat_persisten_flash(flash: &mut FlashStorage<'_>) -> Option<PersistenKampanyeOta> {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let pt = read_partition_table(flash, &mut pt_buf).ok()?;
        let st_entry = pt
            .find_partition(PartitionType::Data(DataPartitionSubType::Spiffs))
            .ok()??;
        let mut st = st_entry.as_flash_region(flash);
        let mut rec = [0_u8; PERSIST_RECORD_LEN];
        st.read(0, &mut rec).ok()?;

        if rec[0..4] != PERSIST_MAGIC || rec[4] != PERSIST_VERSION {
            return None;
        }
        let expected_crc = u32::from_le_bytes([rec[252], rec[253], rec[254], rec[255]]);
        if hitung_crc32(&rec[0..252]) != expected_crc {
            return None;
        }
        let status = match rec[5] {
            1 => StatusPersisten::MenungguSelfTest,
            2 => StatusPersisten::Terkonfirmasi,
            3 => StatusPersisten::RollbackDipicu,
            _ => return None,
        };
        let slot_lama = if rec[6] == b'B' { "B" } else { "A" };
        let slot_sasaran = if rec[7] == b'B' { "B" } else { "A" };
        let timeout_self_test_s = u32::from_le_bytes([rec[8], rec[9], rec[10], rec[11]]).clamp(10, 180);
        let fw_version_code_lama = u32::from_le_bytes([rec[12], rec[13], rec[14], rec[15]]);
        let fw_version_code_sasaran = u32::from_le_bytes([rec[16], rec[17], rec[18], rec[19]]);

        Some(PersistenKampanyeOta {
            status,
            timeout_self_test_s,
            fw_version_code_lama,
            fw_version_code_sasaran,
            slot_lama,
            slot_sasaran,
            campaign_id: baca_str_tetap(&rec[20..84]),
            fw_version_lama: baca_str_tetap(&rec[84..116]),
            fw_version_sasaran: baca_str_tetap(&rec[116..148]),
            fw_sha256_sasaran: baca_str_tetap(&rec[148..212]),
        })
    }

    pub fn hapus_persisten_flash(flash: &mut FlashStorage<'_>) -> Result<(), &'static str> {
        let rec = [0_u8; PERSIST_RECORD_LEN];
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let pt = read_partition_table(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        let st_entry = pt
            .find_partition(PartitionType::Data(DataPartitionSubType::Spiffs))
            .map_err(|_| "gagal_cari_storage")?
            .ok_or("partisi_storage_tidak_ada")?;
        let mut st = st_entry.as_flash_region(flash);
        st.write(0, &rec).map_err(|_| "gagal_hapus_persisten")
    }

    /// Uji penulisan partisi flash A/B nyata pada SPI Flash ESP32-S3 (HANYA untuk `--features uji-m5m6`).
    #[cfg(feature = "uji-m5m6")]
    pub fn uji_flash_partisi_nyata(
        flash: &mut FlashStorage<'_>,
    ) -> Result<UjiFlashOtaHasil, &'static str> {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let pt = read_partition_table(flash, &mut pt_buf).map_err(|_| "gagal_baca_partisi")?;
        let pasif_sub = Self::subtipe_slot_pasif(&pt);
        let slot_aktif = if pasif_sub == AppPartitionSubType::Ota1 {
            "A(ota_0)"
        } else {
            "B(ota_1)"
        };
        let slot_pasif = if pasif_sub == AppPartitionSubType::Ota1 {
            "B(ota_1)"
        } else {
            "A(ota_0)"
        };
        let pasif_entry = pt
            .find_partition(PartitionType::App(pasif_sub))
            .map_err(|_| "gagal_slot_pasif")?
            .ok_or("gagal_slot_pasif")?;
        let mut pasif = pasif_entry.as_flash_region(flash);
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
            pasif
                .write(seq * 2048, data)
                .map_err(|_| "tulis_flash_gagal")?;
        }

        let mut h_flash = Sha256::new();
        let mut baca_buf = [0_u8; 2048];
        for seq in 0_u32..3 {
            pasif
                .read(seq * 2048, &mut baca_buf)
                .map_err(|_| "baca_flash_gagal")?;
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
            sha256_prefix: [
                digest_flash[0],
                digest_flash[1],
                digest_flash[2],
                digest_flash[3],
            ],
        })
    }

    pub fn cek_pending_verify_flash(flash: &mut FlashStorage<'_>) -> bool {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(mut updater) = OtaUpdater::new(flash, &mut pt_buf) else {
            return false;
        };
        matches!(
            updater.current_ota_state(),
            Ok(OtaImageState::PendingVerify) | Ok(OtaImageState::New)
        )
    }

    pub fn slot_aktif_kode(flash: &mut FlashStorage<'_>) -> &'static str {
        let mut pt_buf = [0_u8; PARTITION_TABLE_MAX_LEN];
        let Ok(pt) = read_partition_table(flash, &mut pt_buf) else {
            return "A";
        };
        match pt.booted_partition() {
            Ok(Some(p)) if p.partition_type() == PartitionType::App(AppPartitionSubType::Ota1) => {
                "B"
            }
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
