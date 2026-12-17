//! Modul akuisisi mode `replay` (Bagian 8.2, bukti T-RPL-01).
//! Memasukkan cuplikan himpunan data UCI D2 (B8-B10) yang ditanam di flash
//! beserta pengenal baris aslinya (`D2:batchXX:barisYYYYY`) ke rantai inferensi,
//! tanpa sensor gas maupun ADC eksternal.

#![allow(dead_code)]

use crate::model::{JUMLAH_FITUR, JUMLAH_KELAS};
use crate::vektor_acuan::{JUMLAH_VEKTOR_UJI, LABEL_ASLI, SUMBER_CUPLIKAN, VEKTOR_UJI};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeOperasi {
    Replay,
    Live,
}

pub struct SumberReplay {
    indeks: usize,
}

impl SumberReplay {
    pub const fn baru() -> Self {
        Self { indeks: 0 }
    }

    pub const fn jumlah_cuplikan(&self) -> usize {
        JUMLAH_VEKTOR_UJI
    }

    /// Mengembalikan `(no, sumber_cuplikan_asli, label_asli, fitur_128)`.
    pub fn berikutnya(&mut self) -> Option<(usize, &'static str, u8, &'static [f32; JUMLAH_FITUR])> {
        if self.indeks >= JUMLAH_VEKTOR_UJI {
            return None;
        }
        let i = self.indeks;
        self.indeks += 1;
        Some((i, SUMBER_CUPLIKAN[i], LABEL_ASLI[i], &VEKTOR_UJI[i]))
    }

    pub fn ulang(&mut self) {
        self.indeks = 0;
    }

    /// Pemeriksaan integritas sumber data `replay` untuk `SELF_TEST` (Lampiran B.4 butir 1).
    pub fn verifikasi_integritas() -> bool {
        if JUMLAH_VEKTOR_UJI < 100 {
            return false;
        }
        for i in 0..JUMLAH_VEKTOR_UJI {
            if (LABEL_ASLI[i] as usize) >= JUMLAH_KELAS {
                return false;
            }
            if !SUMBER_CUPLIKAN[i].starts_with("D2:batch") {
                return false;
            }
            for &v in &VEKTOR_UJI[i] {
                if !v.is_finite() {
                    return false;
                }
            }
        }
        true
    }
}
