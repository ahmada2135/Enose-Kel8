//! Modul jaringan & pembangun paket MQTT 3.1.1 murni `no_std` (Bagian 9 & 17.1).
//! Kredensial Wi-Fi & broker disuntikkan saat build melalui variabel lingkungan
//! (`option_env!`) dari `.env` lokal — TIDAK pernah ditulis di sumber program.

#![allow(dead_code)]

use heapless::Vec;

pub const MQTT_TENANT: &str = match option_env!("MQTT_TENANT") {
    Some(v) => v,
    None => "kel02",
};

pub const MQTT_DEVICE_ID: &str = match option_env!("MQTT_DEVICE_ID") {
    Some(v) => v,
    None => "g02-b01",
};

pub const WIFI_SSID: Option<&str> = option_env!("WIFI_SSID");
pub const MQTT_BROKER_HOST: Option<&str> = option_env!("MQTT_BROKER_HOST");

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

/// Membangun paket MQTT 3.1.1 `CONNECT` dengan Last Will and Testament (LWT)
/// pada `state/online` (QoS 1, retained=true — Bagian 9.4 & T-MQTT-03).
pub fn buat_paket_connect_lwt(
    client_id: &str,
    will_topic: &str,
    will_payload: &[u8],
    keepalive_s: u16,
) -> Option<Vec<u8, 1024>> {
    let mut body: Vec<u8, 1000> = Vec::new();
    // Protocol Name "MQTT" + Level 4 (3.1.1)
    if !tulis_str_utf8(&mut body, b"MQTT") {
        return None;
    }
    body.push(0x04).ok()?;
    // Connect Flags: CleanSession (0x02) | WillFlag (0x04) | WillQoS1 (0x08) | WillRetain (0x20) = 0x2E
    body.push(0x2E).ok()?;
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
