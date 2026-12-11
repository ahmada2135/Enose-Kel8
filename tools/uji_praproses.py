#!/usr/bin/env python3
"""
Uji unit pra-pemrosesan anti-kebocoran (bukti T-VAL-03).
Memastikan parameter penskalaan hanya bergantung pada data latih dan
sama sekali tidak dipengaruhi data uji.
"""

from __future__ import annotations

import sys
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.praproses import PenskalaStandar


def test_tidak_bocor_dari_uji() -> None:
    rng = np.random.default_rng(20262027)
    X_latih = rng.normal(loc=10.0, scale=2.5, size=(200, 128)).astype(np.float32)
    X_uji_normal = rng.normal(loc=10.0, scale=2.5, size=(50, 128)).astype(np.float32)
    X_uji_ekstrem = np.full((50, 128), 1e6, dtype=np.float32)

    s1 = PenskalaStandar().fit(X_latih)
    _ = s1.transform(X_uji_normal)

    s2 = PenskalaStandar().fit(X_latih)
    _ = s2.transform(X_uji_ekstrem)

    assert np.array_equal(s1.rerata_, s2.rerata_), "Rerata berubah akibat data uji!"
    assert np.array_equal(s1.skala_, s2.skala_), "Skala berubah akibat data uji!"
    assert np.allclose(s1.rerata_, X_latih.mean(axis=0), atol=1e-4)
    assert np.allclose(s1.skala_, X_latih.std(axis=0), atol=1e-4)


def test_wajib_fit_dulu() -> None:
    s = PenskalaStandar()
    try:
        s.transform(np.zeros((2, 128), dtype=np.float32))
    except RuntimeError:
        return
    raise AssertionError("Seharusnya gagal bila transform dipanggil sebelum fit.")


if __name__ == "__main__":
    test_tidak_bocor_dari_uji()
    test_wajib_fit_dulu()
    print("[OK] T-VAL-03 lulus: PenskalaStandar hanya dihitung dari lipatan latih.")
