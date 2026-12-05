//! Modul akuisisi sensor (ADC / I2C / buffer cuplikan).
//! Terpisah dari modul inferensi dan jaringan (Gambar 7.1).

#![allow(dead_code)]

/// Mode operasi perangkat (Bagian 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeOperasi {
    Replay,
    Live,
}
