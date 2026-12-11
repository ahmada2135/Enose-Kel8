#!/usr/bin/env python3
"""
Skrip penangkap keluaran serial M4 dari ESP32-S3 dan penghitung ringkasan
uji vektor acuan (T-INF-01/02) serta distribusi waktu inferensi (T-INF-03).

Menghasilkan:
- `hasil/uji_acuan_papan.csv` (100 baris keluaran inferensi di papan)
- `hasil/waktu_inferensi.csv` (1000 baris latensi inferensi dalam us)
- `dok/dat/waktu_inferensi_cdf.dat` (data CDF empiris untuk gnuplot)
- `hasil/ringkasan_m4.json` (median, p95, maks, selisih maks/rerata, beda label)
"""

from __future__ import annotations

import argparse
import csv
import json
import subprocess
import sys
import time
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT_ACUAN = ROOT / "hasil" / "uji_acuan_papan.csv"
OUT_WAKTU = ROOT / "hasil" / "waktu_inferensi.csv"
OUT_CDF = ROOT / "dok" / "dat" / "waktu_inferensi_cdf.dat"
OUT_RINGKASAN = ROOT / "hasil" / "ringkasan_m4.json"


def baca_serial_windows(port: str, baud: int, timeout_s: int) -> list[str]:
    """Membaca baris serial melalui PowerShell .NET SerialPort tanpa dependensi pyserial."""
    ps_script = f"""
$p = New-Object System.IO.Ports.SerialPort '{port}',{baud},None,8,one
$p.ReadTimeout = 500
$p.DtrEnable = $false
$p.RtsEnable = $false
$p.Open()
$end = (Get-Date).AddSeconds({timeout_s})
try {{
    while ((Get-Date) -lt $end) {{
        try {{
            $line = $p.ReadLine()
            Write-Output $line
            if ($line -match 'M4_SELESAI') {{ break }}
        }} catch [System.TimeoutException] {{
            # lanjut tunggu sampai timeout global
        }}
    }}
}} finally {{
    $p.Close()
}}
"""
    proc = subprocess.run(
        ["powershell", "-NoProfile", "-Command", ps_script],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0:
        raise RuntimeError(f"Gagal membaca serial {port}: {proc.stderr}")
    return [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]


def proses_baris(baris: list[str]) -> dict:
    acuan_rows: list[list[str]] = []
    waktu_rows: list[tuple[int, int]] = []
    meta_mulai = ""

    for ln in baris:
        if ln.startswith("M4_MULAI,"):
            meta_mulai = ln
        elif ln.startswith("ACUAN_CSV,"):
            parts = ln.split(",")[1:]
            if len(parts) == 12:
                acuan_rows.append(parts)
        elif ln.startswith("WAKTU_CSV,"):
            parts = ln.split(",")[1:]
            if len(parts) == 2:
                waktu_rows.append((int(parts[0]), int(parts[1])))

    if len(acuan_rows) != 100:
        raise RuntimeError(f"Diharapkan 100 baris ACUAN_CSV, tertangkap {len(acuan_rows)}.")
    if len(waktu_rows) != 1000:
        raise RuntimeError(f"Diharapkan 1000 baris WAKTU_CSV, tertangkap {len(waktu_rows)}.")

    OUT_ACUAN.parent.mkdir(parents=True, exist_ok=True)
    with OUT_ACUAN.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(
            [
                "no",
                "label_asli",
                "label_py_f32",
                "label_papan_i16",
                "selisih_maks",
                "latensi_us",
                "p0",
                "p1",
                "p2",
                "p3",
                "p4",
                "p5",
            ]
        )
        w.writerows(acuan_rows)

    with OUT_WAKTU.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["iter", "latensi_us"])
        for it, us in waktu_rows:
            w.writerow([it, us])

    selisih_arr = np.array([float(r[4]) for r in acuan_rows], dtype=np.float64)
    beda_label = sum(1 for r in acuan_rows if int(r[2]) != int(r[3]))
    benar_asli = sum(1 for r in acuan_rows if int(r[1]) == int(r[3]))

    lat_us = np.array([us for _, us in waktu_rows], dtype=np.float64)
    lat_sorted = np.sort(lat_us)
    cdf_y = np.arange(1, len(lat_sorted) + 1) / float(len(lat_sorted))

    OUT_CDF.parent.mkdir(parents=True, exist_ok=True)
    cdf_lines = ["# latensi_us proporsi_kumulatif"]
    for x, y in zip(lat_sorted, cdf_y):
        cdf_lines.append(f"{x:.1f} {y:.6f}")
    OUT_CDF.write_text("\n".join(cdf_lines) + "\n", encoding="utf-8")

    ringkasan = {
        "schema_version": "1.0",
        "meta_perangkat": meta_mulai,
        "frekuensi_cpu_mhz": 240,
        "keadaan_cache": "panas (10 kali pemanasan sebelum 1000 pengulangan)",
        "ambang_selisih_skor_maks": 0.05,
        "anggaran_waktu_p95_ms": 10.0,
        "uji_vektor_acuan": {
            "jumlah_vektor": len(acuan_rows),
            "selisih_skor_maks_papan_vs_py_f32": round(float(np.max(selisih_arr)), 8),
            "selisih_skor_rerata_baris_maks": round(float(np.mean(selisih_arr)), 8),
            "jumlah_beda_label_vs_py_f32": int(beda_label),
            "cocok_label_asli_d2": int(benar_asli),
            "lulus_ambang": bool(float(np.max(selisih_arr)) <= 0.05),
        },
        "waktu_inferensi": {
            "jumlah_pengulangan": len(waktu_rows),
            "min_us": round(float(np.min(lat_us)), 2),
            "median_us": round(float(np.median(lat_us)), 2),
            "p95_us": round(float(np.percentile(lat_us, 95)), 2),
            "maks_us": round(float(np.max(lat_us)), 2),
            "rerata_us": round(float(np.mean(lat_us)), 2),
            "median_ms": round(float(np.median(lat_us)) / 1000.0, 4),
            "p95_ms": round(float(np.percentile(lat_us, 95)) / 1000.0, 4),
            "maks_ms": round(float(np.max(lat_us)) / 1000.0, 4),
            "lulus_anggaran_p95": bool((float(np.percentile(lat_us, 95)) / 1000.0) <= 10.0),
        },
    }
    OUT_RINGKASAN.write_text(json.dumps(ringkasan, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return ringkasan


def main() -> int:
    parser = argparse.ArgumentParser(description="Tangkap log serial M4 dari ESP32-S3.")
    parser.add_argument("--port", default="COM4")
    parser.add_argument("--baud", type=int, default=115200)
    parser.add_argument("--timeout", type=int, default=30)
    args = parser.parse_args()

    print(f"Menangkap keluaran M4 dari {args.port} ({args.baud} baud, timeout {args.timeout}s)...")
    baris = baca_serial_windows(args.port, args.baud, args.timeout)
    ring = proses_baris(baris)
    print(json.dumps(ring, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
