#!/usr/bin/env python3
"""
Pembangkit dan pembekuan `hasil/manifes_uji.json` beserta hash SHA-256-nya
(Bagian 6.4, Listing 6.1, dan bukti T-VAL-01 / T-VAL-02).

WAJIB dijalankan dan di-commit tersendiri SEBELUM penyetelan hiperparameter dimulai.
"""

from __future__ import annotations

import datetime
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.muat import BULAN_BATCH_D2, muat_d2

OUT_MANIFES = ROOT / "hasil" / "manifes_uji.json"
OUT_SHA = ROOT / "hasil" / "manifes_uji.json.sha256"

BATCH_LATIH = [1, 2, 3, 4, 5, 6, 7]
BATCH_UJI = [8, 9, 10]
SEED = 20262027


def main() -> int:
    ds = muat_d2()

    mask_latih = [int(b) in BATCH_LATIH for b in ds.batches]
    mask_uji = [int(b) in BATCH_UJI for b in ds.batches]

    id_uji = [rid for rid, m in zip(ds.row_ids, mask_uji) if m]
    id_latih = [rid for rid, m in zip(ds.row_ids, mask_latih) if m]

    # Pastikan irisan pengenal baris dan batch benar-benar kosong (T-VAL-01)
    assert set(BATCH_LATIH).isdisjoint(set(BATCH_UJI))
    assert set(id_latih).isdisjoint(set(id_uji))
    assert len(id_latih) + len(id_uji) == len(ds.row_ids)

    rincian_uji = {}
    for b in BATCH_UJI:
        ids_b = [rid for rid, bb in zip(ds.row_ids, ds.batches) if int(bb) == b]
        rincian_uji[f"B{b}"] = {
            "bulan": BULAN_BATCH_D2[b][1],
            "jumlah_baris": len(ids_b),
            "baris_awal": ids_b[0],
            "baris_akhir": ids_b[-1],
        }

    sha_daftar_id_uji = hashlib.sha256("\n".join(id_uji).encode("utf-8")).hexdigest()

    manifes = {
        "schema_version": "1.0",
        "dataset": "D2",
        "dataset_doi": "10.24432/C5MK6M",
        "dataset_zip_sha256": ds.sha256_arsip,
        "protokol": "leave-one-batch-out-maju",
        "batch_latih": BATCH_LATIH,
        "batch_uji": BATCH_UJI,
        "jumlah_baris_latih": len(id_latih),
        "jumlah_baris_uji": len(id_uji),
        "jumlah_baris_total": len(ds.row_ids),
        "rincian_batch_uji": rincian_uji,
        "sha256_daftar_id_uji": sha_daftar_id_uji,
        "seed": SEED,
        "dibekukan_pada": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "catatan": "Seluruh jumlah baris dihitung langsung dari D2_drift_concentrations.zip sebelum penyetelan dimulai.",
    }

    OUT_MANIFES.parent.mkdir(parents=True, exist_ok=True)
    teks = json.dumps(manifes, indent=2, ensure_ascii=False) + "\n"
    OUT_MANIFES.write_text(teks, encoding="utf-8")

    sha_manifes = hashlib.sha256(OUT_MANIFES.read_bytes()).hexdigest()
    OUT_SHA.write_text(f"{sha_manifes}  hasil/manifes_uji.json\n", encoding="utf-8")

    print(f"Manifes dibekukan: {OUT_MANIFES.relative_to(ROOT)}")
    print(f"  Latih (B1-B7): {len(id_latih):,} baris | Uji (B8-B10): {len(id_uji):,} baris")
    print(f"  SHA-256 manifes: {sha_manifes}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
