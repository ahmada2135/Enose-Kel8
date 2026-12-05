//! Modul inferensi murni (`no_std`, tanpa ketergantungan jaringan).
//! Wajib dapat diuji terhadap >= 100 vektor acuan tanpa menyalakan Wi-Fi (Gambar 7.1).

#![allow(dead_code)]

use crate::model;

pub fn info_model() -> &'static str {
    model::MODEL_ID
}
