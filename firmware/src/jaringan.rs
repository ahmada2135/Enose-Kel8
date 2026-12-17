//! Modul jaringan Wi-Fi + DHCP + DNS + TLS 1.3 (terverifikasi CA) + Klien MQTT 3.1.1 nyata (`no_std` + Embassy).
//!
//! Perbaikan P0/P1:
//! - Verifikasi sertifikat X.509 CA broker (`DigiCert Global Root CA` -> cross-signed G2 -> intermediate -> leaf)
//!   + SAN/CN + tanda tangan TLS 1.3 melalui `embedded_tls::pki::CertVerifier` (`--features tls-verify`, aktif bawaan).
//! - Validasi ketat `PUBACK`, `SUBACK` (termasuk kode tolak `0x80`), dan `PINGRESP` berbatas waktu.
//! - Telemetri kesehatan nyata: `rssi_dbm` dari `WifiController::rssi()`, `reset_reason` dari perangkat keras
//!   `esp_hal::system::reset_reason()`, `heap_bebas_byte` aktual, dan `slot_aktif` dari MMU.
//! - `sumber_cuplikan` asli sesuai Kontrak v1.0 (`D2:batchXX:barisYYYYY`).
//! - Validasi ketat `ota/offer` & `ota/chunk` (wajib `chunk_sha256`), persistensi kampanye di partisi `storage`,
//!   uji mandiri 3-butir nyata (`SELF_TEST`), dan pemulihan *watchdog* / *rollback* otomatis.

#![allow(dead_code)]

use core::fmt::Write as _;
use core::hint::black_box;
use core::net::Ipv4Addr;
use core::sync::atomic::{AtomicI32, Ordering};

use embassy_executor::Spawner;
use embassy_net::dns::DnsQueryType;
use embassy_net::tcp::TcpSocket;
use embassy_net::{Config as NetConfig, IpAddress, Runner, Stack, StackResources};
use embassy_time::{with_timeout, Duration, Timer};
use embedded_io_async::{Read as AsyncRead, Write as AsyncWrite};
use embedded_tls::{Aes128GcmSha256, TlsConfig, TlsConnection, TlsContext};
#[cfg(feature = "tls-verify")]
use embedded_tls::{Certificate, CryptoProvider, NoClock, TlsError, TlsVerifier};
#[cfg(not(feature = "tls-verify"))]
use embedded_tls::UnsecureProvider;
use esp_hal::peripherals::{TIMG1, WIFI};
use esp_hal::rng::Rng;
use esp_hal::system::software_reset;
use esp_hal::time::{Duration as HalDuration, Instant};
use esp_hal::timer::timg::{MwdtStage, Wdt};
use esp_println::println;
use esp_radio::wifi::sta::StationConfig;
use esp_radio::wifi::{AuthenticationMethodConfig, Config as WifiConfig, Interface, WifiController};
use esp_storage::FlashStorage;
use heapless::{String, Vec};
use rand_core::{CryptoRng, Error as RandError, RngCore};
use sha2::{Digest, Sha256};
use static_cell::StaticCell;

use crate::akuisisi::SumberReplay;
#[cfg(feature = "tls-verify")]
use crate::ca_emqx::EMQX_ROOT_CA_DER;
use crate::inferensi;
use crate::ota::{
    cek_hex_64, KlienOta, ManifesOta, OtaState, PersistenKampanyeOta, StatusPersisten,
};
use crate::telemetri::{
    buat_muatan_health, buat_muatan_inference, buat_muatan_online, buat_muatan_ota_ack,
    PembatasLaju, FW_VERSION,
};

/// RSSI aktual dari `WifiController::rssi()`, diperbarui berkala (0 jika belum terbaca).
static RSSI_TERAKHIR_DBM: AtomicI32 = AtomicI32::new(0);

/// Pembungkus RNG perangkat keras ESP32-S3 untuk `rand_core 0.6` (`RngCore + CryptoRng`).
struct EspCryptoRng(Rng);

impl RngCore for EspCryptoRng {
    fn next_u32(&mut self) -> u32 {
        self.0.random()
    }
    fn next_u64(&mut self) -> u64 {
        ((self.0.random() as u64) << 32) | (self.0.random() as u64)
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.0.read(dest);
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RandError> {
        self.0.read(dest);
        Ok(())
    }
}

impl CryptoRng for EspCryptoRng {}

/// Penyedia kripto TLS 1.3 terverifikasi: memeriksa rantai X.509 hingga Root CA publik
/// (`DigiCert Global Root CA`), kecocokan nama host SAN/CN, dan tanda tangan server TLS 1.3.
/// Catatan: memakai `NoClock` karena perangkat tidak menjalankan SNTP (`ts_sync: false`).
#[cfg(feature = "tls-verify")]
struct VerifiedTlsProvider<'a> {
    rng: EspCryptoRng,
    verifier: embedded_tls::pki::CertVerifier<'a, Aes128GcmSha256, NoClock, 4608>,
}

#[cfg(feature = "tls-verify")]
impl<'a> VerifiedTlsProvider<'a> {
    fn new(rng: EspCryptoRng, ca_der: &'a [u8]) -> Self {
        Self {
            rng,
            verifier: embedded_tls::pki::CertVerifier::new(Certificate::X509(ca_der)),
        }
    }
}

#[cfg(feature = "tls-verify")]
impl CryptoProvider for VerifiedTlsProvider<'_> {
    type CipherSuite = Aes128GcmSha256;
    type Signature = [u8; 0];

    fn rng(&mut self) -> impl RngCore + CryptoRng {
        &mut self.rng
    }

    fn verifier(&mut self) -> Result<&mut impl TlsVerifier<Self::CipherSuite>, TlsError> {
        Ok(&mut self.verifier)
    }
}

pub const MQTT_TENANT: &str = match option_env!("MQTT_TENANT") {
    Some(v) => v,
    None => "kel08",
};

pub const MQTT_DEVICE_ID: &str = match option_env!("MQTT_DEVICE_ID") {
    Some(v) => v,
    None => "g08-b01",
};

pub const WIFI_SSID: Option<&str> = option_env!("WIFI_SSID");
pub const WIFI_PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");
pub const MQTT_BROKER_HOST: Option<&str> = option_env!("MQTT_BROKER_HOST");
pub const MQTT_BROKER_PORT_STR: Option<&str> = option_env!("MQTT_BROKER_PORT");
pub const MQTT_USERNAME: Option<&str> = option_env!("MQTT_USERNAME");
pub const MQTT_PASSWORD: Option<&str> = option_env!("MQTT_PASSWORD");

const fn parse_u32_const(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut acc: u32 = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= b'0' && b <= b'9' {
            acc = acc.saturating_mul(10).saturating_add((b - b'0') as u32);
        }
        i += 1;
    }
    if acc == 0 {
        1
    } else {
        acc
    }
}

pub const FW_VERSION_CODE: u32 = match option_env!("FW_VERSION_CODE") {
    Some(v) => parse_u32_const(v),
    None => 1,
};

static STACK_RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();
static TLS_RX_BUF: StaticCell<[u8; 16640]> = StaticCell::new();
static TLS_TX_BUF: StaticCell<[u8; 4096]> = StaticCell::new();
static MQTT_STREAM_BUF: StaticCell<[u8; 1024]> = StaticCell::new();
static MQTT_PKT_BUF: StaticCell<[u8; 4300]> = StaticCell::new();
static OTA_CHUNK_BUF: StaticCell<[u8; 2048]> = StaticCell::new();

fn tulis_remaining_length<const N: usize>(buf: &mut Vec<u8, N>, mut len: usize) -> bool {
    loop {
        let mut byte = (len % 128) as u8;
        len /= 128;
        if len > 0 {
            byte |= 0x80;
        }
        if buf.push(byte).is_err() {
            return false;
        }
        if len == 0 {
            return true;
        }
    }
}

fn tulis_str_utf8<const N: usize>(buf: &mut Vec<u8, N>, s: &[u8]) -> bool {
    let n = s.len();
    if n > u16::MAX as usize {
        return false;
    }
    buf.push((n >> 8) as u8).is_ok()
        && buf.push((n & 0xFF) as u8).is_ok()
        && buf.extend_from_slice(s).is_ok()
}

/// Membangun paket MQTT 3.1.1 `CONNECT` dengan LWT `state/online` (QoS 1, retained)
/// serta opsional username & password (Bagian 9.4 & 9.5, T-MQTT-03).
pub fn buat_paket_connect_lwt(
    client_id: &str,
    will_topic: &str,
    will_payload: &[u8],
    keepalive_s: u16,
) -> Option<Vec<u8, 1024>> {
    buat_paket_connect_auth(
        client_id,
        will_topic,
        will_payload,
        keepalive_s,
        MQTT_USERNAME,
        MQTT_PASSWORD,
    )
}

pub fn buat_paket_connect_auth(
    client_id: &str,
    will_topic: &str,
    will_payload: &[u8],
    keepalive_s: u16,
    username: Option<&str>,
    password: Option<&str>,
) -> Option<Vec<u8, 1024>> {
    let mut body: Vec<u8, 1000> = Vec::new();
    if !tulis_str_utf8(&mut body, b"MQTT") {
        return None;
    }
    body.push(0x04).ok()?; // MQTT 3.1.1

    // CleanSession(0x02) | WillFlag(0x04) | WillQoS1(0x08) | WillRetain(0x20) = 0x2E
    let mut flags: u8 = 0x2E;
    if username.is_some() {
        flags |= 0x80;
        if password.is_some() {
            flags |= 0x40;
        }
    }
    body.push(flags).ok()?;
    body.push((keepalive_s >> 8) as u8).ok()?;
    body.push((keepalive_s & 0xFF) as u8).ok()?;

    if !tulis_str_utf8(&mut body, client_id.as_bytes()) {
        return None;
    }
    if !tulis_str_utf8(&mut body, will_topic.as_bytes()) {
        return None;
    }
    if !tulis_str_utf8(&mut body, will_payload) {
        return None;
    }
    if let Some(u) = username {
        if !tulis_str_utf8(&mut body, u.as_bytes()) {
            return None;
        }
        if let Some(p) = password {
            if !tulis_str_utf8(&mut body, p.as_bytes()) {
                return None;
            }
        }
    }

    let mut pkt: Vec<u8, 1024> = Vec::new();
    pkt.push(0x10).ok()?; // CONNECT
    if !tulis_remaining_length(&mut pkt, body.len()) {
        return None;
    }
    pkt.extend_from_slice(&body).ok()?;
    Some(pkt)
}

/// Membangun paket MQTT 3.1.1 `PUBLISH` (QoS 0 atau QoS 1, opsional retained).
pub fn buat_paket_publish(
    topic: &str,
    payload: &[u8],
    qos: u8,
    retained: bool,
    packet_id: u16,
) -> Option<Vec<u8, 1536>> {
    let mut body: Vec<u8, 1500> = Vec::new();
    if !tulis_str_utf8(&mut body, topic.as_bytes()) {
        return None;
    }
    if qos == 1 {
        body.push((packet_id >> 8) as u8).ok()?;
        body.push((packet_id & 0xFF) as u8).ok()?;
    }
    body.extend_from_slice(payload).ok()?;

    let mut flags: u8 = 0x30;
    if qos == 1 {
        flags |= 0x02;
    }
    if retained {
        flags |= 0x01;
    }

    let mut pkt: Vec<u8, 1536> = Vec::new();
    pkt.push(flags).ok()?;
    if !tulis_remaining_length(&mut pkt, body.len()) {
        return None;
    }
    pkt.extend_from_slice(&body).ok()?;
    Some(pkt)
}

/// Membangun paket MQTT 3.1.1 `SUBSCRIBE` (QoS 1) untuk satu filter topik.
pub fn buat_paket_subscribe(topic_filter: &str, packet_id: u16) -> Option<Vec<u8, 256>> {
    let mut body: Vec<u8, 240> = Vec::new();
    body.push((packet_id >> 8) as u8).ok()?;
    body.push((packet_id & 0xFF) as u8).ok()?;
    if !tulis_str_utf8(&mut body, topic_filter.as_bytes()) {
        return None;
    }
    body.push(0x01).ok()?; // Requested QoS 1

    let mut pkt: Vec<u8, 256> = Vec::new();
    pkt.push(0x82).ok()?; // SUBSCRIBE
    if !tulis_remaining_length(&mut pkt, body.len()) {
        return None;
    }
    pkt.extend_from_slice(&body).ok()?;
    Some(pkt)
}

pub const PAKET_PINGREQ: [u8; 2] = [0xC0, 0x00];

fn buat_paket_puback(packet_id: u16) -> [u8; 4] {
    [0x40, 0x02, (packet_id >> 8) as u8, (packet_id & 0xFF) as u8]
}

// =========================================================================
// Pembantu ringan `no_std`: pengurai JSON kunci-nilai & dekoder Base64
// =========================================================================

fn cari_nilai_json<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let mut pat: String<40> = String::new();
    let _ = write!(&mut pat, "\"{}\"", key);
    let idx = json.find(pat.as_str())?;
    let rest = &json[idx + pat.len()..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(':')?;
    Some(rest.trim_start())
}

fn ekstrak_json_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let val = cari_nilai_json(json, key)?;
    let val = val.strip_prefix('"')?;
    let end = val.find('"')?;
    Some(&val[..end])
}

fn ekstrak_json_u32(json: &str, key: &str) -> Option<u32> {
    let val = cari_nilai_json(json, key)?;
    let end = val
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(val.len());
    if end == 0 {
        return None;
    }
    val[..end].parse::<u32>().ok()
}

fn ekstrak_json_bool(json: &str, key: &str) -> Option<bool> {
    let val = cari_nilai_json(json, key)?;
    if val.starts_with("true") {
        Some(true)
    } else if val.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn nilai_b64(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn dekode_base64(input: &[u8], out: &mut [u8]) -> Option<usize> {
    if input.is_empty() {
        return None;
    }
    let mut acc: u32 = 0;
    let mut bits: u8 = 0;
    let mut written: usize = 0;
    for &b in input {
        if b == b'=' || b == b' ' || b == b'\n' || b == b'\r' || b == b'\t' {
            continue;
        }
        let v = nilai_b64(b)?;
        acc = (acc << 6) | (v as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if written >= out.len() {
                return None;
            }
            out[written] = ((acc >> bits) & 0xFF) as u8;
            written += 1;
        }
    }
    if written == 0 {
        None
    } else {
        Some(written)
    }
}

fn cocok_sha256_hex(data: &[u8], expected_hex: &str) -> bool {
    if !cek_hex_64(expected_hex) {
        return false;
    }
    let digest: [u8; 32] = Sha256::digest(data).into();
    let mut hex_str: String<64> = String::new();
    for b in digest {
        let _ = write!(&mut hex_str, "{:02x}", b);
    }
    hex_str.as_str().eq_ignore_ascii_case(expected_hex)
}

// =========================================================================
// Pembaca aliran paket MQTT 3.1.1 berpenyangga (aman untuk TCP & TLS 1.3)
// =========================================================================

struct PaketMasuk {
    pkt_type: u8,
    flags: u8,
    len: usize,
    terpotong: bool,
}

struct PembacaMqtt<'a> {
    buf: &'a mut [u8],
    pos: usize,
    len: usize,
}

impl<'a> PembacaMqtt<'a> {
    fn baru(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0, len: 0 }
    }

    async fn isi_ulang<S: AsyncRead>(&mut self, stream: &mut S) -> Result<(), ()> {
        match stream.read(self.buf).await {
            Ok(0) => Err(()),
            Ok(n) => {
                self.pos = 0;
                self.len = n;
                Ok(())
            }
            Err(_) => Err(()),
        }
    }

    async fn baca_byte<S: AsyncRead>(&mut self, stream: &mut S) -> Result<u8, ()> {
        if self.pos >= self.len {
            self.isi_ulang(stream).await?;
        }
        let b = self.buf[self.pos];
        self.pos += 1;
        Ok(b)
    }

    async fn baca_persis<S: AsyncRead>(
        &mut self,
        stream: &mut S,
        mut dst: &mut [u8],
    ) -> Result<(), ()> {
        while !dst.is_empty() {
            if self.pos >= self.len {
                self.isi_ulang(stream).await?;
            }
            let avail = self.len - self.pos;
            let n = dst.len().min(avail);
            dst[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
            self.pos += n;
            dst = &mut dst[n..];
        }
        Ok(())
    }

    async fn buang_persis<S: AsyncRead>(&mut self, stream: &mut S, mut sisa: usize) -> Result<(), ()> {
        while sisa > 0 {
            if self.pos >= self.len {
                self.isi_ulang(stream).await?;
            }
            let avail = self.len - self.pos;
            let n = sisa.min(avail);
            self.pos += n;
            sisa -= n;
        }
        Ok(())
    }

    async fn baca_paket<S: AsyncRead>(
        &mut self,
        stream: &mut S,
        pkt_buf: &mut [u8],
    ) -> Result<PaketMasuk, ()> {
        let hdr = self.baca_byte(stream).await?;
        let pkt_type = hdr >> 4;
        let flags = hdr & 0x0F;

        let mut mult: usize = 1;
        let mut rem_len: usize = 0;
        for _ in 0..4 {
            let b = self.baca_byte(stream).await?;
            rem_len = rem_len.saturating_add(((b & 0x7F) as usize).saturating_mul(mult));
            if (b & 0x80) == 0 {
                break;
            }
            mult = mult.saturating_mul(128);
        }

        if rem_len <= pkt_buf.len() {
            self.baca_persis(stream, &mut pkt_buf[..rem_len]).await?;
            Ok(PaketMasuk {
                pkt_type,
                flags,
                len: rem_len,
                terpotong: false,
            })
        } else {
            self.buang_persis(stream, rem_len).await?;
            Ok(PaketMasuk {
                pkt_type,
                flags,
                len: 0,
                terpotong: true,
            })
        }
    }
}

fn urai_publish<'a>(flags: u8, body: &'a [u8]) -> Option<(&'a str, u8, Option<u16>, &'a [u8])> {
    if body.len() < 2 {
        return None;
    }
    let tlen = ((body[0] as usize) << 8) | (body[1] as usize);
    if body.len() < 2 + tlen {
        return None;
    }
    let topic = core::str::from_utf8(&body[2..2 + tlen]).ok()?;
    let qos = (flags >> 1) & 0x03;
    let mut off = 2 + tlen;
    let pid = if qos > 0 {
        if body.len() < off + 2 {
            return None;
        }
        let p = ((body[off] as u16) << 8) | (body[off + 1] as u16);
        off += 2;
        Some(p)
    } else {
        None
    };
    Some((topic, qos, pid, &body[off..]))
}

// =========================================================================
// Jaringan Wi-Fi, DNS, Watchdog, dan Sesi MQTT + OTA Nyata
// =========================================================================

fn parse_ipv4(s: &str) -> Option<Ipv4Addr> {
    let mut octets = [0_u8; 4];
    let mut idx = 0;
    for part in s.split('.') {
        if idx >= 4 {
            return None;
        }
        octets[idx] = part.parse::<u8>().ok()?;
        idx += 1;
    }
    if idx == 4 {
        Some(Ipv4Addr::new(octets[0], octets[1], octets[2], octets[3]))
    } else {
        None
    }
}

fn parse_port() -> u16 {
    MQTT_BROKER_PORT_STR
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(1883)
}

#[embassy_executor::task]
async fn net_runner_task(mut runner: Runner<'static, Interface>) {
    runner.run().await;
}

#[embassy_executor::task]
async fn wifi_connection_task(
    mut controller: WifiController<'static>,
    ssid: &'static str,
    pass: Option<&'static str>,
) {
    loop {
        let auth = match pass {
            Some(p) if !p.is_empty() => match p.try_into() {
                Ok(pw) => AuthenticationMethodConfig::Wpa2Personal(pw),
                Err(_) => {
                    println!("[WIFI] Format password tidak valid.");
                    Timer::after(Duration::from_secs(10)).await;
                    continue;
                }
            },
            _ => AuthenticationMethodConfig::Open,
        };

        let Ok(ssid_val) = ssid.try_into() else {
            println!("[WIFI] Format SSID tidak valid.");
            Timer::after(Duration::from_secs(10)).await;
            return;
        };

        let cfg = WifiConfig::Station(
            StationConfig::default()
                .with_ssid(ssid_val)
                .with_authentication(auth),
        );
        if let Err(e) = controller.set_config(&cfg) {
            println!("[WIFI] Gagal set_config: {:?}", e);
            Timer::after(Duration::from_secs(5)).await;
            continue;
        }

        println!("[WIFI] Menyambung ke SSID '{}' ...", ssid);
        match controller.connect_async().await {
            Ok(_) => {
                if let Ok(r) = controller.rssi() {
                    RSSI_TERAKHIR_DBM.store(r, Ordering::Relaxed);
                }
                println!(
                    "[WIFI] Tersambung (RSSI={} dBm)! Memantau sambungan & RSSI aktual...",
                    RSSI_TERAKHIR_DBM.load(Ordering::Relaxed)
                );
                // Perbarui RSSI aktual setiap 5 detik sambil menunggu putus sambungan
                loop {
                    match with_timeout(
                        Duration::from_secs(5),
                        controller.wait_for_disconnect_async(),
                    )
                    .await
                    {
                        Err(_) => {
                            if let Ok(r) = controller.rssi() {
                                RSSI_TERAKHIR_DBM.store(r, Ordering::Relaxed);
                            }
                        }
                        Ok(_) => {
                            RSSI_TERAKHIR_DBM.store(0, Ordering::Relaxed);
                            println!("[WIFI] Sambungan terputus, mencoba ulang dalam 5 detik...");
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                RSSI_TERAKHIR_DBM.store(0, Ordering::Relaxed);
                println!("[WIFI] Gagal tersambung: {:?}, coba lagi 5 detik...", e);
            }
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

async fn kirim_semua<S: AsyncWrite>(stream: &mut S, data: &[u8]) -> Result<(), ()> {
    let mut pos = 0;
    while pos < data.len() {
        match stream.write(&data[pos..]).await {
            Ok(0) => return Err(()),
            Ok(n) => pos += n,
            Err(_) => return Err(()),
        }
    }
    stream.flush().await.map_err(|_| ())
}

async fn terbit_ota_status<S: AsyncWrite>(
    stream: &mut S,
    klien_ota: &KlienOta,
    boot_id: u32,
    msg_seq: &mut u32,
    pkt_id: &mut u16,
    t_boot: Instant,
    topik_ota_status: &str,
    camp_fallback: &str,
) -> Result<u16, ()> {
    *msg_seq = msg_seq.wrapping_add(1);
    let camp = if klien_ota.campaign_id.is_empty() {
        camp_fallback
    } else {
        klien_ota.campaign_id.as_str()
    };
    let Some(js) = klien_ota.format_status_json(
        MQTT_DEVICE_ID,
        boot_id,
        *msg_seq,
        t_boot.elapsed().as_millis(),
        camp,
    ) else {
        return Err(());
    };
    let pid = *pkt_id;
    *pkt_id = pkt_id.wrapping_add(1).max(1);
    let Some(pkt) = buat_paket_publish(topik_ota_status, js.as_bytes(), 1, false, pid) else {
        return Err(());
    };
    kirim_semua(stream, &pkt).await?;
    Ok(pid)
}

struct KonteksSesi<'a> {
    boot_id: u32,
    t_boot: Instant,
    reset_reason: &'static str,
    flash: &'a mut FlashStorage<'static>,
    wdt: &'a mut Wdt<TIMG1<'static>>,
    klien_ota: &'a mut KlienOta,
    ota_mulai_ms: &'a mut u64,
    ota_timeout_unduh_s: &'a mut u32,
    msg_seq: &'a mut u32,
    pkt_id: &'a mut u16,
    topik_ota_status: &'a str,
    topik_ota_ack: &'a str,
    chunk_buf: &'a mut [u8; 2048],
}

/// Menangani paket `PUBLISH` masuk pada `ota/offer` atau `ota/chunk` secara ketat sesuai Lampiran B.
async fn tangani_publish_masuk<S: AsyncRead + AsyncWrite>(
    stream: &mut S,
    ctx: &mut KonteksSesi<'_>,
    topic: &str,
    qos: u8,
    in_pid: Option<u16>,
    payload: &[u8],
) -> Result<(), ()> {
    if qos == 1 {
        if let Some(pid) = in_pid {
            kirim_semua(stream, &buat_paket_puback(pid)).await?;
        }
    }
    let Ok(json) = core::str::from_utf8(payload) else {
        return Ok(());
    };

    if topic.ends_with("/ota/offer") {
        // Tolak offer baru bila kampanye lain masih berjalan
        if ctx.klien_ota.state != OtaState::Idle {
            println!("[OTA] Mengabaikan offer baru karena kampanye lain sedang aktif.");
            return Ok(());
        }

        // Validasi ketat keberadaan seluruh medan wajib pada manifes (tanpa nilai bawaan diam-diam)
        let schema_ok = ekstrak_json_str(json, "schema_version") == Some("1.0");
        let dev_ok = ekstrak_json_str(json, "device_id") == Some(MQTT_DEVICE_ID);
        let enc_ok = ekstrak_json_str(json, "chunk_encoding") == Some("base64");
        let camp_opt = ekstrak_json_str(json, "campaign_id");
        let fw_ver_opt = ekstrak_json_str(json, "fw_version");
        let fw_sha_opt = ekstrak_json_str(json, "fw_sha256");
        let fw_code_opt = ekstrak_json_u32(json, "fw_version_code");
        let min_code_opt = ekstrak_json_u32(json, "min_fw_version_code");
        let allow_dg_opt = ekstrak_json_bool(json, "allow_downgrade");
        let fw_size_opt = ekstrak_json_u32(json, "fw_size_byte");
        let chunk_sz_opt = ekstrak_json_u32(json, "chunk_size_byte");
        let chunk_cnt_opt = ekstrak_json_u32(json, "chunk_count");
        let t_unduh_opt = ekstrak_json_u32(json, "timeout_unduh_s");
        let t_self_opt = ekstrak_json_u32(json, "timeout_self_test_s");

        let camp_label = camp_opt.unwrap_or("manifes-tidak-sah");
        let m = ManifesOta {
            campaign_id: camp_label,
            fw_version: fw_ver_opt.unwrap_or(""),
            fw_version_code: fw_code_opt.unwrap_or(0),
            min_fw_version_code: min_code_opt.unwrap_or(u32::MAX),
            allow_downgrade: allow_dg_opt.unwrap_or(false),
            fw_size_byte: fw_size_opt.unwrap_or(0),
            chunk_size_byte: chunk_sz_opt.unwrap_or(0),
            chunk_count: chunk_cnt_opt.unwrap_or(0),
            fw_sha256: fw_sha_opt.unwrap_or(""),
            timeout_unduh_s: t_unduh_opt.unwrap_or(0),
            timeout_self_test_s: t_self_opt.unwrap_or(0),
        };

        // 1. Masuk & terbitkan status OFFERED secara eksplisit (10-state compliance)
        let _ = ctx.klien_ota.mulai_offer(&m);
        let _ = terbit_ota_status(
            stream,
            ctx.klien_ota,
            ctx.boot_id,
            ctx.msg_seq,
            ctx.pkt_id,
            ctx.t_boot,
            ctx.topik_ota_status,
            camp_label,
        )
        .await?;

        // 2. Cek apakah semua medan wajib hadir dan sah
        let semua_medan_hadir = schema_ok
            && dev_ok
            && enc_ok
            && camp_opt.is_some()
            && fw_ver_opt.is_some()
            && fw_sha_opt.is_some()
            && fw_code_opt.is_some()
            && min_code_opt.is_some()
            && allow_dg_opt.is_some()
            && fw_size_opt.is_some()
            && chunk_sz_opt.is_some()
            && chunk_cnt_opt.is_some()
            && t_unduh_opt.is_some()
            && t_self_opt.is_some();

        let st = if !semua_medan_hadir {
            ctx.klien_ota.validasi_offer(&ManifesOta {
                fw_sha256: "",
                ..m
            })
        } else {
            ctx.klien_ota.validasi_offer(&m)
        };

        println!(
            "[OTA] Offer campaign='{}' fw={} (code={}) size={} chunks={} -> {}",
            camp_label,
            m.fw_version,
            m.fw_version_code,
            m.fw_size_byte,
            m.chunk_count,
            st.as_str()
        );
        *ctx.ota_mulai_ms = ctx.t_boot.elapsed().as_millis();
        *ctx.ota_timeout_unduh_s = m.timeout_unduh_s.max(15);

        let _ = terbit_ota_status(
            stream,
            ctx.klien_ota,
            ctx.boot_id,
            ctx.msg_seq,
            ctx.pkt_id,
            ctx.t_boot,
            ctx.topik_ota_status,
            camp_label,
        )
        .await?;

        if st == OtaState::Failed {
            ctx.klien_ota.kembali_idle(Some("kampanye_dibatalkan"));
            let _ = terbit_ota_status(
                stream,
                ctx.klien_ota,
                ctx.boot_id,
                ctx.msg_seq,
                ctx.pkt_id,
                ctx.t_boot,
                ctx.topik_ota_status,
                camp_label,
            )
            .await?;
        }
    } else if topic.ends_with("/ota/chunk") {
        if ctx.klien_ota.state != OtaState::Downloading {
            return Ok(());
        }
        // Validasi ketat device_id, campaign_id, seq, total, data, dan chunk_sha256 wajib!
        let dev_ok = ekstrak_json_str(json, "device_id") == Some(MQTT_DEVICE_ID);
        let Some(camp_in) = ekstrak_json_str(json, "campaign_id") else {
            return Ok(());
        };
        if camp_in != ctx.klien_ota.campaign_id.as_str() {
            return Ok(());
        }
        let Some(seq) = ekstrak_json_u32(json, "seq") else {
            return Ok(());
        };
        let total_ok = ekstrak_json_u32(json, "total") == Some(ctx.klien_ota.chunk_total);
        let data_b64 = ekstrak_json_str(json, "data").unwrap_or("");
        let chunk_sha_opt = ekstrak_json_str(json, "chunk_sha256");

        let mut camp_owned: String<64> = String::new();
        let _ = camp_owned.push_str(camp_in);
        let camp = camp_owned.as_str();

        let mut diterima = false;
        let mut hash_ok = false;

        if dev_ok && total_ok {
            if let (Some(n_dec), Some(expected_sha)) =
                (dekode_base64(data_b64.as_bytes(), ctx.chunk_buf), chunk_sha_opt)
            {
                // WAJIB: chunk_sha256 harus ada (64 hex) dan cocok!
                hash_ok = cocok_sha256_hex(&ctx.chunk_buf[..n_dec], expected_sha);
                if hash_ok {
                    match ctx
                        .klien_ota
                        .tulis_potongan_flash(ctx.flash, seq, &ctx.chunk_buf[..n_dec])
                    {
                        Ok(()) => {
                            diterima = true;
                            ctx.wdt.feed();
                            if ctx.klien_ota.chunk_diterima % 30 == 0
                                && ctx.klien_ota.state == OtaState::Downloading
                            {
                                let _ = terbit_ota_status(
                                    stream,
                                    ctx.klien_ota,
                                    ctx.boot_id,
                                    ctx.msg_seq,
                                    ctx.pkt_id,
                                    ctx.t_boot,
                                    ctx.topik_ota_status,
                                    camp,
                                )
                                .await;
                            }
                        }
                        Err(e) => {
                            println!("[OTA] Gagal tulis flash chunk {}: {}", seq, e);
                        }
                    }
                }
            }
        }

        // Terbitkan ota/ack sesuai Lampiran B.3
        *ctx.msg_seq = ctx.msg_seq.wrapping_add(1);
        if let Some(ack_js) = buat_muatan_ota_ack(
            MQTT_DEVICE_ID,
            ctx.boot_id,
            *ctx.msg_seq,
            ctx.t_boot.elapsed().as_millis(),
            camp,
            seq,
            diterima,
            hash_ok,
        ) {
            let pid = *ctx.pkt_id;
            *ctx.pkt_id = ctx.pkt_id.wrapping_add(1).max(1);
            if let Some(pkt) =
                buat_paket_publish(ctx.topik_ota_ack, ack_js.as_bytes(), 1, false, pid)
            {
                kirim_semua(stream, &pkt).await?;
            }
        }

        // Seluruh potongan diterima -> VERIFYING -> SHA-256 nyata -> persistensi -> aktifkan slot -> reboot
        if ctx.klien_ota.state == OtaState::Verifying {
            println!("[OTA] Seluruh potongan diterima, memverifikasi SHA-256 pada SPI Flash...");
            let _ = terbit_ota_status(
                stream,
                ctx.klien_ota,
                ctx.boot_id,
                ctx.msg_seq,
                ctx.pkt_id,
                ctx.t_boot,
                ctx.topik_ota_status,
                camp,
            )
            .await?;

            ctx.wdt.feed();
            let ok_hash = ctx.klien_ota.verifikasi_sha256_flash_nyata(ctx.flash);
            let _ = terbit_ota_status(
                stream,
                ctx.klien_ota,
                ctx.boot_id,
                ctx.msg_seq,
                ctx.pkt_id,
                ctx.t_boot,
                ctx.topik_ota_status,
                camp,
            )
            .await?;

            if ok_hash && ctx.klien_ota.state == OtaState::ReadyToBoot {
                println!("[OTA] SHA-256 cocok! Menyimpan persistensi & mengaktifkan partisi pasif...");
                let persist_ok = ctx
                    .klien_ota
                    .simpan_persisten_flash(ctx.flash, StatusPersisten::MenungguSelfTest)
                    .is_ok();
                if persist_ok && KlienOta::aktifkan_slot_pasif_flash(ctx.flash).is_ok() {
                    ctx.klien_ota.mulai_reboot();
                    let _ = terbit_ota_status(
                        stream,
                        ctx.klien_ota,
                        ctx.boot_id,
                        ctx.msg_seq,
                        ctx.pkt_id,
                        ctx.t_boot,
                        ctx.topik_ota_status,
                        camp,
                    )
                    .await;
                    Timer::after(Duration::from_millis(600)).await;
                    software_reset();
                } else {
                    let _ = KlienOta::hapus_persisten_flash(ctx.flash);
                    ctx.klien_ota.kembali_idle(Some("kampanye_dibatalkan"));
                    let _ = terbit_ota_status(
                        stream,
                        ctx.klien_ota,
                        ctx.boot_id,
                        ctx.msg_seq,
                        ctx.pkt_id,
                        ctx.t_boot,
                        ctx.topik_ota_status,
                        camp,
                    )
                    .await?;
                }
            } else {
                println!("[OTA] Verifikasi SHA-256 gagal, membatalkan kampanye.");
                ctx.klien_ota.kembali_idle(Some("kampanye_dibatalkan"));
                let _ = terbit_ota_status(
                    stream,
                    ctx.klien_ota,
                    ctx.boot_id,
                    ctx.msg_seq,
                    ctx.pkt_id,
                    ctx.t_boot,
                    ctx.topik_ota_status,
                    camp,
                )
                .await?;
            }
        }
    }
    Ok(())
}

/// Membaca paket MQTT masuk hingga menemukan ACK yang benar-benar cocok (PUBACK/SUBACK/PINGRESP)
/// dalam batas waktu 10 detik. Tidak pernah mengembalikan `Ok(())` tanpa ACK yang sah!
async fn tunggu_balasan_mqtt<S: AsyncRead + AsyncWrite>(
    stream: &mut S,
    reader: &mut PembacaMqtt<'_>,
    pkt_buf: &mut [u8],
    ctx: &mut KonteksSesi<'_>,
    expected_type: u8,
    expected_pid: Option<u16>,
) -> Result<(), ()> {
    let t_mulai = ctx.t_boot.elapsed().as_millis();
    const TIMEOUT_ACK_MS: u64 = 10_000;

    for _ in 0..64 {
        if ctx.t_boot.elapsed().as_millis().saturating_sub(t_mulai) > TIMEOUT_ACK_MS {
            println!("[MQTT] Timeout menunggu ACK tipe {}", expected_type);
            return Err(());
        }
        let pkt = reader.baca_paket(stream, pkt_buf).await?;
        if pkt.terpotong {
            continue;
        }
        match pkt.pkt_type {
            3 => {
                if let Some((topic, qos, pid, payload)) =
                    urai_publish(pkt.flags, &pkt_buf[..pkt.len])
                {
                    tangani_publish_masuk(stream, ctx, topic, qos, pid, payload).await?;
                }
            }
            4 => {
                // PUBACK: wajib 2 byte packet_id cocok
                if expected_type == 4 && pkt.len >= 2 {
                    let pid_in = ((pkt_buf[0] as u16) << 8) | (pkt_buf[1] as u16);
                    if expected_pid.is_none() || expected_pid == Some(pid_in) {
                        return Ok(());
                    }
                }
            }
            9 => {
                // SUBACK: wajib 2 byte packet_id cocok + return code != 0x80 (MQTT 3.1.1)
                if expected_type == 9 && pkt.len >= 3 {
                    let pid_in = ((pkt_buf[0] as u16) << 8) | (pkt_buf[1] as u16);
                    let rc = pkt_buf[2];
                    if expected_pid.is_none() || expected_pid == Some(pid_in) {
                        if rc <= 0x02 {
                            return Ok(());
                        } else {
                            println!("[MQTT] SUBACK ditolak broker (rc={:#x})", rc);
                            return Err(());
                        }
                    }
                }
            }
            13 => {
                if expected_type == 13 {
                    return Ok(());
                }
            }
            _ => {}
        }
    }
    println!(
        "[MQTT] Batas paket terlampaui tanpa menerima ACK tipe {}",
        expected_type
    );
    Err(())
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_sesi_mqtt<S: AsyncRead + AsyncWrite>(
    stream: &mut S,
    reader: &mut PembacaMqtt<'_>,
    pkt_buf: &mut [u8],
    chunk_buf: &mut [u8; 2048],
    flash: &mut FlashStorage<'static>,
    wdt: &mut Wdt<TIMG1<'static>>,
    boot_id: u32,
    reset_reason: &'static str,
    t_boot: Instant,
    sumber: &mut SumberReplay,
    limiter: &mut PembatasLaju,
    msg_seq: &mut u32,
    pkt_id: &mut u16,
    reconnect_count: u32,
    publish_gagal: &mut u32,
    topik_online: &str,
    topik_inf: &str,
    topik_health: &str,
    topik_ota_status: &str,
    topik_ota_ack: &str,
    topik_ota_offer: &str,
    topik_ota_chunk: &str,
) {
    let slot_aktif = KlienOta::slot_aktif_kode(flash);
    let slot_pasif = if slot_aktif == "A" { "B" } else { "A" };

    // 1. Kirim CONNECT + LWT state/online (msg_seq unik per sesi reconnect!)
    *msg_seq = msg_seq.wrapping_add(1);
    let lwt_json = buat_muatan_online(
        MQTT_DEVICE_ID,
        boot_id,
        *msg_seq,
        t_boot.elapsed().as_millis(),
        "1970-01-01T00:00:00Z",
        false,
        "offline",
        "will",
        slot_aktif,
    )
    .unwrap();
    let pkt_conn =
        buat_paket_connect_lwt(MQTT_DEVICE_ID, topik_online, lwt_json.as_bytes(), 30).unwrap();
    if kirim_semua(stream, &pkt_conn).await.is_err() {
        return;
    }

    // Baca CONNACK (type 2, len 2: [ack_flags, return_code])
    match reader.baca_paket(stream, pkt_buf).await {
        Ok(pkt) if pkt.pkt_type == 2 && pkt.len >= 2 && pkt_buf[1] == 0x00 => {
            println!(
                "[MQTT] CONNACK OK (slot={}, fw={}, boot_id={:08x}, reset={})!",
                slot_aktif, FW_VERSION, boot_id, reset_reason
            );
        }
        Ok(pkt) => {
            let rc = if pkt.len >= 2 { pkt_buf[1] } else { 0xFF };
            println!(
                "[MQTT] CONNACK ditolak (type={}, rc={:#x}), cek username/password.",
                pkt.pkt_type, rc
            );
            return;
        }
        Err(_) => {
            println!("[MQTT] Gagal membaca CONNACK, menyambung ulang...");
            return;
        }
    }

    let mut klien_ota = KlienOta::baru(FW_VERSION, FW_VERSION_CODE);
    klien_ota.slot_aktif = slot_aktif;
    klien_ota.slot_sasaran = slot_pasif;
    let mut ota_mulai_ms: u64 = 0;
    let mut ota_timeout_unduh_s: u32 = 120;

    let mut ctx = KonteksSesi {
        boot_id,
        t_boot,
        reset_reason,
        flash,
        wdt,
        klien_ota: &mut klien_ota,
        ota_mulai_ms: &mut ota_mulai_ms,
        ota_timeout_unduh_s: &mut ota_timeout_unduh_s,
        msg_seq,
        pkt_id,
        topik_ota_status,
        topik_ota_ack,
        chunk_buf,
    };

    // 2. Terbitkan state/online (online/boot, QoS 1, retained) dan wajib terima PUBACK
    *ctx.msg_seq = ctx.msg_seq.wrapping_add(1);
    let online_json = buat_muatan_online(
        MQTT_DEVICE_ID,
        boot_id,
        *ctx.msg_seq,
        t_boot.elapsed().as_millis(),
        "1970-01-01T00:00:00Z",
        false,
        "online",
        "boot",
        slot_aktif,
    )
    .unwrap();
    let pid_on = *ctx.pkt_id;
    *ctx.pkt_id = ctx.pkt_id.wrapping_add(1).max(1);
    let p_on = buat_paket_publish(topik_online, online_json.as_bytes(), 1, true, pid_on).unwrap();
    if kirim_semua(stream, &p_on).await.is_err()
        || tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_on))
            .await
            .is_err()
    {
        *publish_gagal = publish_gagal.saturating_add(1);
        return;
    }

    // 3. Pemulihan metadata kampanye OTA dari partisi `storage` & pelaksanaan SELF_TEST / laporan rollback
    let persisten: Option<PersistenKampanyeOta> = KlienOta::muat_persisten_flash(ctx.flash);
    let pending_verify = KlienOta::cek_pending_verify_flash(ctx.flash);

    if pending_verify {
        let mut camp_st: String<64> = String::new();
        let timeout_st_s: u32 = if let Some(ref p) = persisten {
            let _ = camp_st.push_str(p.campaign_id.as_str());
            ctx.klien_ota.campaign_id = p.campaign_id.clone();
            ctx.klien_ota.fw_version_sasaran = p.fw_version_sasaran.clone();
            p.timeout_self_test_s
        } else {
            let _ = camp_st.push_str("ota-pending-verify");
            30
        };

        println!(
            "[OTA] Terdeteksi PendingVerify (campaign='{}', timeout={}s)! Menjalankan SELF_TEST...",
            camp_st.as_str(),
            timeout_st_s
        );
        ctx.klien_ota.state = OtaState::Rebooting;
        ctx.klien_ota.masuk_self_test();

        // Butir 3 SELF_TEST: jaringan nyata diverifikasi dari PUBACK status SELF_TEST!
        let jaringan_ok = match terbit_ota_status(
            stream,
            ctx.klien_ota,
            boot_id,
            ctx.msg_seq,
            ctx.pkt_id,
            t_boot,
            topik_ota_status,
            camp_st.as_str(),
        )
        .await
        {
            Ok(pid_st) => {
                tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_st))
                    .await
                    .is_ok()
            }
            Err(_) => false,
        };

        // Butir 1 & 2 SELF_TEST: pemeriksaan perangkat/partisi/replay & inferensi 4 vektor acuan nyata
        let perangkat_ok = KlienOta::uji_kesehatan_perangkat(ctx.flash);
        let inferensi_ok = KlienOta::uji_mandiri_inferensi();
        let tepat_waktu = t_boot.elapsed().as_secs() <= timeout_st_s as u64;

        println!(
            "[OTA] Hasil SELF_TEST: perangkat_ok={} inferensi_ok={} jaringan_ok={} tepat_waktu={}",
            perangkat_ok, inferensi_ok, jaringan_ok, tepat_waktu
        );

        if perangkat_ok && inferensi_ok && jaringan_ok && tepat_waktu {
            // WAJIB: konfirmasi otadata dulu sebelum menerbitkan CONFIRMED!
            if KlienOta::konfirmasi_slot_aktif_flash(ctx.flash).is_ok() {
                ctx.klien_ota.selesaikan_self_test(true, true, true);
                let _ = KlienOta::hapus_persisten_flash(ctx.flash);
                // Re-arm watchdog ke jendela operasional 60 detik setelah CONFIRMED
                ctx.wdt
                    .set_timeout(MwdtStage::Stage0, HalDuration::from_millis(60_000));
                ctx.wdt.feed();
                println!("[OTA] SELF_TEST LULUS -> CONFIRMED (otadata ditandai Valid)!");
                if let Ok(pid_cf) = terbit_ota_status(
                    stream,
                    ctx.klien_ota,
                    boot_id,
                    ctx.msg_seq,
                    ctx.pkt_id,
                    t_boot,
                    topik_ota_status,
                    camp_st.as_str(),
                )
                .await
                {
                    let _ = tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_cf))
                        .await;
                }
                ctx.klien_ota.kembali_idle(Some("kampanye_selesai"));
            } else {
                println!("[OTA] Gagal menandai otadata Valid -> memicu rollback aman!");
                ctx.klien_ota.selesaikan_self_test(false, inferensi_ok, jaringan_ok);
                let _ = ctx
                    .klien_ota
                    .simpan_persisten_flash(ctx.flash, StatusPersisten::RollbackDipicu);
                let _ = KlienOta::tandai_rollback_flash(ctx.flash);
                if let Ok(pid_rb) = terbit_ota_status(
                    stream,
                    ctx.klien_ota,
                    boot_id,
                    ctx.msg_seq,
                    ctx.pkt_id,
                    t_boot,
                    topik_ota_status,
                    camp_st.as_str(),
                )
                .await
                {
                    let _ = tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_rb))
                        .await;
                }
                Timer::after(Duration::from_millis(500)).await;
                software_reset();
            }
        } else {
            if !tepat_waktu {
                ctx.klien_ota.picu_rollback_timeout();
            } else {
                ctx.klien_ota
                    .selesaikan_self_test(perangkat_ok, inferensi_ok, jaringan_ok);
            }
            let _ = ctx
                .klien_ota
                .simpan_persisten_flash(ctx.flash, StatusPersisten::RollbackDipicu);
            let _ = KlienOta::tandai_rollback_flash(ctx.flash);
            println!("[OTA] SELF_TEST GAGAL -> ROLLED_BACK, reboot ke slot lama...");
            if let Ok(pid_rb) = terbit_ota_status(
                stream,
                ctx.klien_ota,
                boot_id,
                ctx.msg_seq,
                ctx.pkt_id,
                t_boot,
                topik_ota_status,
                camp_st.as_str(),
            )
            .await
            {
                let _ =
                    tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_rb)).await;
            }
            Timer::after(Duration::from_millis(500)).await;
            software_reset();
        }
    } else if let Some(ref p) = persisten {
        // Boot kembali ke slot lama pasca rollback (baik karena self_test_gagal maupun watchdog bootloader!)
        if p.status == StatusPersisten::RollbackDipicu
            || (p.status == StatusPersisten::MenungguSelfTest && slot_aktif == p.slot_lama)
        {
            ctx.klien_ota.campaign_id = p.campaign_id.clone();
            ctx.klien_ota.fw_version_sasaran = p.fw_version_sasaran.clone();
            ctx.klien_ota.state = OtaState::Rebooting;
            if p.status == StatusPersisten::RollbackDipicu {
                ctx.klien_ota.masuk_self_test();
                ctx.klien_ota.selesaikan_self_test(false, false, false);
            } else {
                ctx.klien_ota.picu_rollback_watchdog();
            }
            println!(
                "[OTA] Pulih pada slot lama '{}' (fw={}) pasca rollback campaign='{}'!",
                slot_aktif,
                FW_VERSION,
                p.campaign_id.as_str()
            );
            if let Ok(pid_rb) = terbit_ota_status(
                stream,
                ctx.klien_ota,
                boot_id,
                ctx.msg_seq,
                ctx.pkt_id,
                t_boot,
                topik_ota_status,
                p.campaign_id.as_str(),
            )
            .await
            {
                let _ =
                    tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_rb)).await;
            }
            let _ = KlienOta::hapus_persisten_flash(ctx.flash);
            ctx.klien_ota.kembali_idle(Some("kampanye_dibatalkan"));
        }
    }

    // 4. Terbitkan status OTA IDLE & subscribe topik ota/offer + ota/chunk (validasi SUBACK)
    if let Ok(pid_idle) = terbit_ota_status(
        stream,
        ctx.klien_ota,
        boot_id,
        ctx.msg_seq,
        ctx.pkt_id,
        t_boot,
        topik_ota_status,
        "none",
    )
    .await
    {
        if tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_idle))
            .await
            .is_err()
        {
            *publish_gagal = publish_gagal.saturating_add(1);
            return;
        }
    }

    for flt in [topik_ota_offer, topik_ota_chunk] {
        let pid_sub = *ctx.pkt_id;
        *ctx.pkt_id = ctx.pkt_id.wrapping_add(1).max(1);
        if let Some(p_sub) = buat_paket_subscribe(flt, pid_sub) {
            if kirim_semua(stream, &p_sub).await.is_err()
                || tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 9, Some(pid_sub))
                    .await
                    .is_err()
            {
                return;
            }
        }
    }
    println!("[MQTT] Subscribe ota/offer & ota/chunk OK! Memulai telemetri mode replay...");

    // 5. Lingkar telemetri kontinu + penerimaan potongan OTA langsung
    let mut iter_sesi: u32 = 0;
    loop {
        ctx.wdt.feed();

        // Mode pengunduhan OTA aktif: baca paket ota/chunk secara kontinu
        while ctx.klien_ota.state == OtaState::Downloading {
            ctx.wdt.feed();
            let up_ms = t_boot.elapsed().as_millis();
            if up_ms.saturating_sub(*ctx.ota_mulai_ms)
                > (*ctx.ota_timeout_unduh_s as u64).saturating_mul(1000)
            {
                println!("[OTA] Timeout unduhan (T-OTA-03) -> FAILED -> IDLE");
                ctx.klien_ota.timeout_unduhan();
                let _ = terbit_ota_status(
                    stream,
                    ctx.klien_ota,
                    boot_id,
                    ctx.msg_seq,
                    ctx.pkt_id,
                    t_boot,
                    topik_ota_status,
                    "ota-timeout",
                )
                .await;
                ctx.klien_ota.kembali_idle(Some("kampanye_dibatalkan"));
                let _ = terbit_ota_status(
                    stream,
                    ctx.klien_ota,
                    boot_id,
                    ctx.msg_seq,
                    ctx.pkt_id,
                    t_boot,
                    topik_ota_status,
                    "ota-timeout",
                )
                .await;
                break;
            }
            match reader.baca_paket(stream, pkt_buf).await {
                Ok(pkt) if !pkt.terpotong && pkt.pkt_type == 3 => {
                    if let Some((topic, qos, pid, payload)) =
                        urai_publish(pkt.flags, &pkt_buf[..pkt.len])
                    {
                        if tangani_publish_masuk(stream, &mut ctx, topic, qos, pid, payload)
                            .await
                            .is_err()
                        {
                            return;
                        }
                    }
                }
                Ok(_) => {}
                Err(_) => {
                    // Putus koneksi di tengah unduhan -> abort bersih agar firmware aktif tetap utuh
                    println!("[OTA] Koneksi terputus saat mengunduh potongan (T-OTA-03), menyambung ulang...");
                    return;
                }
            }
        }

        let up_ms = t_boot.elapsed().as_millis();
        if limiter.boleh_terbit(up_ms) {
            let (_no, sumber_id, _label_asli, fitur) = match sumber.berikutnya() {
                Some(v) => v,
                None => {
                    sumber.ulang();
                    sumber.berikutnya().unwrap()
                }
            };
            let t0 = Instant::now();
            let hasil = inferensi::jalankan_inferensi(black_box(fitur));
            let dt_us = t0.elapsed().as_micros();

            *ctx.msg_seq = ctx.msg_seq.wrapping_add(1);
            let payload = buat_muatan_inference(
                MQTT_DEVICE_ID,
                boot_id,
                *ctx.msg_seq,
                up_ms,
                "1970-01-01T00:00:00Z",
                false,
                &hasil,
                dt_us,
                sumber_id,
            )
            .unwrap();
            let pid_inf = *ctx.pkt_id;
            *ctx.pkt_id = ctx.pkt_id.wrapping_add(1).max(1);
            let p_inf =
                buat_paket_publish(topik_inf, payload.as_bytes(), 1, false, pid_inf).unwrap();

            if kirim_semua(stream, &p_inf).await.is_err()
                || tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_inf))
                    .await
                    .is_err()
            {
                *publish_gagal = publish_gagal.saturating_add(1);
                println!("[MQTT] Kirim/PUBACK gagal, menyambung ulang...");
                return;
            }
            iter_sesi = iter_sesi.wrapping_add(1);

            if iter_sesi % 30 == 0 {
                *ctx.msg_seq = ctx.msg_seq.wrapping_add(1);
                let rssi_aktual = RSSI_TERAKHIR_DBM.load(Ordering::Relaxed);
                let hlth = buat_muatan_health(
                    MQTT_DEVICE_ID,
                    boot_id,
                    *ctx.msg_seq,
                    up_ms,
                    "1970-01-01T00:00:00Z",
                    false,
                    esp_alloc::HEAP.free() as u32,
                    rssi_aktual,
                    reconnect_count,
                    *publish_gagal,
                    ctx.reset_reason,
                    slot_aktif,
                )
                .unwrap();
                let pid_h = *ctx.pkt_id;
                *ctx.pkt_id = ctx.pkt_id.wrapping_add(1).max(1);
                if let Some(p_h) =
                    buat_paket_publish(topik_health, hlth.as_bytes(), 1, false, pid_h)
                {
                    if kirim_semua(stream, &p_h).await.is_err()
                        || tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 4, Some(pid_h))
                            .await
                            .is_err()
                    {
                        *publish_gagal = publish_gagal.saturating_add(1);
                        return;
                    }
                }
            } else if iter_sesi % 15 == 0 {
                if kirim_semua(stream, &PAKET_PINGREQ).await.is_err()
                    || tunggu_balasan_mqtt(stream, reader, pkt_buf, &mut ctx, 13, None)
                        .await
                        .is_err()
                {
                    return;
                }
            }
        }
        if ctx.klien_ota.state == OtaState::Idle {
            Timer::after(Duration::from_millis(1000)).await;
        }
    }
}

async fn resolusi_host_ipv4(stack: &Stack<'static>, host: &str) -> Option<Ipv4Addr> {
    if let Some(ip) = parse_ipv4(host) {
        return Some(ip);
    }
    println!("[DNS] Menyelesaikan domain '{}' ...", host);
    match stack.dns_query(host, DnsQueryType::A).await {
        Ok(addrs) => addrs.into_iter().find_map(|addr| match addr {
            IpAddress::Ipv4(ip) => Some(ip),
        }),
        Err(e) => {
            println!("[DNS] Gagal menyelesaikan '{}': {:?}", host, e);
            None
        }
    }
}

/// Memeriksa batas waktu `timeout_self_test_s` saat image berstatus `PendingVerify`.
/// Jika tenggat terlampaui (mis. Wi-Fi/DNS/TLS/broker gagal), langsung tandai Invalid & rollback.
fn cek_tenggat_pending_verify(
    flash: &mut FlashStorage<'static>,
    pending_verify: bool,
    timeout_st_s: u32,
    t_boot: Instant,
) {
    if pending_verify && t_boot.elapsed().as_secs() >= timeout_st_s as u64 {
        println!(
            "[OTA] Tenggat SELF_TEST ({}s) terlampaui sebelum terhubung ke broker -> rollback!",
            timeout_st_s
        );
        let _ = KlienOta::tandai_rollback_flash(flash);
        software_reset();
    }
}

/// Menjalankan klien Wi-Fi + DHCP + DNS + TLS 1.3 (CA terverifikasi) + MQTT 3.1.1 + OTA nyata.
#[allow(clippy::too_many_arguments)]
pub async fn jalankan_klien_mqtt_wifi(
    spawner: Spawner,
    wifi_periph: WIFI<'static>,
    flash: &mut FlashStorage<'static>,
    wdt: &mut Wdt<TIMG1<'static>>,
    boot_id: u32,
    reset_reason: &'static str,
    ssid: &'static str,
    pass: Option<&'static str>,
    broker_host: &'static str,
    t_boot: Instant,
) -> ! {
    let broker_port = parse_port();
    let pending_verify = KlienOta::cek_pending_verify_flash(flash);
    let timeout_st_s = KlienOta::muat_persisten_flash(flash)
        .map(|p| p.timeout_self_test_s)
        .unwrap_or(30);

    let controller = WifiController::new(wifi_periph, Default::default())
        .expect("gagal inisialisasi WifiController");
    let sta_iface = Interface::station();

    let net_cfg = NetConfig::dhcpv4(Default::default());
    let seed: u64 = 0x2026_2027_0008_0000 ^ (boot_id as u64);
    let (stack, runner): (Stack<'static>, Runner<'static, Interface>) =
        embassy_net::new(sta_iface, net_cfg, STACK_RESOURCES.init(StackResources::new()), seed);

    spawner.spawn(
        wifi_connection_task(controller, ssid, pass).expect("gagal spawn wifi_connection_task"),
    );
    spawner.spawn(net_runner_task(runner).expect("gagal spawn net_runner_task"));

    println!("[NET] Menunggu IP DHCP...");
    loop {
        if !pending_verify {
            wdt.feed();
        } else {
            cek_tenggat_pending_verify(flash, pending_verify, timeout_st_s, t_boot);
        }
        if let Some(cfg) = stack.config_v4() {
            println!("[NET] IPv4 diperoleh: {}", cfg.address);
            break;
        }
        Timer::after(Duration::from_millis(500)).await;
    }

    let mut rx_buf = [0_u8; 4096];
    let mut tx_buf = [0_u8; 4096];
    let mut reconnect_count: u32 = 0;
    let mut publish_gagal: u32 = 0;
    let mut msg_seq: u32 = 0;
    let mut pkt_id: u16 = 1;
    let mut sumber = SumberReplay::baru();
    let mut limiter = PembatasLaju::baru(1000); // maks 1 pesan/detik sesuai kontrak

    let mut topik_online: String<96> = String::new();
    let mut topik_inf: String<96> = String::new();
    let mut topik_health: String<96> = String::new();
    let mut topik_ota_status: String<96> = String::new();
    let mut topik_ota_ack: String<96> = String::new();
    let mut topik_ota_offer: String<96> = String::new();
    let mut topik_ota_chunk: String<96> = String::new();
    let _ = write!(&mut topik_online, "iot5/{}/{}/state/online", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_inf, "iot5/{}/{}/telemetry/inference", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_health, "iot5/{}/{}/telemetry/health", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_ota_status, "iot5/{}/{}/ota/status", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_ota_ack, "iot5/{}/{}/ota/ack", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_ota_offer, "iot5/{}/{}/ota/offer", MQTT_TENANT, MQTT_DEVICE_ID);
    let _ = write!(&mut topik_ota_chunk, "iot5/{}/{}/ota/chunk", MQTT_TENANT, MQTT_DEVICE_ID);

    let tls_rx = TLS_RX_BUF.init([0_u8; 16640]);
    let tls_tx = TLS_TX_BUF.init([0_u8; 4096]);
    let stream_buf = MQTT_STREAM_BUF.init([0_u8; 1024]);
    let pkt_buf = MQTT_PKT_BUF.init([0_u8; 4300]);
    let chunk_buf = OTA_CHUNK_BUF.init([0_u8; 2048]);
    let pakai_tls = broker_port == 8883;

    loop {
        let still_pending = KlienOta::cek_pending_verify_flash(flash);
        if !still_pending {
            wdt.feed();
        } else {
            cek_tenggat_pending_verify(flash, still_pending, timeout_st_s, t_boot);
        }

        let Some(broker_ip) = resolusi_host_ipv4(&stack, broker_host).await else {
            reconnect_count = reconnect_count.saturating_add(1);
            Timer::after(Duration::from_secs(3)).await;
            continue;
        };

        let mut socket = TcpSocket::new(stack, &mut rx_buf, &mut tx_buf);
        socket.set_timeout(Some(Duration::from_secs(20)));

        println!(
            "[MQTT] Menyambung {} ke {} ({}:{}) ...",
            if pakai_tls { "TLS 1.3" } else { "TCP" },
            broker_host,
            broker_ip,
            broker_port
        );
        if let Err(e) = socket.connect((broker_ip, broker_port)).await {
            println!("[MQTT] Gagal sambung TCP: {:?}, ulang 3 detik...", e);
            reconnect_count = reconnect_count.saturating_add(1);
            Timer::after(Duration::from_secs(3)).await;
            continue;
        }

        let mut reader = PembacaMqtt::baru(stream_buf);

        if pakai_tls {
            let tls_cfg = TlsConfig::new()
                .with_server_name(broker_host)
                .enable_rsa_signatures();
            let mut tls = TlsConnection::new(socket, tls_rx, tls_tx);
            let rng = EspCryptoRng(Rng::new());

            #[cfg(feature = "tls-verify")]
            let open_res = tls
                .open(TlsContext::new(
                    &tls_cfg,
                    VerifiedTlsProvider::new(rng, EMQX_ROOT_CA_DER),
                ))
                .await;

            #[cfg(not(feature = "tls-verify"))]
            let open_res = tls
                .open(TlsContext::new(
                    &tls_cfg,
                    UnsecureProvider::new::<Aes128GcmSha256>(rng),
                ))
                .await;

            if let Err(e) = open_res {
                println!("[TLS] Handshake/verifikasi TLS gagal: {:?}, ulang 5 detik...", e);
                reconnect_count = reconnect_count.saturating_add(1);
                Timer::after(Duration::from_secs(5)).await;
                continue;
            }
            println!(
                "[TLS] Handshake TLS 1.3 + SNI '{}' {} berhasil!",
                broker_host,
                if cfg!(feature = "tls-verify") {
                    "(CA DigiCert Root terverifikasi)"
                } else {
                    "(tanpa verifikasi CA)"
                }
            );
            jalankan_sesi_mqtt(
                &mut tls,
                &mut reader,
                pkt_buf,
                chunk_buf,
                flash,
                wdt,
                boot_id,
                reset_reason,
                t_boot,
                &mut sumber,
                &mut limiter,
                &mut msg_seq,
                &mut pkt_id,
                reconnect_count,
                &mut publish_gagal,
                &topik_online,
                &topik_inf,
                &topik_health,
                &topik_ota_status,
                &topik_ota_ack,
                &topik_ota_offer,
                &topik_ota_chunk,
            )
            .await;
        } else {
            jalankan_sesi_mqtt(
                &mut socket,
                &mut reader,
                pkt_buf,
                chunk_buf,
                flash,
                wdt,
                boot_id,
                reset_reason,
                t_boot,
                &mut sumber,
                &mut limiter,
                &mut msg_seq,
                &mut pkt_id,
                reconnect_count,
                &mut publish_gagal,
                &topik_online,
                &topik_inf,
                &topik_health,
                &topik_ota_status,
                &topik_ota_ack,
                &topik_ota_offer,
                &topik_ota_chunk,
            )
            .await;
        }

        reconnect_count = reconnect_count.saturating_add(1);
        Timer::after(Duration::from_secs(3)).await;
    }
}
