#!/usr/bin/env python3
"""
Uji unit verifikasi fail-closed SHA-256 pada `src/muat.py` (Phase 1A / T-DAT-01):
1. Checksum valid -> lulus.
2. Checksum salah -> ValueError.
3. Berkas checksum hilang -> FileNotFoundError.
4. Entri dataset tidak ditemukan di berkas checksum -> ValueError.
"""

from __future__ import annotations

import hashlib
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from src.muat import DEFAULT_CHECKSUM, DEFAULT_ZIP, verifikasi_sha256_arsip


def main() -> int:
    # 1. Checksum valid pada dataset D2 nyata
    sha_nyata = verifikasi_sha256_arsip(DEFAULT_ZIP, DEFAULT_CHECKSUM)
    assert len(sha_nyata) == 64

    with tempfile.TemporaryDirectory() as tmp:
        td = Path(tmp)
        dummy = td / "dummy.zip"
        dummy.write_bytes(b"uji-integritas-d2-kel08")
        sha_dummy = hashlib.sha256(dummy.read_bytes()).hexdigest()

        # 1b. Checksum valid pada berkas uji
        cs_ok = td / "ok.sha256"
        cs_ok.write_text(f"{sha_dummy}  dummy.zip\n", encoding="utf-8")
        assert verifikasi_sha256_arsip(dummy, cs_ok) == sha_dummy

        # 2. Checksum salah -> wajib gagal ValueError
        cs_bad = td / "bad.sha256"
        cs_bad.write_text(f"{'0' * 64}  dummy.zip\n", encoding="utf-8")
        try:
            verifikasi_sha256_arsip(dummy, cs_bad)
            raise AssertionError("Checksum salah seharusnya ditolak!")
        except ValueError:
            pass

        # 3. Berkas checksum hilang -> wajib gagal FileNotFoundError
        try:
            verifikasi_sha256_arsip(dummy, td / "tidak_ada.sha256")
            raise AssertionError("Berkas checksum hilang seharusnya ditolak!")
        except FileNotFoundError:
            pass

        # 4. Entri dataset tidak ditemukan -> wajib gagal ValueError
        cs_other = td / "other.sha256"
        cs_other.write_text(f"{sha_dummy}  berkas_lain.zip\n", encoding="utf-8")
        try:
            verifikasi_sha256_arsip(dummy, cs_other)
            raise AssertionError("Entri tidak ditemukan seharusnya ditolak!")
        except ValueError:
            pass

    print("[OK] Seluruh 4 uji fail-closed checksum (valid, salah, berkas hilang, entri hilang) LULUS.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
