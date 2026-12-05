//! Modul mesin keadaan klien OTA (10 keadaan wajib — Gambar 10.1 & Lampiran B).

#![allow(dead_code)]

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
