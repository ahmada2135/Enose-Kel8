#!/usr/bin/env python3
"""
Modul pembacaan dan verifikasi Dataset D2 (Gas Sensor Array Drift Dataset
at Different Concentrations) — Bagian 5.3.1.

Membaca langsung dari arsip terverifikasi `data/raw/D2_drift_concentrations.zip`,
memverifikasi SHA-256 terhadap `data/checksums.sha256`, dan mengembalikan larik
terstruktur beserta pengenal baris deterministik (`D2:batchXX:barisYYYYY`).
"""

from __future__ import annotations

import hashlib
import zipfile
from dataclasses import dataclass
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_ZIP = ROOT / "data" / "raw" / "D2_drift_concentrations.zip"
DEFAULT_CHECKSUM = ROOT / "data" / "checksums.sha256"

NAMA_KELAS_D2 = [
    "etanol",        # 0 (asli: 1)
    "etilena",       # 1 (asli: 2)
    "amonia",        # 2 (asli: 3)
    "asetaldehida",  # 3 (asli: 4)
    "aseton",        # 4 (asli: 5)
    "toluena",       # 5 (asli: 6)
]

# Representasi bulan tengah tiap batch dari Tabel 4.3 untuk analisis jarak waktu (Bagian 6.2.2)
BULAN_BATCH_D2: dict[int, tuple[float, str]] = {
    1: (1.5, "1-2"),
    2: (6.8, "3,4,8,9,10"),
    3: (12.0, "11-13"),
    4: (14.5, "14-15"),
    5: (16.0, "16"),
    6: (18.5, "17-20"),
    7: (21.0, "21"),
    8: (22.5, "22-23"),
    9: (27.0, "24,30"),
    10: (36.0, "36"),
}


@dataclass
class DatasetD2:
    X: np.ndarray          # shape (N, 128), float32
    y: np.ndarray          # shape (N,), int64, nilai 0..5
    konsentrasi: np.ndarray  # shape (N,), float32 (ppmv)
    batches: np.ndarray    # shape (N,), int32, nilai 1..10
    row_ids: list[str]     # pengenal unik per baris, mis. D2:batch08:baris00001
    baris_dibuang: int
    sha256_arsip: str


def verifikasi_sha256_arsip(zip_path: Path, checksum_path: Path) -> str:
    if not zip_path.exists():
        raise FileNotFoundError(f"Arsip dataset tidak ditemukan: {zip_path}")
    if not checksum_path.exists():
        raise FileNotFoundError(f"Berkas checksum wajib tidak ditemukan (fail-closed): {checksum_path}")

    h = hashlib.sha256()
    with zip_path.open("rb") as f:
        while True:
            chunk = f.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
    actual = h.hexdigest()

    try:
        rel_target = zip_path.resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        rel_target = zip_path.name

    ditemukan = False
    for baris in checksum_path.read_text(encoding="utf-8").splitlines():
        baris = baris.strip()
        if not baris or baris.startswith("#"):
            continue
        parts = baris.split("  ", 1)
        if len(parts) != 2:
            continue
        expected, rel = parts[0].strip().lower(), parts[1].strip()
        if rel == rel_target or Path(rel).name == zip_path.name:
            ditemukan = True
            if actual != expected:
                raise ValueError(
                    f"SHA-256 tidak cocok untuk {rel_target}: harap={expected}, aktual={actual}"
                )
            return actual

    if not ditemukan:
        raise ValueError(
            f"Entri SHA-256 untuk '{rel_target}' tidak ditemukan pada {checksum_path} (fail-closed)."
        )
    return actual


def muat_d2(
    zip_path: Path = DEFAULT_ZIP,
    checksum_path: Path = DEFAULT_CHECKSUM,
    verifikasi: bool = True,
) -> DatasetD2:
    sha = verifikasi_sha256_arsip(zip_path, checksum_path) if verifikasi else ""

    X_list: list[list[float]] = []
    y_list: list[int] = []
    conc_list: list[float] = []
    batch_list: list[int] = []
    row_ids: list[str] = []
    baris_dibuang = 0

    with zipfile.ZipFile(zip_path) as z:
        for b in range(1, 11):
            fname = f"batch{b}.dat"
            no_baris = 0
            with z.open(fname) as f:
                for raw_line in f:
                    line = raw_line.decode("utf-8", errors="replace").strip()
                    if not line:
                        continue
                    parts = line.split()
                    if ";" not in parts[0]:
                        baris_dibuang += 1
                        continue
                    cls_str, conc_str = parts[0].split(";", 1)
                    cls_idx = int(cls_str) - 1  # 1..6 -> 0..5
                    conc = float(conc_str)
                    fitur = [0.0] * 128
                    valid = True
                    for tok in parts[1:]:
                        idx_s, val_s = tok.split(":", 1)
                        idx = int(idx_s) - 1
                        if 0 <= idx < 128:
                            fitur[idx] = float(val_s)
                        else:
                            valid = False
                            break
                    if not valid:
                        baris_dibuang += 1
                        continue
                    no_baris += 1
                    X_list.append(fitur)
                    y_list.append(cls_idx)
                    conc_list.append(conc)
                    batch_list.append(b)
                    row_ids.append(f"D2:batch{b:02d}:baris{no_baris:05d}")

    return DatasetD2(
        X=np.asarray(X_list, dtype=np.float32),
        y=np.asarray(y_list, dtype=np.int64),
        konsentrasi=np.asarray(conc_list, dtype=np.float32),
        batches=np.asarray(batch_list, dtype=np.int32),
        row_ids=row_ids,
        baris_dibuang=baris_dibuang,
        sha256_arsip=sha,
    )


if __name__ == "__main__":
    ds = muat_d2()
    print(f"D2 berhasil dimuat: X={ds.X.shape}, y={ds.y.shape}, dibuang={ds.baris_dibuang}")
    print(f"SHA-256 arsip terverifikasi: {ds.sha256_arsip}")
