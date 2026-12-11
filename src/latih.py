#!/usr/bin/env python3
"""
Skrip pelatihan dan validasi silang bersarang arah maju (Bagian 5 & 6)
untuk Kelompok 8, Kelas 5A — Tugas P2 (Dataset D2: Gas Sensor Array Drift).

Protokol:
1. Memverifikasi hash `hasil/manifes_uji.json` (dibekukan sebelum penyetelan).
2. Validasi silang bersarang arah maju di dalam `batch_latih = [1..7]`:
   - Lingkar luar: k = 3..7 (latih B1..B(k-1), uji B(k)).
   - Lingkar dalam: j = 2..(k-1) (latih B1..B(j-1), validasi B(j)) untuk menyetel
     hiperparameter tanpa pernah melihat B(k) maupun B8..B10.
   - Penskalaan (`PenskalaStandar`) di-fit HANYA pada lipatan latih.
3. Membandingkan garis dasar (Regresi Logistik) dengan kandidat TinyML (MLP 128->32->6).
   Model utama dipilih berdasarkan rata-rata Macro-F1 lingkar luar (bukan melihat B8..B10).
4. Pelatihan final pada B1..B7 dan evaluasi pada himpunan uji beku B8, B9, B10
   (dilaporkan sebagai fungsi jarak batch dan jarak bulan).
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
import sys
from pathlib import Path
import numpy as np
import yaml
from sklearn.linear_model import LogisticRegression
from sklearn.neural_network import MLPClassifier

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.evaluasi import hitung_metrik_klasifikasi, simpan_matriks_kerancuan_csv
from src.muat import BULAN_BATCH_D2, NAMA_KELAS_D2, DatasetD2, muat_d2
from src.praproses import PenskalaStandar

MANIFES_PATH = ROOT / "hasil" / "manifes_uji.json"
MANIFES_SHA_PATH = ROOT / "hasil" / "manifes_uji.json.sha256"
KONFIG_PATH = ROOT / "src" / "konfigurasi.yaml"


def muat_konfigurasi(path: Path = KONFIG_PATH) -> dict:
    return yaml.safe_load(path.read_text(encoding="utf-8"))


KONFIG = muat_konfigurasi()
GRID_LOGREG_C = [float(v) for v in KONFIG["pelatihan"]["logreg_grid_C"]]
LOGREG_MAX_ITER = int(KONFIG["pelatihan"]["logreg_max_iter"])
GRID_MLP_ALPHA = [float(v) for v in KONFIG["pelatihan"]["mlp_grid_alpha"]]
MLP_HIDDEN = tuple(int(v) for v in KONFIG["pelatihan"]["mlp_hidden"])
MLP_BATCH_SIZE = int(KONFIG["pelatihan"]["mlp_batch_size"])
MLP_LR = float(KONFIG["pelatihan"]["mlp_lr"])
MLP_MAX_ITER = int(KONFIG["pelatihan"]["mlp_max_iter"])
ANGGARAN_BOBOT_BYTE = int(KONFIG["anggaran_memori"]["bobot_maks_byte"])
ANGGARAN_PENYANGGA_BYTE = int(KONFIG["anggaran_memori"]["penyangga_kerja_maks_byte"])


def verifikasi_manifes() -> dict:
    expected = MANIFES_SHA_PATH.read_text(encoding="utf-8").strip().split()[0]
    actual = hashlib.sha256(MANIFES_PATH.read_bytes()).hexdigest()
    if actual != expected:
        raise ValueError(f"Hash manifes_uji.json berubah! harap={expected} aktual={actual}")
    return json.loads(MANIFES_PATH.read_text(encoding="utf-8"))


def latih_logreg(X_tr: np.ndarray, y_tr: np.ndarray, C: float, seed: int) -> LogisticRegression:
    clf = LogisticRegression(
        C=C,
        max_iter=LOGREG_MAX_ITER,
        random_state=seed,
        class_weight="balanced",
    )
    clf.fit(X_tr, y_tr)
    return clf


def latih_mlp(X_tr: np.ndarray, y_tr: np.ndarray, alpha: float, seed: int) -> MLPClassifier:
    clf = MLPClassifier(
        hidden_layer_sizes=MLP_HIDDEN,
        activation="relu",
        solver="adam",
        alpha=alpha,
        batch_size=MLP_BATCH_SIZE,
        learning_rate_init=MLP_LR,
        max_iter=MLP_MAX_ITER,
        tol=1e-4,
        n_iter_no_change=15,
        early_stopping=False,
        shuffle=True,
        random_state=seed,
    )
    clf.fit(X_tr, y_tr)
    return clf


def pilih_hiperparameter_dalam(
    ds: DatasetD2,
    batches_tersedia: list[int],
    jenis: str,
    seed: int,
) -> tuple[float, list[dict]]:
    """Lingkar dalam validasi silang arah maju (latih B1..B(j-1), validasi B(j))."""
    grid = GRID_LOGREG_C if jenis == "logreg" else GRID_MLP_ALPHA
    jejak = []
    terbaik_hp = grid[0]
    terbaik_skor = -1.0

    # Minimal 1 lipatan dalam: j dari batch ke-2 sampai terakhir di batches_tersedia
    target_val = batches_tersedia[1:]
    for hp in grid:
        skor_lipatan = []
        for j in target_val:
            b_tr = [b for b in batches_tersedia if b < j]
            m_tr = np.isin(ds.batches, b_tr)
            m_va = ds.batches == j

            skaler = PenskalaStandar().fit(ds.X[m_tr])
            X_tr = skaler.transform(ds.X[m_tr])
            X_va = skaler.transform(ds.X[m_va])

            clf = (
                latih_logreg(X_tr, ds.y[m_tr], hp, seed)
                if jenis == "logreg"
                else latih_mlp(X_tr, ds.y[m_tr], hp, seed)
            )
            pred = clf.predict(X_va)
            met = hitung_metrik_klasifikasi(ds.y[m_va], pred)
            skor_lipatan.append(met["macro_f1"])

        rerata = float(np.mean(skor_lipatan))
        jejak.append({"hp": hp, "rerata_macro_f1_dalam": round(rerata, 6)})
        if rerata > terbaik_skor:
            terbaik_skor = rerata
            terbaik_hp = hp

    return terbaik_hp, jejak


def jalankan_nested_cv_luar(ds: DatasetD2, batch_latih: list[int], seed: int) -> list[dict]:
    """Lingkar luar arah maju pada B1..B7: lipatan uji k = 3, 4, 5, 6, 7."""
    hasil_lipatan = []
    for idx_lipatan, k in enumerate(batch_latih[2:], start=1):
        b_tr_luar = [b for b in batch_latih if b < k]
        m_tr = np.isin(ds.batches, b_tr_luar)
        m_te = ds.batches == k

        hp_lr, _ = pilih_hiperparameter_dalam(ds, b_tr_luar, "logreg", seed)
        hp_mlp, _ = pilih_hiperparameter_dalam(ds, b_tr_luar, "mlp", seed)

        # Penskalaan HANYA dari lipatan latih luar
        skaler = PenskalaStandar().fit(ds.X[m_tr])
        X_tr = skaler.transform(ds.X[m_tr])
        X_te = skaler.transform(ds.X[m_te])

        clf_lr = latih_logreg(X_tr, ds.y[m_tr], hp_lr, seed)
        met_lr = hitung_metrik_klasifikasi(ds.y[m_te], clf_lr.predict(X_te))

        clf_mlp = latih_mlp(X_tr, ds.y[m_tr], hp_mlp, seed)
        met_mlp = hitung_metrik_klasifikasi(ds.y[m_te], clf_mlp.predict(X_te))

        jarak_bulan = round(BULAN_BATCH_D2[k][0] - BULAN_BATCH_D2[b_tr_luar[-1]][0], 2)
        hasil_lipatan.append(
            {
                "lipatan": idx_lipatan,
                "batch_latih": b_tr_luar,
                "batch_uji": k,
                "bulan_uji": BULAN_BATCH_D2[k][1],
                "jarak_bulan_dari_batch_latih_terakhir": jarak_bulan,
                "logreg_C": hp_lr,
                "logreg_macro_f1": met_lr["macro_f1"],
                "logreg_balanced_acc": met_lr["balanced_accuracy"],
                "logreg_accuracy": met_lr["accuracy"],
                "mlp_alpha": hp_mlp,
                "mlp_macro_f1": met_mlp["macro_f1"],
                "mlp_balanced_acc": met_mlp["balanced_accuracy"],
                "mlp_accuracy": met_mlp["accuracy"],
            }
        )
        print(
            f"[Lipatan {idx_lipatan} | Uji B{k}] "
            f"LogReg(C={hp_lr}) F1={met_lr['macro_f1']:.4f} BalAcc={met_lr['balanced_accuracy']:.4f} | "
            f"MLP(alpha={hp_mlp}) F1={met_mlp['macro_f1']:.4f} BalAcc={met_mlp['balanced_accuracy']:.4f}"
        )
    return hasil_lipatan


def simpan_model_json(
    jenis: str,
    clf,
    skaler: PenskalaStandar,
    hp: float,
    seed: int,
    manifes_sha: str,
    path: Path,
) -> tuple[str, dict]:
    if jenis == "mlp":
        w1 = np.asarray(clf.coefs_[0], dtype=np.float32)       # (128, 32)
        b1 = np.asarray(clf.intercepts_[0], dtype=np.float32)  # (32,)
        w2 = np.asarray(clf.coefs_[1], dtype=np.float32)       # (32, 6)
        b2 = np.asarray(clf.intercepts_[1], dtype=np.float32)  # (6,)
        bobot_int8_byte = int(w1.size + w2.size + b1.size * 4 + b2.size * 4 + 128 * 4 * 2)
        penyangga_byte = int(128 * 4 + w1.shape[1] * 4 + 6 * 4)
        obj = {
            "schema_version": "1.0",
            "model_id": "P2-mlp-128x32x6-v1",
            "jenis": "mlp",
            "arsitektur": [128, int(w1.shape[1]), 6],
            "aktivasi": "relu",
            "hiperparameter": {"alpha": hp},
            "seed": seed,
            "manifes_uji_sha256": manifes_sha,
            "nama_kelas": NAMA_KELAS_D2,
            "estimasi_bobot_int8_byte": bobot_int8_byte,
            "estimasi_penyangga_kerja_byte": penyangga_byte,
            "skaler": {
                "rerata": [float(v) for v in skaler.rerata_],
                "skala": [float(v) for v in skaler.skala_],
            },
            "lapis": [
                {"W": w1.tolist(), "b": b1.tolist(), "aktivasi": "relu"},
                {"W": w2.tolist(), "b": b2.tolist(), "aktivasi": "linear"},
            ],
        }
    else:
        w = np.asarray(clf.coef_.T, dtype=np.float32)          # (128, 6)
        b = np.asarray(clf.intercept_, dtype=np.float32)       # (6,)
        bobot_int8_byte = int(w.size + b.size * 4 + 128 * 4 * 2)
        penyangga_byte = int(128 * 4 + 6 * 4)
        obj = {
            "schema_version": "1.0",
            "model_id": "P2-logreg-128x6-v1",
            "jenis": "logreg",
            "arsitektur": [128, 6],
            "aktivasi": "linear",
            "hiperparameter": {"C": hp},
            "seed": seed,
            "manifes_uji_sha256": manifes_sha,
            "nama_kelas": NAMA_KELAS_D2,
            "estimasi_bobot_int8_byte": bobot_int8_byte,
            "estimasi_penyangga_kerja_byte": penyangga_byte,
            "skaler": {
                "rerata": [float(v) for v in skaler.rerata_],
                "skala": [float(v) for v in skaler.skala_],
            },
            "lapis": [
                {"W": w.tolist(), "b": b.tolist(), "aktivasi": "linear"},
            ],
        }

    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")
    sha = hashlib.sha256(path.read_bytes()).hexdigest()
    Path(str(path) + ".sha256").write_text(f"{sha}  {path.relative_to(ROOT).as_posix()}\n", encoding="utf-8")
    return sha, {
        "model_id": obj["model_id"],
        "estimasi_bobot_int8_byte": bobot_int8_byte,
        "estimasi_penyangga_kerja_byte": penyangga_byte,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Pelatihan & validasi silang bersarang D2 (P2).")
    parser.add_argument("--keluaran-metrik", default="hasil/metrik_P2.json")
    parser.add_argument("--tanpa-simpan-model", action="store_true", help="Dipakai saat uji reproduktibilitas.")
    args = parser.parse_args()

    manifes = verifikasi_manifes()
    manifes_sha = MANIFES_SHA_PATH.read_text(encoding="utf-8").strip().split()[0]
    seed = int(manifes["seed"])
    batch_latih = [int(b) for b in manifes["batch_latih"]]
    batch_uji = [int(b) for b in manifes["batch_uji"]]

    ds = muat_d2()
    print(f"Manifes terverifikasi (SHA-256: {manifes_sha[:16]}...). Seed={seed}")
    print("\n--- 1. Validasi Silang Bersarang Arah Maju (B1..B7) ---")
    lipatan = jalankan_nested_cv_luar(ds, batch_latih, seed)

    lr_f1s = [r["logreg_macro_f1"] for r in lipatan]
    mlp_f1s = [r["mlp_macro_f1"] for r in lipatan]
    lr_bal = [r["logreg_balanced_acc"] for r in lipatan]
    mlp_bal = [r["mlp_balanced_acc"] for r in lipatan]

    # Pilih model utama berdasarkan skor lingkar luar (TIDAK melihat B8..B10)
    model_utama = "mlp" if float(np.mean(mlp_f1s)) >= float(np.mean(lr_f1s)) else "logreg"
    print(
        f"\nRingkasan Lingkar Luar (B3..B7): "
        f"LogReg F1={np.mean(lr_f1s):.4f}±{np.std(lr_f1s):.4f} | "
        f"MLP F1={np.mean(mlp_f1s):.4f}±{np.std(mlp_f1s):.4f} -> Model utama: {model_utama}"
    )

    print("\n--- 2. Pelatihan Final (B1..B7) & Evaluasi Himpunan Uji Beku (B8..B10) ---")
    hp_lr_final, jejak_lr = pilih_hiperparameter_dalam(ds, batch_latih, "logreg", seed)
    hp_mlp_final, jejak_mlp = pilih_hiperparameter_dalam(ds, batch_latih, "mlp", seed)

    m_tr_final = np.isin(ds.batches, batch_latih)
    skaler_final = PenskalaStandar().fit(ds.X[m_tr_final])
    X_tr_final = skaler_final.transform(ds.X[m_tr_final])

    clf_lr_final = latih_logreg(X_tr_final, ds.y[m_tr_final], hp_lr_final, seed)
    clf_mlp_final = latih_mlp(X_tr_final, ds.y[m_tr_final], hp_mlp_final, seed)

    per_batch_uji = []
    bulan_akhir_latih = BULAN_BATCH_D2[batch_latih[-1]][0]  # B7 = bulan 21.0
    for jarak_idx, b in enumerate(batch_uji, start=1):
        m_b = ds.batches == b
        X_b = skaler_final.transform(ds.X[m_b])
        met_lr_b = hitung_metrik_klasifikasi(ds.y[m_b], clf_lr_final.predict(X_b))
        met_mlp_b = hitung_metrik_klasifikasi(ds.y[m_b], clf_mlp_final.predict(X_b))
        jarak_bulan = round(BULAN_BATCH_D2[b][0] - bulan_akhir_latih, 2)
        per_batch_uji.append(
            {
                "batch_uji": b,
                "bulan": BULAN_BATCH_D2[b][1],
                "jarak_batch": jarak_idx,
                "jarak_bulan": jarak_bulan,
                "jumlah_sampel": int(np.sum(m_b)),
                "logreg": met_lr_b,
                "mlp": met_mlp_b,
            }
        )
        print(
            f"[Uji Beku B{b} | jarak {jarak_idx} batch / +{jarak_bulan} bln] "
            f"LogReg F1={met_lr_b['macro_f1']:.4f} BalAcc={met_lr_b['balanced_accuracy']:.4f} | "
            f"MLP F1={met_mlp_b['macro_f1']:.4f} BalAcc={met_mlp_b['balanced_accuracy']:.4f}"
        )

    m_te_gab = np.isin(ds.batches, batch_uji)
    X_te_gab = skaler_final.transform(ds.X[m_te_gab])
    met_lr_gab = hitung_metrik_klasifikasi(ds.y[m_te_gab], clf_lr_final.predict(X_te_gab))
    met_mlp_gab = hitung_metrik_klasifikasi(ds.y[m_te_gab], clf_mlp_final.predict(X_te_gab))

    clf_utama = clf_mlp_final if model_utama == "mlp" else clf_lr_final
    hp_utama = hp_mlp_final if model_utama == "mlp" else hp_lr_final
    met_utama_gab = met_mlp_gab if model_utama == "mlp" else met_lr_gab

    model_info = {}
    if not args.tanpa_simpan_model:
        sha_model, model_info = simpan_model_json(
            model_utama,
            clf_utama,
            skaler_final,
            hp_utama,
            seed,
            manifes_sha,
            ROOT / "hasil" / "model_P2.json",
        )
        model_info["sha256"] = sha_model
        # Pastikan mematuhi anggaran memori dari src/konfigurasi.yaml (T-MOD-03)
        assert model_info["estimasi_bobot_int8_byte"] <= ANGGARAN_BOBOT_BYTE, "Melebihi anggaran bobot!"
        assert model_info["estimasi_penyangga_kerja_byte"] <= ANGGARAN_PENYANGGA_BYTE, "Melebihi anggaran penyangga!"

        # Simpan CSV & DAT untuk gnuplot
        csv_lipatan = ROOT / "hasil" / "skor_per_lipatan.csv"
        with csv_lipatan.open("w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(
                [
                    "lipatan",
                    "batch_uji",
                    "mlp_macro_f1",
                    "mlp_balanced_acc",
                    "logreg_macro_f1",
                    "logreg_balanced_acc",
                ]
            )
            for r in lipatan:
                w.writerow(
                    [
                        r["lipatan"],
                        r["batch_uji"],
                        r["mlp_macro_f1"],
                        r["mlp_balanced_acc"],
                        r["logreg_macro_f1"],
                        r["logreg_balanced_acc"],
                    ]
                )

        dat_lipatan = ROOT / "dok" / "dat" / "skor_per_lipatan.dat"
        dat_lipatan.parent.mkdir(parents=True, exist_ok=True)
        lines_dat = ["# lipatan macro_f1_utama balanced_acc_utama macro_f1_garis_dasar batch_uji"]
        for r in lipatan:
            f1_u = r["mlp_macro_f1"] if model_utama == "mlp" else r["logreg_macro_f1"]
            ba_u = r["mlp_balanced_acc"] if model_utama == "mlp" else r["logreg_balanced_acc"]
            lines_dat.append(f"{r['lipatan']} {f1_u:.6f} {ba_u:.6f} {r['logreg_macro_f1']:.6f} B{r['batch_uji']}")
        dat_lipatan.write_text("\n".join(lines_dat) + "\n", encoding="utf-8")

        csv_jarak = ROOT / "hasil" / "skor_jarak_batch.csv"
        with csv_jarak.open("w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(
                [
                    "jarak_batch",
                    "jarak_bulan",
                    "batch_uji",
                    "jumlah_sampel",
                    "mlp_macro_f1",
                    "mlp_balanced_acc",
                    "logreg_macro_f1",
                    "logreg_balanced_acc",
                ]
            )
            for r in per_batch_uji:
                w.writerow(
                    [
                        r["jarak_batch"],
                        r["jarak_bulan"],
                        f"B{r['batch_uji']}",
                        r["jumlah_sampel"],
                        r["mlp"]["macro_f1"],
                        r["mlp"]["balanced_accuracy"],
                        r["logreg"]["macro_f1"],
                        r["logreg"]["balanced_accuracy"],
                    ]
                )

        dat_jarak = ROOT / "dok" / "dat" / "skor_jarak_batch.dat"
        lines_j = ["# jarak_batch jarak_bulan mlp_macro_f1 logreg_macro_f1 mlp_bal_acc logreg_bal_acc"]
        for r in per_batch_uji:
            lines_j.append(
                f"{r['jarak_batch']} {r['jarak_bulan']} "
                f"{r['mlp']['macro_f1']:.6f} {r['logreg']['macro_f1']:.6f} "
                f"{r['mlp']['balanced_accuracy']:.6f} {r['logreg']['balanced_accuracy']:.6f}"
            )
        dat_jarak.write_text("\n".join(lines_j) + "\n", encoding="utf-8")

        simpan_matriks_kerancuan_csv(met_utama_gab["matriks_kerancuan"], ROOT / "hasil" / "matriks_kerancuan.csv")

    ringkasan = {
        "schema_version": "1.0",
        "tugas": "P2",
        "dataset": "D2",
        "seed": seed,
        "manifes_uji_sha256": manifes_sha,
        "model_utama_terpilih_dari_cv_luar": model_utama,
        "anggaran_memori": {
            "bobot_maks_byte": ANGGARAN_BOBOT_BYTE,
            "penyangga_kerja_maks_byte": ANGGARAN_PENYANGGA_BYTE,
            "model_utama": model_info,
        },
        "nested_cv_luar_B3_B7": {
            "per_lipatan": lipatan,
            "logreg_macro_f1_rerata": round(float(np.mean(lr_f1s)), 6),
            "logreg_macro_f1_sd": round(float(np.std(lr_f1s)), 6),
            "logreg_balanced_acc_rerata": round(float(np.mean(lr_bal)), 6),
            "mlp_macro_f1_rerata": round(float(np.mean(mlp_f1s)), 6),
            "mlp_macro_f1_sd": round(float(np.std(mlp_f1s)), 6),
            "mlp_balanced_acc_rerata": round(float(np.mean(mlp_bal)), 6),
        },
        "penyetelan_final_B1_B7": {
            "logreg_C_terpilih": hp_lr_final,
            "logreg_jejak_dalam": jejak_lr,
            "mlp_alpha_terpilih": hp_mlp_final,
            "mlp_jejak_dalam": jejak_mlp,
        },
        "uji_beku_B8_B10_per_jarak": per_batch_uji,
        "uji_beku_B8_B10_gabungan": {
            "logreg": met_lr_gab,
            "mlp": met_mlp_gab,
        },
    }

    out_metrik = ROOT / args.keluaran_metrik
    out_metrik.parent.mkdir(parents=True, exist_ok=True)
    out_metrik.write_text(json.dumps(ringkasan, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"\nMetrik disimpan ke: {out_metrik.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
