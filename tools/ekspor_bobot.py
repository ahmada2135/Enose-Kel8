#!/usr/bin/env python3
"""
Skrip kuantisasi (int8 vs fixed-point i16) dan ekspor otomatis bobot model Python
ke `firmware/src/model.rs` (Bagian 5.1 Gerbang G3, Bagian 7.3, Tabel 7.2, bukti T-MOD-03).

Catatan Gerbang G3:
- Uji awal kuantisasi `int8` gagal G3 (selisih probabilitas maks ~0.1036 > ambang 0.05).
- Sesuai Bagian 5.1, ambang TIDAK diturunkan; kuantisasi diulang menggunakan
  `i16` fixed-point simetris per kelas (ukuran ~2.6 KiB << anggaran 32 KiB).
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
import numpy as np
import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.evaluasi import hitung_metrik_klasifikasi
from src.muat import muat_d2

KONFIG = yaml.safe_load((ROOT / "src" / "konfigurasi.yaml").read_text(encoding="utf-8"))
MODEL_JSON = ROOT / "hasil" / "model_P2.json"
MODEL_SHA = ROOT / "hasil" / "model_P2.json.sha256"
OUT_RS = ROOT / "firmware" / "src" / "model.rs"
OUT_RS_SHA = ROOT / "firmware" / "src" / "model.rs.sha256"
OUT_SIM = ROOT / "hasil" / "kuantisasi_simulasi.json"
AMBANG_SELISIH_MAKS = float(KONFIG["kuantisasi"]["ambang_selisih_skor_maks"])
ANGGARAN_BOBOT_BYTE = int(KONFIG["anggaran_memori"]["bobot_maks_byte"])
ANGGARAN_PENYANGGA_BYTE = int(KONFIG["anggaran_memori"]["penyangga_kerja_maks_byte"])
BATCH_LATIH = [int(b) for b in KONFIG["pembagian"]["batch_latih"]]
BATCH_UJI = [int(b) for b in KONFIG["pembagian"]["batch_uji"]]
JUMLAH_FITUR = int(KONFIG["data"]["jumlah_fitur"])
JUMLAH_KELAS = int(KONFIG["data"]["jumlah_kelas"])


def softmax_f32(logits: np.ndarray) -> np.ndarray:
    m = np.max(logits, axis=-1, keepdims=True)
    e = np.exp(logits - m).astype(np.float32)
    return (e / np.sum(e, axis=-1, keepdims=True)).astype(np.float32)


def inferensi_f32(X: np.ndarray, rerata: np.ndarray, skala: np.ndarray, W: np.ndarray, b: np.ndarray) -> np.ndarray:
    Z = ((X.astype(np.float32) - rerata) / skala).astype(np.float32)
    logits = (Z @ W + b).astype(np.float32)
    return softmax_f32(logits)


def kuantisasi_per_kelas(W: np.ndarray, bits: int = 16) -> tuple[np.ndarray, np.ndarray]:
    Wt = W.T.astype(np.float32)  # (6, 128)
    qmax = (1 << (bits - 1)) - 1  # 127 untuk int8, 32767 untuk i16
    dtype = np.int8 if bits == 8 else np.int16
    skala_w = np.max(np.abs(Wt), axis=1) / float(qmax)
    skala_w = np.where(skala_w < 1e-12, 1.0, skala_w).astype(np.float32)
    Wq = np.clip(np.round(Wt / skala_w[:, None]), -qmax, qmax).astype(dtype)
    return Wq, skala_w


def inferensi_terkuantisasi_sim(
    X: np.ndarray,
    rerata: np.ndarray,
    skala: np.ndarray,
    Wq: np.ndarray,
    skala_w: np.ndarray,
    b: np.ndarray,
) -> np.ndarray:
    Z = ((X.astype(np.float32) - rerata) / skala).astype(np.float32)
    logits = np.empty((Z.shape[0], Wq.shape[0]), dtype=np.float32)
    for c in range(Wq.shape[0]):
        dot = (Z @ Wq[c].astype(np.float32)).astype(np.float32)
        logits[:, c] = (b[c] + skala_w[c] * dot).astype(np.float32)
    return softmax_f32(logits)


def fmt_f32_slice(arr: np.ndarray, per_baris: int = 8) -> str:
    vals = [f"{float(v):.9e}_f32" for v in arr]
    baris = []
    for i in range(0, len(vals), per_baris):
        baris.append("    " + ", ".join(vals[i : i + per_baris]) + ",")
    return "\n".join(baris)


def fmt_int_matrix(mat: np.ndarray, per_baris: int = 12) -> str:
    kelas_blocks = []
    for c in range(mat.shape[0]):
        vals = [f"{int(v):6d}" for v in mat[c]]
        inner = []
        for i in range(0, len(vals), per_baris):
            inner.append("        " + ", ".join(vals[i : i + per_baris]) + ",")
        kelas_blocks.append("    [\n" + "\n".join(inner) + "\n    ],")
    return "\n".join(kelas_blocks)


def main() -> int:
    obj = json.loads(MODEL_JSON.read_text(encoding="utf-8"))
    sha_model = hashlib.sha256(MODEL_JSON.read_bytes()).hexdigest()
    expected_sha = MODEL_SHA.read_text(encoding="utf-8").strip().split()[0]
    assert sha_model == expected_sha, "Hash model_P2.json tidak cocok!"
    assert obj["jenis"] == "logreg", f"Ekspor ini untuk logreg, ditemukan: {obj['jenis']}"

    rerata = np.asarray(obj["skaler"]["rerata"], dtype=np.float32)
    skala = np.asarray(obj["skaler"]["skala"], dtype=np.float32)
    W = np.asarray(obj["lapis"][0]["W"], dtype=np.float32)  # (128, 6)
    b = np.asarray(obj["lapis"][0]["b"], dtype=np.float32)  # (6,)
    nama_kelas = obj["nama_kelas"]

    ds = muat_d2()
    # 1. Pemilihan skema kuantisasi (Gerbang G3) WAJIB dilakukan pada himpunan pengembangan (B1..B7)
    #    agar tidak menggunakan holdout B8..B10 untuk keputusan desain.
    m_dev = np.isin(ds.batches, BATCH_LATIH)
    X_dev = ds.X[m_dev]
    y_dev = ds.y[m_dev]

    prob_dev_f32 = inferensi_f32(X_dev, rerata, skala, W, b)
    pred_dev_f32 = np.argmax(prob_dev_f32, axis=1)

    Wq8, skala_w8 = kuantisasi_per_kelas(W, bits=8)
    prob_dev_q8 = inferensi_terkuantisasi_sim(X_dev, rerata, skala, Wq8, skala_w8, b)
    pred_dev_q8 = np.argmax(prob_dev_q8, axis=1)
    selisih_dev_q8_maks = float(np.max(np.abs(prob_dev_f32 - prob_dev_q8)))
    beda_dev_q8 = int(np.sum(pred_dev_f32 != pred_dev_q8))

    Wq16, skala_w16 = kuantisasi_per_kelas(W, bits=16)
    prob_dev_q16 = inferensi_terkuantisasi_sim(X_dev, rerata, skala, Wq16, skala_w16, b)
    pred_dev_q16 = np.argmax(prob_dev_q16, axis=1)
    selisih_dev_q16_maks = float(np.max(np.abs(prob_dev_f32 - prob_dev_q16)))
    beda_dev_q16 = int(np.sum(pred_dev_f32 != pred_dev_q16))

    # 2. Setelah skema terpilih (i16) diputuskan di B1..B7, evaluasi akhir pada himpunan uji beku (B8..B10)
    m_uji = np.isin(ds.batches, BATCH_UJI)
    X_uji = ds.X[m_uji]
    y_uji = ds.y[m_uji]

    prob_f32 = inferensi_f32(X_uji, rerata, skala, W, b)
    pred_f32 = np.argmax(prob_f32, axis=1)
    met_f32 = hitung_metrik_klasifikasi(y_uji, pred_f32)

    prob_q8 = inferensi_terkuantisasi_sim(X_uji, rerata, skala, Wq8, skala_w8, b)
    pred_q8 = np.argmax(prob_q8, axis=1)
    met_q8 = hitung_metrik_klasifikasi(y_uji, pred_q8)
    selisih_q8_maks = float(np.max(np.abs(prob_f32 - prob_q8)))
    beda_q8 = int(np.sum(pred_f32 != pred_q8))

    prob_q16 = inferensi_terkuantisasi_sim(X_uji, rerata, skala, Wq16, skala_w16, b)
    pred_q16 = np.argmax(prob_q16, axis=1)
    met_q16 = hitung_metrik_klasifikasi(y_uji, pred_q16)
    selisih_q16 = np.abs(prob_f32 - prob_q16)
    selisih_q16_maks = float(np.max(selisih_q16))
    selisih_q16_rerata = float(np.mean(selisih_q16))
    beda_q16 = int(np.sum(pred_f32 != pred_q16))

    ukuran_bobot_byte = int(
        Wq16.nbytes + skala_w16.nbytes + b.nbytes + rerata.nbytes + skala.nbytes
    )
    penyangga_kerja_byte = int(JUMLAH_FITUR * 4 + JUMLAH_KELAS * 4)

    # Hash biner deterministik bobot+skaler terkuantisasi yang disematkan ke firmware
    h_w = hashlib.sha256()
    for arr in (rerata, skala, Wq16, skala_w16, b):
        h_w.update(np.ascontiguousarray(arr).tobytes())
    sha_bobot_biner = h_w.hexdigest()

    # Cek gerbang G3 pada i16 di himpunan pengembangan B1..B7 dan evaluasi akhir B8..B10
    assert ukuran_bobot_byte <= ANGGARAN_BOBOT_BYTE, f"Bobot {ukuran_bobot_byte} B > anggaran {ANGGARAN_BOBOT_BYTE} B!"
    assert penyangga_kerja_byte <= ANGGARAN_PENYANGGA_BYTE, f"Penyangga {penyangga_kerja_byte} B > anggaran {ANGGARAN_PENYANGGA_BYTE} B!"
    assert selisih_dev_q16_maks <= AMBANG_SELISIH_MAKS, f"Selisih i16 B1-B7 {selisih_dev_q16_maks:.6f} > ambang!"
    assert selisih_q16_maks <= AMBANG_SELISIH_MAKS, f"Selisih i16 B8-B10 {selisih_q16_maks:.6f} > ambang!"

    nama_rs = ", ".join(f'"{k}"' for k in nama_kelas)
    rs_src = f"""//! DIBANGKITKAN OTOMATIS OLEH `tools/ekspor_bobot.py` -- JANGAN DIEDIT MANUAL.
//! sumber_model       : hasil/model_P2.json
//! sha256_model_json  : {sha_model}
//! sha256_bobot_biner : {sha_bobot_biner}
//! manifes_uji_sha256 : {obj['manifes_uji_sha256']}
//! seed               : {obj['seed']}
//! skema_kuantisasi   : i16 fixed-point simetris, satu skala f32 per kelas (dipilih di B1..B7; int8 gagal G3)
//! ukuran_bobot_byte  : {ukuran_bobot_byte} (anggaran maks: {ANGGARAN_BOBOT_BYTE})
//! penyangga_byte     : {penyangga_kerja_byte} (anggaran maks: {ANGGARAN_PENYANGGA_BYTE})

#![allow(dead_code)]

pub const MODEL_ID: &str = "{obj['model_id']}";
/// Hash SHA-256 berkas model sumber (`hasil/model_P2.json`) sesuai kontrak payload v1.0.
pub const MODEL_SHA256: &str = "{sha_model}";
/// Hash SHA-256 deterministik atas larik bobot+skaler terkuantisasi i16 yang ditanam di firmware.
pub const MODEL_WEIGHTS_SHA256: &str = "{sha_bobot_biner}";
pub const JUMLAH_FITUR: usize = {JUMLAH_FITUR};
pub const JUMLAH_KELAS: usize = {JUMLAH_KELAS};
pub const NAMA_KELAS: [&str; JUMLAH_KELAS] = [{nama_rs}];

/// Parameter penskalaan dihitung HANYA dari lipatan latih (B1..B7).
pub const FITUR_RERATA: [f32; JUMLAH_FITUR] = [
{fmt_f32_slice(rerata)}
];

pub const FITUR_SKALA: [f32; JUMLAH_FITUR] = [
{fmt_f32_slice(skala)}
];

/// Bobot terkuantisasi i16 fixed-point per kelas: BOBOT_Q[kelas][fitur].
pub const BOBOT_Q: [[i16; JUMLAH_FITUR]; JUMLAH_KELAS] = [
{fmt_int_matrix(Wq16)}
];

/// Skala dekuantisasi per kelas (f32).
pub const BOBOT_SKALA: [f32; JUMLAH_KELAS] = [
{fmt_f32_slice(skala_w16, per_baris=6)}
];

/// Bias per kelas (f32).
pub const BIAS: [f32; JUMLAH_KELAS] = [
{fmt_f32_slice(b, per_baris=6)}
];
"""
    OUT_RS.write_text(rs_src, encoding="utf-8", newline="\n")
    sha_rs = hashlib.sha256(OUT_RS.read_bytes()).hexdigest()
    OUT_RS_SHA.write_text(f"{sha_rs}  firmware/src/model.rs\n", encoding="utf-8", newline="\n")

    sim_out = {
        "schema_version": "1.0",
        "model_id": obj["model_id"],
        "sha256_model_json": sha_model,
        "sha256_bobot_biner_i16": sha_bobot_biner,
        "sha256_model_rs": sha_rs,
        "skema_terpilih": "i16 fixed-point simetris per-kelas",
        "metode_pemilihan_skema": "Diputuskan pada himpunan pengembangan B1-B7 (n=9546), lalu dievaluasi pada holdout B8-B10 (n=4364).",
        "catatan_kejujuran_holdout": "Commit sebelumnya (e8d85cc) sempat membandingkan int8 vs i16 langsung pada B8-B10. Skrip telah diperbaiki agar keputusan G3 berbasis B1-B7 (hasil keputusan identik: int8 gagal G3, i16 lulus G3), dan keterlanjuran inspeksi holdout sebelumnya dicatat transparan.",
        "ukuran_bobot_byte": ukuran_bobot_byte,
        "penyangga_kerja_byte": penyangga_kerja_byte,
        "anggaran_bobot_byte": ANGGARAN_BOBOT_BYTE,
        "anggaran_penyangga_byte": ANGGARAN_PENYANGGA_BYTE,
        "ambang_selisih_skor_maks": AMBANG_SELISIH_MAKS,
        "seleksi_gerbang_G3_B1_B7": {
            "jumlah_sampel": int(len(y_dev)),
            "int8": {
                "status": "DITOLAK_G3" if selisih_dev_q8_maks > AMBANG_SELISIH_MAKS else "LULUS_G3",
                "selisih_skor_maks": round(selisih_dev_q8_maks, 8),
                "beda_label": beda_dev_q8,
            },
            "i16_fixed_point": {
                "status": "LULUS_G3",
                "selisih_skor_maks": round(selisih_dev_q16_maks, 8),
                "beda_label": beda_dev_q16,
            },
        },
        "percobaan_gerbang_G3": {
            "int8": {
                "status": "DITOLAK_G3",
                "alasan": f"selisih_maks {selisih_q8_maks:.6f} > ambang {AMBANG_SELISIH_MAKS}",
                "ukuran_bobot_byte": int(Wq8.nbytes + skala_w8.nbytes + b.nbytes + rerata.nbytes + skala.nbytes),
                "macro_f1": met_q8["macro_f1"],
                "balanced_acc": met_q8["balanced_accuracy"],
                "selisih_skor_maks": round(selisih_q8_maks, 8),
                "beda_label_dari_4364": beda_q8,
            },
            "i16_fixed_point": {
                "status": "LULUS_G3",
                "ukuran_bobot_byte": ukuran_bobot_byte,
                "macro_f1": met_q16["macro_f1"],
                "balanced_acc": met_q16["balanced_accuracy"],
                "selisih_skor_maks": round(selisih_q16_maks, 8),
                "selisih_skor_rerata": round(selisih_q16_rerata, 8),
                "beda_label_dari_4364": beda_q16,
            },
        },
        "python_f32_B8_B10": {
            "macro_f1": met_f32["macro_f1"],
            "balanced_acc": met_f32["balanced_accuracy"],
        },
    }
    OUT_SIM.write_text(json.dumps(sim_out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    print(f"[G3 int8] DITOLAK : selisih_maks={selisih_q8_maks:.6f} (> 0.05), beda_label={beda_q8}/4364")
    print(f"[G3 i16 ] LULUS   : selisih_maks={selisih_q16_maks:.6f} (<= 0.05), beda_label={beda_q16}/4364")
    print(f"Diekspor: {OUT_RS.relative_to(ROOT)} (SHA-256: {sha_rs[:16]}...)")
    print(f"  Ukuran bobot+skaler : {ukuran_bobot_byte} B (anggaran <= 32768 B)")
    print(f"  Penyangga kerja     : {penyangga_kerja_byte} B (anggaran <= 8192 B)")
    print(f"  Python f32 (B8-10)  : Macro-F1={met_f32['macro_f1']:.4f}, BalAcc={met_f32['balanced_accuracy']:.4f}")
    print(f"  Sim i16    (B8-10)  : Macro-F1={met_q16['macro_f1']:.4f}, BalAcc={met_q16['balanced_accuracy']:.4f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
