#!/usr/bin/env python3
"""
Pembangkit 100 vektor uji acuan dari himpunan uji beku B8–B10
(Bagian 7.4, bukti T-INF-01 dan T-INF-02).

Menyertakan secara eksplisit:
- Kasus ekstrem: 5 sampel dengan norma L2 fitur terbesar dan 5 dengan norma terkecil.
- Kelas paling jarang pada himpunan uji B8–B10 (minimal 15 sampel dari kelas terjarang).
- Sampel representatif seimbang dari seluruh 6 kelas dan 3 batch uji (B8, B9, B10).

Keluaran:
- `hasil/vektor_acuan.csv` (acuan Python f32 dan simulasi i16)
- `firmware/src/vektor_acuan.rs` (ditanam ke firmware beserta ID sumber `D2:batchXX:barisYYYYY`)
"""

from __future__ import annotations

import csv
import json
import sys
from collections import Counter
from pathlib import Path
import numpy as np
import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.muat import NAMA_KELAS_D2, muat_d2
from tools.ekspor_bobot import inferensi_f32, inferensi_terkuantisasi_sim, kuantisasi_per_kelas

KONFIG = yaml.safe_load((ROOT / "src" / "konfigurasi.yaml").read_text(encoding="utf-8"))
MODEL_JSON = ROOT / "hasil" / "model_P2.json"
OUT_CSV = ROOT / "hasil" / "vektor_acuan.csv"
OUT_RS = ROOT / "firmware" / "src" / "vektor_acuan.rs"
JUMLAH_VEKTOR = 100
SEED = int(KONFIG["seed"])
BATCH_UJI = [int(b) for b in KONFIG["pembagian"]["batch_uji"]]


def main() -> int:
    obj = json.loads(MODEL_JSON.read_text(encoding="utf-8"))
    rerata = np.asarray(obj["skaler"]["rerata"], dtype=np.float32)
    skala = np.asarray(obj["skaler"]["skala"], dtype=np.float32)
    W = np.asarray(obj["lapis"][0]["W"], dtype=np.float32)
    b = np.asarray(obj["lapis"][0]["b"], dtype=np.float32)
    Wq, skala_w = kuantisasi_per_kelas(W, bits=16)

    ds = muat_d2()
    idx_uji = np.where(np.isin(ds.batches, BATCH_UJI))[0]
    X_uji = ds.X[idx_uji]
    y_uji = ds.y[idx_uji]

    # 1. Kasus batas: norma fitur ekstrem (5 terbesar, 5 terkecil)
    norms = np.linalg.norm(X_uji.astype(np.float64), axis=1)
    order = np.argsort(norms)
    dipilih: list[tuple[int, str]] = []
    terpakai: set[int] = set()

    for pos in order[:5]:
        g = int(idx_uji[pos])
        if g not in terpakai:
            dipilih.append((g, "ekstrem_min"))
            terpakai.add(g)
    for pos in order[-5:]:
        g = int(idx_uji[pos])
        if g not in terpakai:
            dipilih.append((g, "ekstrem_maks"))
            terpakai.add(g)

    # 2. Kelas paling jarang di B8..B10 (toluena di B8 hanya 18 sampel!)
    counts = {c: int(np.sum(y_uji == c)) for c in range(6)}
    kelas_terjarang = min(counts, key=counts.get)
    rng = np.random.default_rng(SEED)

    kandidat_jarang = [int(i) for i in idx_uji if ds.y[i] == kelas_terjarang and int(i) not in terpakai]
    rng.shuffle(kandidat_jarang)
    for g in kandidat_jarang[:15]:
        dipilih.append((g, f"kelas_terjarang_{NAMA_KELAS_D2[kelas_terjarang]}"))
        terpakai.add(g)

    # 3. Lengkapi hingga 100 sampel secara berimbang antar 6 kelas
    sisa_per_kelas = (JUMLAH_VEKTOR - len(dipilih)) // 6 + 1
    for c in range(6):
        kandidat = [int(i) for i in idx_uji if ds.y[i] == c and int(i) not in terpakai]
        rng.shuffle(kandidat)
        for g in kandidat[:sisa_per_kelas]:
            if len(dipilih) >= JUMLAH_VEKTOR:
                break
            dipilih.append((g, "sampel_uji"))
            terpakai.add(g)

    assert len(dipilih) == JUMLAH_VEKTOR

    idxs = [g for g, _ in dipilih]
    X_sel = ds.X[idxs]
    y_sel = ds.y[idxs]
    prob_f32 = inferensi_f32(X_sel, rerata, skala, W, b)
    prob_q = inferensi_terkuantisasi_sim(X_sel, rerata, skala, Wq, skala_w, b)

    OUT_CSV.parent.mkdir(parents=True, exist_ok=True)
    with OUT_CSV.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(
            [
                "no",
                "sumber_cuplikan",
                "kategori",
                "label_asli_idx",
                "label_asli",
                "py_f32_pred_idx",
                "py_i16_pred_idx",
                "py_f32_p0",
                "py_f32_p1",
                "py_f32_p2",
                "py_f32_p3",
                "py_f32_p4",
                "py_f32_p5",
                "py_i16_p0",
                "py_i16_p1",
                "py_i16_p2",
                "py_i16_p3",
                "py_i16_p4",
                "py_i16_p5",
            ]
        )
        for no, (g, kat) in enumerate(dipilih):
            w.writerow(
                [
                    no,
                    ds.row_ids[g],
                    kat,
                    int(ds.y[g]),
                    NAMA_KELAS_D2[int(ds.y[g])],
                    int(np.argmax(prob_f32[no])),
                    int(np.argmax(prob_q[no])),
                    *[f"{float(v):.7f}" for v in prob_f32[no]],
                    *[f"{float(v):.7f}" for v in prob_q[no]],
                ]
            )

    # Bangkitkan firmware/src/vektor_acuan.rs
    vektor_blocks = []
    for no in range(JUMLAH_VEKTOR):
        vals = [f"{float(v):.7e}_f32" for v in X_sel[no]]
        rows = []
        for i in range(0, 128, 8):
            rows.append("        " + ", ".join(vals[i : i + 8]) + ",")
        vektor_blocks.append("    [\n" + "\n".join(rows) + "\n    ],")

    acuan_blocks = []
    for no in range(JUMLAH_VEKTOR):
        vals = ", ".join(f"{float(v):.7e}_f32" for v in prob_f32[no])
        acuan_blocks.append(f"    [{vals}],")

    label_asli_str = ", ".join(str(int(v)) for v in y_sel)
    label_py_str = ", ".join(str(int(np.argmax(prob_f32[no]))) for no in range(JUMLAH_VEKTOR))
    sumber_lines = [f'    "{ds.row_ids[g]}",' for g, _ in dipilih]
    dist_batch = dict(sorted(Counter(f"B{int(ds.batches[g])}" for g, _ in dipilih).items()))

    rs_src = f"""//! DIBANGKITKAN OTOMATIS OLEH `tools/buat_vektor_acuan.py` -- JANGAN DIEDIT MANUAL.
//! Sumber: 100 vektor dari himpunan uji beku D2 (B8-B10), termasuk kasus batas ekstrem
//! dan 15 sampel dari kelas paling jarang ({NAMA_KELAS_D2[kelas_terjarang]}).
//! Distribusi batch aktual (proporsional ukuran B8=294, B9=470, B10=3600): {dist_batch}

#![allow(dead_code)]

use crate::model::{{JUMLAH_FITUR, JUMLAH_KELAS}};

pub const JUMLAH_VEKTOR_UJI: usize = {JUMLAH_VEKTOR};

/// Pengenal sumber cuplikan asli sesuai Kontrak MQTT v1.0 (`D2:batchXX:barisYYYYY`).
pub const SUMBER_CUPLIKAN: [&str; JUMLAH_VEKTOR_UJI] = [
{chr(10).join(sumber_lines)}
];

pub const LABEL_ASLI: [u8; JUMLAH_VEKTOR_UJI] = [{label_asli_str}];
pub const LABEL_ACUAN_PY_F32: [u8; JUMLAH_VEKTOR_UJI] = [{label_py_str}];

pub const KELUARAN_ACUAN_PY_F32: [[f32; JUMLAH_KELAS]; JUMLAH_VEKTOR_UJI] = [
{chr(10).join(acuan_blocks)}
];

pub const VEKTOR_UJI: [[f32; JUMLAH_FITUR]; JUMLAH_VEKTOR_UJI] = [
{chr(10).join(vektor_blocks)}
];
"""
    OUT_RS.write_text(rs_src, encoding="utf-8", newline="\n")
    print(f"Dibangkitkan {JUMLAH_VEKTOR} vektor uji acuan -> {OUT_CSV.relative_to(ROOT)} & {OUT_RS.relative_to(ROOT)}")
    print(f"  Distribusi batch uji: {dist_batch}")
    print(f"  Kelas terjarang di B8-B10: {NAMA_KELAS_D2[kelas_terjarang]} ({counts[kelas_terjarang]} total, 15 dipilih)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
