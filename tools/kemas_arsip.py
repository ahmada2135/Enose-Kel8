#!/usr/bin/env python3
"""
Skrip pemeriksa Daftar Periksa Penyerahan (Lampiran F.1–F.3) dan pengemas arsip
sesuai struktur wajib Bagian 15.1.1: `IoT5_5A_08_M{n}.zip`.

Menjamin:
- Tidak ada berkas Word (.doc/.docx), kredensial (.env, .pem, .key),
  direktori build (firmware/target/), data mentah besar (data/raw/),
  maupun berkas panduan dosen yang ikut terkemas.
- Pemindaian pola rahasia di berkas arsip dan riwayat commit Git (F.2).
- Pemeriksaan pasangan .gp/.dat/.pdf dan kelengkapan keluaran 5A (F.1 & F.3).
"""

from __future__ import annotations

import argparse
import hashlib
import re
import subprocess
import sys
import zipfile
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
    ".env.contoh",
    ".gitignore",
    "data/kartu_data_D2.md",
    "data/checksums.sha256",
    "src/muat.py",
    "src/praproses.py",
    "src/latih.py",
    "src/evaluasi.py",
    "src/konfigurasi.yaml",
    "tools/ekspor_bobot.py",
    "tools/buat_vektor_acuan.py",
    "tools/penerbit_tiruan.py",
    "tools/bangkit_nilai_5a.py",
    "firmware/Cargo.toml",
    "firmware/Cargo.lock",
    "firmware/partisi.csv",
    "firmware/src/main.rs",
    "firmware/src/model.rs",
    "firmware/src/akuisisi.rs",
    "firmware/src/inferensi.rs",
    "firmware/src/telemetri.rs",
    "firmware/src/ota.rs",
    "firmware/src/jaringan.rs",
    "hasil/manifes_uji.json",
    "hasil/manifes_uji.json.sha256",
    "hasil/metrik_P2.json",
    "hasil/skor_per_lipatan.csv",
    "hasil/matriks_kerancuan.csv",
    "hasil/vektor_acuan.csv",
    "hasil/uji_acuan_papan.csv",
    "hasil/waktu_inferensi.csv",
    "hasil/replay_hasil.csv",
    "hasil/lingkungan.txt",
    "dok/laporan.tex",
    "dok/nilai.tex",
    "dok/referensi.bib",
    "kontrak/kontrak_mqtt_v1.0.md",
    "kontrak/kontrak_ota_v1.0.md",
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
        # Abaikan berkas antara kompilasi LaTeX di dok/
        if rel.parts[0] == "dok" and path.suffix.lower() in {
            ".aux", ".bbl", ".blg", ".log", ".out", ".toc", ".lof", ".lot", ".fls", ".fdb_latexmk"
        }:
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
                temuan.append(f"{p.relative_to(ROOT)} cocok pola {pola.pattern}")

    # Pindai riwayat commit Git terhadap kunci privat nyata (F.2)
    proc = subprocess.run(
        ["git", "log", "-S", "-----BEGIN PRIVATE KEY-----", "--oneline", "--", ".", ":!tools/kemas_arsip.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode == 0 and proc.stdout.strip():
        temuan.append("Ditemukan 'BEGIN PRIVATE KEY' pada riwayat commit Git!")
    return temuan


def cek_kelengkapan() -> tuple[list[str], list[str]]:
    hilang: list[str] = []
    catatan: list[str] = []

    for rel in BERKAS_WAJIB_5A:
        if not (ROOT / rel).exists():
            hilang.append(rel)

    if not (ROOT / "dok" / "laporan.pdf").exists():
        catatan.append("dok/laporan.pdf belum dikompilasi (jalankan pdflatex + bibtex).")

    for nama in ["skor_per_lipatan", "skor_jarak_batch", "waktu_inferensi_cdf", "ota_timeline"]:
        for sub, ext in [("gnuplot", ".gp"), ("dat", ".dat"), ("gbr", ".pdf")]:
            p = ROOT / "dok" / sub / f"{nama}{ext}"
            if not p.exists():
                hilang.append(str(p.relative_to(ROOT)))

    if not list((ROOT / "kontrak").glob("berita_acara_integrasi_*.md")):
        catatan.append("kontrak/berita_acara_integrasi_*.md belum ada (menunggu uji integrasi 5C).")

    return hilang, catatan


def main() -> int:
    parser = argparse.ArgumentParser(description="Periksa daftar periksa F.1-F.3 & kemas arsip penyerahan 5A.")
    parser.add_argument("--milestone", default="8", help="Nomor milestone untuk nama zip (bawaan: 8 -> M8).")
    parser.add_argument("--cek-saja", action="store_true", help="Hanya jalankan audit tanpa membuat berkas zip.")
    args = parser.parse_args()

    berkas = kumpulkan_berkas()
    hilang, catatan = cek_kelengkapan()
    temuan_rahasia = pindai_kredensial(berkas)

    print("=== AUDIT DAFTAR PERIKSA PENYERAHAN (LAMPIRAN F.1-F.3) ===")
    print(f"Total berkas siap kemas : {len(berkas)}")
    if hilang:
        print(f"[GAGAL] Berkas wajib hilang ({len(hilang)}):")
        for h in hilang:
            print(f"  - {h}")
    else:
        print("[OK] Seluruh berkas wajib Kelas 5A (Listing 15.1) lengkap.")

    if temuan_rahasia:
        print(f"[GAGAL KEAMANAN F.2] Ditemukan potensi rahasia ({len(temuan_rahasia)}):")
        for t in temuan_rahasia:
            print(f"  - {t}")
        return 1
    print("[OK] Pemindaian keamanan F.2 bersih (0 kredensial/kunci privat, 0 berkas .doc/.docx).")

    if catatan:
        print("[CATATAN TERBUKA]:")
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

    sha = hashlib.sha256(out_zip.read_bytes()).hexdigest()
    print(f"\n[OK] Arsip dibuat: {out_zip.name} ({out_zip.stat().st_size:,} byte)")
    print(f"     SHA-256     : {sha}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
