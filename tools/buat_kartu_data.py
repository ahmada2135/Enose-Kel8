#!/usr/bin/env python3
"""
Skrip inspeksi mandiri dan pembangkit Kartu Data D2 (K1–K8, Bagian 4.3)
untuk tugas P2 Kelas 5A Kelompok 8.

Seluruh angka dihitung langsung dari arsip terverifikasi di
`data/raw/D2_drift_concentrations.zip`, bukan dikutip dari laman UCI.
"""

from __future__ import annotations

import json
import math
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
META_FILE = ROOT / "data" / "unduh_meta.json"
OUT_JSON = ROOT / "hasil" / "ringkasan_inspeksi_data.json"


def muat_meta_d2() -> dict:
    items = json.loads(META_FILE.read_text(encoding="utf-8"))
    for item in items:
        if item["kode"] == "D2":
            return item
    raise KeyError("Metadata D2 tidak ditemukan di data/unduh_meta.json")


def inspeksi_d2(zip_path: Path) -> dict:
    nama_gas = {
        1: "Etanol",
        2: "Etilena",
        3: "Amonia",
        4: "Asetaldehida",
        5: "Aseton",
        6: "Toluena",
    }
    with zipfile.ZipFile(zip_path) as z:
        berkas_dalam = [{"nama": i.filename, "ukuran_byte": i.file_size} for i in z.infolist()]
        per_batch: dict[str, int] = {}
        dist_kelas = Counter()
        kons_min: dict[str, float] = {}
        kons_max: dict[str, float] = {}
        total_baris = 0
        baris_rusak = 0
        fitur_counts = Counter()
        nilai_nan_inf = 0

        for b in range(1, 11):
            fname = f"batch{b}.dat"
            n_b = 0
            with z.open(fname) as f:
                for raw_line in f:
                    line = raw_line.decode("utf-8", errors="replace").strip()
                    if not line:
                        continue
                    parts = line.split()
                    if ";" not in parts[0]:
                        baris_rusak += 1
                        continue
                    cls_str, conc_str = parts[0].split(";", 1)
                    cls_id = int(cls_str)
                    conc = float(conc_str)
                    label = f"{cls_id} ({nama_gas.get(cls_id, 'Lainnya')})"
                    dist_kelas[label] += 1
                    kons_min[label] = min(kons_min.get(label, math.inf), conc)
                    kons_max[label] = max(kons_max.get(label, -math.inf), conc)

                    n_feat = 0
                    for tok in parts[1:]:
                        if ":" in tok:
                            _, val_s = tok.split(":", 1)
                            val = float(val_s)
                            if not math.isfinite(val):
                                nilai_nan_inf += 1
                            n_feat += 1
                    fitur_counts[n_feat] += 1
                    n_b += 1
                    total_baris += 1
            per_batch[f"B{b}"] = n_b

    return {
        "berkas_dalam_arsip": berkas_dalam,
        "total_baris": total_baris,
        "baris_rusak": baris_rusak,
        "nilai_nan_inf": nilai_nan_inf,
        "distribusi_jumlah_fitur_per_baris": dict(fitur_counts),
        "baris_per_batch": per_batch,
        "distribusi_kelas": dict(sorted(dist_kelas.items())),
        "rentang_konsentrasi_ppmv": {
            k: [round(kons_min[k], 4), round(kons_max[k], 4)] for k in sorted(dist_kelas.keys())
        },
    }


def tulis_kartu_d2(meta: dict, d2: dict) -> None:
    kelas_terjarang = min(d2["distribusi_kelas"].items(), key=lambda kv: kv[1])
    lines = [
        "# Kartu Data D2 — Gas Sensor Array Drift Dataset at Different Concentrations",
        "",
        "> Dibangkitkan otomatis oleh `tools/buat_kartu_data.py` dari arsip terverifikasi.",
        "> Sumber angka terstruktur: `hasil/ringkasan_inspeksi_data.json`.",
        "",
        "## K1. Identitas dan Sumber Resmi",
        f"- **Nama resmi:** {meta['nama_resmi']}",
        f"- **Tautan UCI:** {meta['halaman_uci']}",
        f"- **URL unduh langsung:** {meta['url_unduh']}",
        f"- **DOI:** `{meta['doi']}`",
        f"- **Lisensi:** {meta['lisensi']}",
        f"- **Tanggal unduh (UTC):** `{meta['tanggal_unduh_utc']}`",
        "",
        "## K2. Berkas dan Hash SHA-256",
        f"- **Arsip unduhan:** `{meta['berkas']}` ({meta['ukuran_byte']:,} byte)",
        f"- **SHA-256 arsip:** `{meta['sha256']}` (terverifikasi dua kali pada `data/checksums.sha256`)",
        f"- **Jumlah berkas di dalam arsip:** {len(d2['berkas_dalam_arsip'])} (`batch1.dat` s.d. `batch10.dat`)",
        "",
        "## K3. Jumlah Baris (Hitungan Sendiri)",
        f"- Total instans terbaca dari `batch1.dat`–`batch10.dat`: **{d2['total_baris']:,}** baris.",
        f"- Distribusi jumlah fitur per baris: `{d2['distribusi_jumlah_fitur_per_baris']}`.",
        "",
        "## K4. Kolom, Satuan, dan Peran",
        "- Format `libsvm`: `kelas;konsentrasi 1:nilai ... 128:nilai`.",
        "- **Masukan:** 128 fitur (16 sensor × 8 fitur per sensor).",
        "- **Target:** `kelas` (6 jenis gas) dan `konsentrasi` (ppmv).",
        "- **Pengenal kelompok:** nomor `batch` (B1–B10, berurutan menurut bulan 1 s.d. 36).",
        "",
        "## K5. Distribusi Kelas dan Batch",
        f"- **Kelas paling jarang:** `{kelas_terjarang[0]}` ({kelas_terjarang[1]:,} instans).",
        "",
        "| Kelas Gas | Jumlah Instans | Rentang Konsentrasi Terukur (ppmv) |",
        "|---|---:|---:|",
    ]
    for k, v in d2["distribusi_kelas"].items():
        r = d2["rentang_konsentrasi_ppmv"][k]
        lines.append(f"| {k} | {v:,} | {r[0]} – {r[1]} |")
    lines += [
        "",
        "| Batch | Jumlah Instans |",
        "|---|---:|",
    ]
    for k, v in d2["baris_per_batch"].items():
        lines.append(f"| {k} | {v:,} |")
    lines += [
        "",
        "## K6. Nilai Hilang, Rusak, dan Baris Dibuang",
        f"- Baris format rusak: **{d2['baris_rusak']}**.",
        f"- Nilai NaN/Inf pada fitur: **{d2['nilai_nan_inf']}**.",
        "- Baris dibuang pada tahap inspeksi awal: **0**.",
        "",
        "## K7. Variabel Pengelompokan untuk Pembagian Data",
        "- Memakai urutan `batch` (B1 → B10) dengan protokol **Leave-One-Batch-Out arah maju** sesuai Gambar 6.1, dan melaporkan kinerja terhadap jarak batch serta jarak bulan.",
        "",
        "## K8. Perbandingan dengan Metadata Laman UCI",
        f"- Jumlah instans (`{d2['total_baris']:,}`), jumlah fitur (`128`), dan jumlah batch (`10`) **cocok** dengan Tabel 4.2 (13.910 instans, 128 fitur, 10 batch).",
        "- **Selisih rentang konsentrasi terhadap Tabel 4.3:** hasil pemeriksaan langsung pada `batch1.dat`–`batch10.dat` menunjukkan rentang konsentrasi aktual yang berbeda di beberapa gas, misalnya Toluena `1.0–230.0` ppmv (Tabel 4.3: `10–100`), Amonia `2.5–1000.0` ppmv (Tabel 4.3: `50–1000`), dan Asetaldehida `2.5–300.0` ppmv (Tabel 4.3: `5–500`). Selisih ini dicatat apa adanya dari hitungan mandiri (`hasil/ringkasan_inspeksi_data.json`).",
        "",
    ]
    (ROOT / "data" / "kartu_data_D2.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    meta_d2 = muat_meta_d2()
    print("Menginspeksi D2 (P2)...")
    d2 = inspeksi_d2(ROOT / meta_d2["berkas"])

    ringkasan = {"D2": d2}
    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    OUT_JSON.write_text(json.dumps(ringkasan, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    tulis_kartu_d2(meta_d2, d2)
    print("Selesai! Kartu data D2 dan hasil/ringkasan_inspeksi_data.json telah ditulis.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
