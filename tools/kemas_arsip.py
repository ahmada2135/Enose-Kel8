#!/usr/bin/env python3
"""
Skrip pemeriksa Daftar Periksa Penyerahan (Lampiran F.1–F.3) dan pengemas arsip
sesuai struktur wajib Bagian 15.1.1: `IoT5_5A_08_M{n}.zip`.

Pemeriksaan yang dijalankan:
- Kelengkapan seluruh berkas wajib Listing 15.1 & berkas bukti tidak kosong (size > 0).
- Validasi keberadaan seluruh path `evidence_file` yang dirujuk di matriks pengujian
  `hasil/matriks_pengujian_5A.csv` dan `hasil/matriks_integrasi_I1_I6.csv`.
- Pelaporan jujur ringkasan status (`PASS`/`PARTIAL`/`BLOCKED`/`NOT_TESTED`/`N/A`/`FAIL`)
  tanpa menyamarkan butir terbuka sebagai `PASS`.
- Pemindaian keamanan F.2 (nol kredensial, nol `.env`/`.bin`/`.pem`/`.key`/`.doc`/`.docx`,
  termasuk pemindaian riwayat commit Git).
- Verifikasi integritas arsip ZIP (`testzip()`).
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import re
import subprocess
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

DIR_DIABAIKAN = {".git", ".venv", "venv", "__pycache__", "target", "raw", "overleaf_draft", "ota_bin"}
BERKAS_DIABAIKAN = {
    ".env",
    ".env.local",
    "Panduan_Penugasan_IoT_5A_5C.md",
    "Instruksi_Pengerjaan_Kelas_5C.md",
}
EKSTENSI_DILARANG = {".doc", ".docx", ".pem", ".key", ".crt", ".p12", ".zip", ".bin"}

POLA_RAHASIA = [
    re.compile(r"-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----"),
    re.compile(r"AKIA[0-9A-Z]{16}"),
    re.compile(r"ghp_[0-9A-Za-z]{36}"),
    re.compile(r"^(WIFI_PASSWORD|MQTT_PASSWORD)[ \t]*=[ \t]*\S+", re.MULTILINE),
]

BERKAS_WAJIB_5A = [
    "README.md",
    "FINAL_AUDIT_5A.md",
    "requirements.txt",
    ".env.contoh",
    ".gitignore",
    "data/kartu_data_D2.md",
    "data/checksums.sha256",
    "src/muat.py",
    "src/praproses.py",
    "src/latih.py",
    "src/evaluasi.py",
    "src/konfigurasi.yaml",
    "tools/uji_checksum.py",
    "tools/uji_praproses.py",
    "tools/ekspor_bobot.py",
    "tools/buat_vektor_acuan.py",
    "tools/penerbit_tiruan.py",
    "tools/bangkit_nilai_5a.py",
    "firmware/Cargo.toml",
    "firmware/Cargo.lock",
    "firmware/partisi.csv",
    "firmware/src/main.rs",
    "firmware/src/model.rs",
    "firmware/src/model.rs.sha256",
    "firmware/src/akuisisi.rs",
    "firmware/src/ca_emqx.rs",
    "firmware/src/inferensi.rs",
    "firmware/src/telemetri.rs",
    "firmware/src/ota.rs",
    "firmware/src/jaringan.rs",
    "hasil/manifes_uji.json",
    "hasil/manifes_uji.json.sha256",
    "hasil/metrik_P2.json",
    "hasil/skor_per_lipatan.csv",
    "hasil/matriks_kerancuan.csv",
    "hasil/kuantisasi_simulasi.json",
    "hasil/vektor_acuan.csv",
    "hasil/uji_acuan_papan.csv",
    "hasil/waktu_inferensi.csv",
    "hasil/replay_hasil.csv",
    "hasil/ringkasan_m4.json",
    "hasil/ringkasan_m5_m6.json",
    "hasil/build_metadata.json",
    "hasil/firmware_m5_m6.sha256",
    "hasil/matriks_pengujian_5A.csv",
    "hasil/matriks_integrasi_I1_I6.csv",
    "hasil/ringkasan_penerimaan_A1_A8.md",
    "hasil/lingkungan.txt",
    "laporan_5A/laporan.tex",
    "laporan_5A/laporan.pdf",
    "laporan_5A/nilai.tex",
    "laporan_5A/referensi.bib",
    "kontrak/kontrak_mqtt_v1.0.md",
    "kontrak/kontrak_ota_v1.0.md",
    "kontrak/berita_acara_integrasi_08.md",
] + [f"hasil/ota_status_T-OTA-0{i}.log" for i in range(1, 8)]


def kumpulkan_berkas() -> list[Path]:
    hasil: list[Path] = []
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(ROOT)
        if any(part in DIR_DIABAIKAN for part in rel.parts):
            continue
        if rel.name in BERKAS_DIABAIKAN:
            continue
        if path.suffix.lower() in EKSTENSI_DILARANG:
            continue
        if rel.parts[0] in {"laporan_5A", "Laporan Final"} and path.suffix.lower() in {
            ".aux", ".bbl", ".blg", ".log", ".out", ".toc", ".lof", ".lot", ".fls", ".fdb_latexmk", ".gz"
        }:
            continue
        if rel.parts[0] == "Laporan Final" and len(rel.parts) > 1 and rel.parts[1] in {"5A", "5C"}:
            continue
        hasil.append(path)
    return hasil


def pindai_kredensial(berkas_list: list[Path]) -> list[str]:
    temuan: list[str] = []
    for p in berkas_list:
        if p.suffix.lower() in {".pdf", ".png", ".jpg", ".pyc"} or p.name == "kemas_arsip.py":
            continue
        try:
            teks = p.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for pola in POLA_RAHASIA:
            if pola.search(teks):
                temuan.append(f"{p.relative_to(ROOT)} cocok pola sensitif")

    proc = subprocess.run(
        ["git", "log", "-S", "-----BEGIN PRIVATE KEY-----", "--oneline", "--", ".", ":!tools/kemas_arsip.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode == 0 and proc.stdout.strip():
        temuan.append("Ditemukan 'BEGIN PRIVATE KEY' pada riwayat commit Git!")
    return temuan


def validasi_matriks(csv_rel: str) -> tuple[list[str], Counter]:
    masalah: list[str] = []
    ringkas: Counter = Counter()
    p = ROOT / csv_rel
    if not p.exists() or p.stat().st_size == 0:
        return [f"Matriks hilang/kosong: {csv_rel}"], ringkas

    with p.open("r", encoding="utf-8", newline="") as f:
        reader = csv.DictReader(f)
        for row in reader:
            st = (row.get("status") or "").strip()
            ringkas[st] += 1
            ev_raw = (row.get("evidence_file") or "").strip()
            for part in [x.strip() for x in ev_raw.split(";") if x.strip()]:
                ep = ROOT / part
                if not ep.exists():
                    masalah.append(f"{csv_rel}: path bukti tidak ditemukan -> {part}")
                elif ep.stat().st_size == 0:
                    masalah.append(f"{csv_rel}: berkas bukti kosong (0 B) -> {part}")
    return masalah, ringkas


def cek_kelengkapan() -> tuple[list[str], list[str], dict[str, Counter]]:
    hilang: list[str] = []
    catatan: list[str] = []
    status_matriks: dict[str, Counter] = {}

    for rel in BERKAS_WAJIB_5A:
        p = ROOT / rel
        if not p.exists():
            hilang.append(f"{rel} (hilang)")
        elif p.stat().st_size == 0:
            hilang.append(f"{rel} (kosong 0 byte)")

    for nama in ["skor_per_lipatan", "skor_jarak_batch", "waktu_inferensi_cdf", "ota_timeline"]:
        for sub, ext in [("gnuplot", ".gp"), ("dat", ".dat"), ("gbr", ".pdf")]:
            p = ROOT / "laporan_5A" / sub / f"{nama}{ext}"
            if not p.exists() or p.stat().st_size == 0:
                hilang.append(str(p.relative_to(ROOT)))

    for m_rel in ["hasil/matriks_pengujian_5A.csv", "hasil/matriks_integrasi_I1_I6.csv"]:
        msl, cnt = validasi_matriks(m_rel)
        hilang.extend(msl)
        status_matriks[m_rel] = cnt
        terbuka = sum(cnt[k] for k in ("PARTIAL", "BLOCKED", "NOT_TESTED", "FAIL"))
        if terbuka > 0:
            catatan.append(f"{m_rel}: {dict(cnt)} ({terbuka} butir belum PASS penuh — dicatat jujur).")

    return hilang, catatan, status_matriks


def main() -> int:
    parser = argparse.ArgumentParser(description="Periksa daftar periksa F.1-F.3 & kemas arsip penyerahan 5A.")
    parser.add_argument("--milestone", default="8", help="Nomor milestone untuk nama zip (bawaan: 8 -> M8).")
    parser.add_argument("--cek-saja", action="store_true", help="Hanya jalankan audit tanpa membuat berkas zip.")
    args = parser.parse_args()

    berkas = kumpulkan_berkas()
    hilang, catatan, status_matriks = cek_kelengkapan()
    temuan_rahasia = pindai_kredensial(berkas)

    print("=== AUDIT DAFTAR PERIKSA PENYERAHAN (LAMPIRAN F.1-F.3) ===")
    print(f"Total berkas siap kemas : {len(berkas)}")
    if hilang:
        print(f"[GAGAL] Berkas/bukti bermasalah ({len(hilang)}):")
        for h in hilang:
            print(f"  - {h}")
    else:
        print("[OK] Seluruh berkas wajib Kelas 5A (Listing 15.1), matriks, & path bukti valid dan tidak kosong.")

    if temuan_rahasia:
        print(f"[GAGAL KEAMANAN F.2] Ditemukan potensi rahasia ({len(temuan_rahasia)}):")
        for t in temuan_rahasia:
            print(f"  - {t}")
        return 1
    print("[OK] Pemindaian keamanan F.2 bersih (0 kredensial/kunci privat, 0 berkas .env/.bin/.doc/.docx).")

    if catatan:
        print("[STATUS TERBUKA JUJUR]:")
        for c in catatan:
            print(f"  - {c}")

    if args.cek_saja or hilang:
        return 1 if hilang else 0

    nama_akar = f"IoT5_5A_08_M{args.milestone}"
    out_zip = ROOT / f"{nama_akar}.zip"
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for p in berkas:
            arcname = f"{nama_akar}/{p.relative_to(ROOT).as_posix()}"
            zf.write(p, arcname=arcname)

    # Verifikasi integritas ZIP (testzip)
    with zipfile.ZipFile(out_zip, "r") as zf:
        bad = zf.testzip()
        if bad is not None:
            print(f"[GAGAL] Arsip ZIP rusak pada entri: {bad}")
            return 1
        n_entri = len(zf.namelist())

    sha = hashlib.sha256(out_zip.read_bytes()).hexdigest()
    print(f"\n[OK] Arsip dibuat & diverifikasi: {out_zip.name} ({out_zip.stat().st_size:,} byte, {n_entri} berkas)")
    print(f"     SHA-256                    : {sha}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
