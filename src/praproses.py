#!/usr/bin/env python3
"""
Modul pra-pemrosesan anti-kebocoran (Bagian 5.3.2 & 6.1, bukti T-VAL-03).

Parameter penskalaan (rerata dan simpangan baku) dihitung HANYA dari lipatan latih
melalui `fit(X_latih)`, lalu diterapkan ke lipatan uji dengan `transform(X_uji)`.
Aritmetika `transform` menggunakan `float32` agar identik dengan implementasi
`f32` pada firmware Embedded Rust di ESP32-S3.
"""

from __future__ import annotations

import numpy as np


class PenskalaStandar:
    def __init__(self, eps: float = 1e-8) -> None:
        self.eps = eps
        self.rerata_: np.ndarray | None = None
        self.skala_: np.ndarray | None = None

    def fit(self, X_latih: np.ndarray) -> "PenskalaStandar":
        X64 = np.asarray(X_latih, dtype=np.float64)
        if X64.ndim != 2 or X64.shape[0] == 0:
            raise ValueError("X_latih harus berupa matriks 2D tidak kosong.")
        rerata = X64.mean(axis=0)
        skala = X64.std(axis=0, ddof=0)
        skala = np.where(skala < self.eps, 1.0, skala)
        self.rerata_ = rerata.astype(np.float32)
        self.skala_ = skala.astype(np.float32)
        return self

    def transform(self, X: np.ndarray) -> np.ndarray:
        if self.rerata_ is None or self.skala_ is None:
            raise RuntimeError("PenskalaStandar belum di-fit pada data latih.")
        X32 = np.asarray(X, dtype=np.float32)
        return (X32 - self.rerata_) / self.skala_

    def fit_transform(self, X_latih: np.ndarray) -> np.ndarray:
        return self.fit(X_latih).transform(X_latih)
