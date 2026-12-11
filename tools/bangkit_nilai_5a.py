#!/usr/bin/env python3
"""
Pembangkit otomatis `dok/nilai.tex` dari berkas keluaran JSON (`hasil/*.json`).
Seluruh angka kinerja pada `dok/laporan.tex` berasal dari `dok/nilai.tex`,
sehingga tidak ada angka yang diketik manual di sumber LaTeX (Bagian 2.2 & 12.4).
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_TEX = ROOT / "dok" / "nilai.tex"


def main() -> int:
    met = json.loads((ROOT / "hasil" / "metrik_P2.json").read_text(encoding="utf-8"))
    kuant = json.loads((ROOT / "hasil" / "kuantisasi_simulasi.json").read_text(encoding="utf-8"))
    m4 = json.loads((ROOT / "hasil" / "ringkasan_m4.json").read_text(encoding="utf-8"))
    m56 = json.loads((ROOT / "hasil" / "ringkasan_m5_m6.json").read_text(encoding="utf-8"))
    man = json.loads((ROOT / "hasil" / "manifes_uji.json").read_text(encoding="utf-8"))
    man_sha = (ROOT / "hasil" / "manifes_uji.json.sha256").read_text(encoding="utf-8").strip().split()[0]

    cv = met["nested_cv_luar_B3_B7"]
    b8, b9, b10 = met["uji_beku_B8_B10_per_jarak"]
    q8 = kuant["percobaan_gerbang_G3"]["int8"]
    q16 = kuant["percobaan_gerbang_G3"]["i16_fixed_point"]
    ac = m4["uji_vektor_acuan"]
    wt = m4["waktu_inferensi"]

    lines = [
        "% DIBANGKITKAN OTOMATIS OLEH tools/bangkit_nilai_5a.py -- JANGAN DIEDIT MANUAL.",
        f"% Sumber: hasil/metrik_P2.json, hasil/kuantisasi_simulasi.json, hasil/ringkasan_m4.json, hasil/ringkasan_m5_m6.json",
        f"\\newcommand{{\\jumlahBarisTotal}}{{{man['jumlah_baris_total']:,}}}".replace(",", "."),
        f"\\newcommand{{\\jumlahBarisLatih}}{{{man['jumlah_baris_latih']:,}}}".replace(",", "."),
        f"\\newcommand{{\\jumlahBarisUji}}{{{man['jumlah_baris_uji']:,}}}".replace(",", "."),
        f"\\newcommand{{\\shaManifesPendek}}{{{man_sha[:16]}}}",
        f"\\newcommand{{\\cvLogregF}}{{{cv['logreg_macro_f1_rerata']:.4f}}}",
        f"\\newcommand{{\\cvLogregSd}}{{{cv['logreg_macro_f1_sd']:.4f}}}",
        f"\\newcommand{{\\cvLogregBal}}{{{cv['logreg_balanced_acc_rerata']:.4f}}}",
        f"\\newcommand{{\\cvMlpF}}{{{cv['mlp_macro_f1_rerata']:.4f}}}",
        f"\\newcommand{{\\cvMlpSd}}{{{cv['mlp_macro_f1_sd']:.4f}}}",
        f"\\newcommand{{\\cvMlpBal}}{{{cv['mlp_balanced_acc_rerata']:.4f}}}",
        f"\\newcommand{{\\ujiBdelapanLogregF}}{{{b8['logreg']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiBsembilanLogregF}}{{{b9['logreg']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiBsepuluhLogregF}}{{{b10['logreg']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiBdelapanMlpF}}{{{b8['mlp']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiBsembilanMlpF}}{{{b9['mlp']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiBsepuluhMlpF}}{{{b10['mlp']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiGabLogregF}}{{{met['uji_beku_B8_B10_gabungan']['logreg']['macro_f1']:.4f}}}",
        f"\\newcommand{{\\ujiGabLogregBal}}{{{met['uji_beku_B8_B10_gabungan']['logreg']['balanced_accuracy']:.4f}}}",
        f"\\newcommand{{\\qDelapanSelisihMaks}}{{{q8['selisih_skor_maks']:.6f}}}",
        f"\\newcommand{{\\qDelapanBedaLabel}}{{{q8['beda_label_dari_4364']}}}",
        f"\\newcommand{{\\qEnambelasSelisihMaks}}{{{q16['selisih_skor_maks']:.6f}}}",
        f"\\newcommand{{\\qEnambelasBedaLabel}}{{{q16['beda_label_dari_4364']}}}",
        f"\\newcommand{{\\ukuranBobotByte}}{{{kuant['ukuran_bobot_byte']}}}",
        f"\\newcommand{{\\penyanggaKerjaByte}}{{{kuant['penyangga_kerja_byte']}}}",
        f"\\newcommand{{\\papanSelisihMaks}}{{{ac['selisih_skor_maks_papan_vs_py_f32']:.7f}}}",
        f"\\newcommand{{\\papanBedaLabel}}{{{ac['jumlah_beda_label_vs_py_f32']}}}",
        f"\\newcommand{{\\latensiMedianUs}}{{{wt['median_us']:.1f}}}",
        f"\\newcommand{{\\latensiPsembilanlimaUs}}{{{wt['p95_us']:.1f}}}",
        f"\\newcommand{{\\latensiMaksUs}}{{{wt['maks_us']:.1f}}}",
        f"\\newcommand{{\\latensiPsembilanlimaMs}}{{{wt['p95_ms']:.3f}}}",
        f"\\newcommand{{\\replayJumlahBaris}}{{{m56['replay_jumlah_baris']}}}",
        f"\\newcommand{{\\replayPayloadMaksB}}{{{m56['replay_payload_bytes_maks']}}}",
    ]
    OUT_TEX.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Ditulis: {OUT_TEX.relative_to(ROOT)} ({len(lines)-2} makro nilai)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
