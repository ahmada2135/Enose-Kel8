//! Modul akuisisi mode `replay` (Bagian 8.2, bukti T-RPL-01).
//! Memasukkan cuplikan himpunan data UCI D2 (B8-B10) yang ditanam di flash
//! ke rantai pra-pemrosesan dan inferensi yang sama, tanpa sensor fisik.

#![allow(dead_code)]

use crate::model::JUMLAH_FITUR;
use crate::vektor_acuan::{JUMLAH_VEKTOR_UJI, LABEL_ASLI, VEKTOR_UJI};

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

    pub fn berikutnya(&mut self) -> Option<(usize, u8, &'static [f32; JUMLAH_FITUR])> {
        if self.indeks >= JUMLAH_VEKTOR_UJI {
            return None;
        }
        let i = self.indeks;
        self.indeks += 1;
        Some((i, LABEL_ASLI[i], &VEKTOR_UJI[i]))
    }

    pub fn ulang(&mut self) {
        self.indeks = 0;
    }
}
