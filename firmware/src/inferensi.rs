//! Modul inferensi murni (`no_std`, tanpa ketergantungan jaringan — Gambar 7.1).
//! Menjalankan pra-pemrosesan standar (rerata/skala dari lipatan latih B1..B7)
//! dan inferensi bobot `i16` fixed-point + softmax menggunakan `libm::expf`.

#![allow(dead_code)]

use crate::model::{
    BIAS, BOBOT_Q, BOBOT_SKALA, FITUR_RERATA, FITUR_SKALA, JUMLAH_FITUR, JUMLAH_KELAS, MODEL_ID,
    NAMA_KELAS,
};

#[derive(Debug, Clone, Copy)]
pub struct HasilInferensi {
    pub label_idx: usize,
    pub skor: [f32; JUMLAH_KELAS],
}

pub fn info_model() -> &'static str {
    MODEL_ID
}

pub fn nama_kelas(idx: usize) -> &'static str {
    if idx < JUMLAH_KELAS {
        NAMA_KELAS[idx]
    } else {
        "tidak_dikenal"
    }
}

/// Menjalankan pra-pemrosesan identik dengan Python (`src/praproses.py`)
/// diikuti inferensi `i16` fixed-point per kelas dan softmax.
pub fn jalankan_inferensi(masukan: &[f32; JUMLAH_FITUR]) -> HasilInferensi {
    let mut z = [0.0_f32; JUMLAH_FITUR];
    for j in 0..JUMLAH_FITUR {
        z[j] = (masukan[j] - FITUR_RERATA[j]) / FITUR_SKALA[j];
    }

    let mut logits = [0.0_f32; JUMLAH_KELAS];
    let mut maks_logit = f32::NEG_INFINITY;
    for c in 0..JUMLAH_KELAS {
        let mut dot = 0.0_f32;
        let baris_w = &BOBOT_Q[c];
        for j in 0..JUMLAH_FITUR {
            dot += z[j] * (baris_w[j] as f32);
        }
        let val = BIAS[c] + BOBOT_SKALA[c] * dot;
        logits[c] = val;
        if val > maks_logit {
            maks_logit = val;
        }
    }

    let mut skor = [0.0_f32; JUMLAH_KELAS];
    let mut jumlah_exp = 0.0_f32;
    for c in 0..JUMLAH_KELAS {
        let e = libm::expf(logits[c] - maks_logit);
        skor[c] = e;
        jumlah_exp += e;
    }

    let mut label_idx = 0_usize;
    let mut skor_tertinggi = -1.0_f32;
    for c in 0..JUMLAH_KELAS {
        skor[c] /= jumlah_exp;
        if skor[c] > skor_tertinggi {
            skor_tertinggi = skor[c];
            label_idx = c;
        }
    }

    HasilInferensi { label_idx, skor }
}
