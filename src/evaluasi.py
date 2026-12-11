#!/usr/bin/env python3
"""
Modul evaluasi metrik klasifikasi wajib (Tabel 5.2) untuk Tugas P2 (Dataset D2).
Menghitung Macro-F1, Balanced Accuracy, Akurasi, Presisi/Recall per kelas,
dan Matriks Kerancuan 6x6 penuh.
"""

from __future__ import annotations

import csv
from pathlib import Path
import numpy as np
from sklearn.metrics import (
    accuracy_score,
    balanced_accuracy_score,
    confusion_matrix,
    f1_score,
    precision_recall_fscore_support,
)

from src.muat import NAMA_KELAS_D2


def hitung_metrik_klasifikasi(y_true: np.ndarray, y_pred: np.ndarray) -> dict:
    semua_label = list(range(len(NAMA_KELAS_D2)))
    label_hadir = sorted(int(v) for v in np.unique(y_true))
    kelas_absen = [NAMA_KELAS_D2[i] for i in semua_label if i not in label_hadir]

    # Hitung Macro-F1 hanya atas kelas yang hadir (Bagian 6.2.1)
    macro_f1 = float(f1_score(y_true, y_pred, labels=label_hadir, average="macro", zero_division=0))
    bal_acc = float(balanced_accuracy_score(y_true, y_pred))
    acc = float(accuracy_score(y_true, y_pred))
    prec, rec, f1_cls, sup = precision_recall_fscore_support(
        y_true, y_pred, labels=semua_label, average=None, zero_division=0
    )
    cm = confusion_matrix(y_true, y_pred, labels=semua_label)

    per_kelas = {}
    for idx, nama in enumerate(NAMA_KELAS_D2):
        per_kelas[nama] = {
            "presisi": round(float(prec[idx]), 6),
            "recall": round(float(rec[idx]), 6),
            "f1": round(float(f1_cls[idx]), 6),
            "dukungan": int(sup[idx]),
        }

    return {
        "macro_f1": round(macro_f1, 6),
        "balanced_accuracy": round(bal_acc, 6),
        "accuracy": round(acc, 6),
        "jumlah_sampel": int(len(y_true)),
        "kelas_absen": kelas_absen,
        "per_kelas": per_kelas,
        "matriks_kerancuan": cm.tolist(),
    }


def simpan_matriks_kerancuan_csv(cm: list[list[int]], path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["aktual\\prediksi"] + NAMA_KELAS_D2)
        for nama, baris in zip(NAMA_KELAS_D2, cm):
            w.writerow([nama] + [int(v) for v in baris])
