#!/usr/bin/env python3
"""
Pembangkit otomatis `dok/nilai.tex`, tabel LaTeX wajib (Tabel 5.2), dan
`dok/dat/ota_timeline.dat` langsung dari berkas keluaran pengujian di `hasil/`.

Menghasilkan:
- `dok/nilai.tex` (makro angka kinerja tanpa pengetikan manual)
- `dok/tabel_per_lipatan.tex` (5 lipatan CV luar B3-B7: LogReg vs MLP)
- `dok/tabel_per_kelas.tex` (presisi, recall, F1, dukungan per kelas pada B8-B10)
- `dok/tabel_matriks_kerancuan.tex` (matriks kerancuan 6x6 penuh pada B8-B10)
- `dok/dat/ota_timeline.dat` (data diagram waktu transisi T-OTA-01..07 untuk gnuplot)
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOK = ROOT / "dok"


def kode_warna_ota(state: str) -> int:
    if state in {"IDLE", "OFFERED", "DOWNLOADING"}:
        return 1
    if state in {"VERIFYING", "READY_TO_BOOT", "REBOOTING"}:
        return 2
    if state == "SELF_TEST":
        return 3
    if state == "CONFIRMED":
        return 4
    if state == "FAILED":
        return 5
    return 6  # ROLLED_BACK


def bangkit_ota_timeline_dat() -> None:
    lines = ["# indeks_skenario langkah_mulai langkah_selesai kode_keadaan state"]
    for idx in range(7):
        kode = f"T-OTA-0{idx+1}"
        log_path = ROOT / "hasil" / f"ota_status_{kode}.log"
        if not log_path.exists():
            continue
        entries = [json.loads(ln) for ln in log_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
        for step, ent in enumerate(entries):
            st = ent["state"]
            lines.append(f"{idx} {step} {step + 0.92:.2f} {kode_warna_ota(st)} {st}")
    out = DOK / "dat" / "ota_timeline.dat"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


def bangkit_tabel_latex(met: dict) -> None:
    # 1. Tabel per lipatan (B3..B7)
    t1 = [
        "% DIBANGKITKAN OTOMATIS OLEH tools/bangkit_nilai_5a.py -- JANGAN DIEDIT MANUAL.",
        "\\begin{table}[htbp]",
        "\\centering",
        "\\small",
        "\\caption{Skor validasi silang bersarang arah maju per lipatan luar (B3--B7). Catatan: kelas \\texttt{toluena} absen (0 sampel) pada B3--B5 sehingga Macro-F1 dihitung atas 5 kelas yang hadir. Sumber: \\texttt{hasil/skor\\_per\\_lipatan.csv}.}",
        "\\label{tbl:perlipatan}",
        "\\begin{tabular}{@{}ccccccc@{}}",
        "\\toprule",
        "\\textbf{Lipatan} & \\textbf{Batch Uji} & \\textbf{Bulan} & \\textbf{LogReg F1} & \\textbf{LogReg BalAcc} & \\textbf{MLP F1} & \\textbf{MLP BalAcc} \\\\",
        "\\midrule",
    ]
    for r in met["nested_cv_luar_B3_B7"]["per_lipatan"]:
        t1.append(
            f"{r['lipatan']} & B{r['batch_uji']} & {r['bulan_uji']} & "
            f"{r['logreg_macro_f1']:.4f} & {r['logreg_balanced_acc']:.4f} & "
            f"{r['mlp_macro_f1']:.4f} & {r['mlp_balanced_acc']:.4f} \\\\"
        )
    cv = met["nested_cv_luar_B3_B7"]
    t1 += [
        "\\midrule",
        "\\multicolumn{3}{@{}l}{\\textbf{Rerata $\\pm$ SD}} & "
        f"{cv['logreg_macro_f1_rerata']:.4f} $\\pm$ {cv['logreg_macro_f1_sd']:.4f} & "
        f"{cv['logreg_balanced_acc_rerata']:.4f} & "
        f"{cv['mlp_macro_f1_rerata']:.4f} $\\pm$ {cv['mlp_macro_f1_sd']:.4f} & "
        f"{cv['mlp_balanced_acc_rerata']:.4f} \\\\",
        "\\bottomrule",
        "\\end{tabular}",
        "\\end{table}",
    ]
    (DOK / "tabel_per_lipatan.tex").write_text("\n".join(t1) + "\n", encoding="utf-8")

    # 2. Tabel presisi & recall per kelas (model utama LogReg pada B8..B10)
    gab = met["uji_beku_B8_B10_gabungan"]["logreg"]
    t2 = [
        "% DIBANGKITKAN OTOMATIS OLEH tools/bangkit_nilai_5a.py -- JANGAN DIEDIT MANUAL.",
        "\\begin{table}[htbp]",
        "\\centering",
        "\\caption{Presisi, \\textit{recall}, dan F1 per kelas model utama (Regresi Logistik) pada himpunan uji beku B8--B10 ($n=4.364$). Sumber: \\texttt{hasil/metrik\\_P2.json}.}",
        "\\label{tbl:perkelas}",
        "\\begin{tabular}{@{}lcccc@{}}",
        "\\toprule",
        "\\textbf{Kelas Gas} & \\textbf{Presisi} & \\textbf{Recall} & \\textbf{F1} & \\textbf{Dukungan} \\\\",
        "\\midrule",
    ]
    for nama, d in gab["per_kelas"].items():
        t2.append(f"{nama.capitalize()} & {d['presisi']:.4f} & {d['recall']:.4f} & {d['f1']:.4f} & {d['dukungan']} \\\\")
    t2 += [
        "\\midrule",
        f"\\textbf{{Macro / Total}} & --- & {gab['balanced_accuracy']:.4f} & {gab['macro_f1']:.4f} & {gab['jumlah_sampel']} \\\\",
        "\\bottomrule",
        "\\end{tabular}",
        "\\end{table}",
    ]
    (DOK / "tabel_per_kelas.tex").write_text("\n".join(t2) + "\n", encoding="utf-8")

    # 3. Tabel matriks kerancuan 6x6 penuh
    nama_kelas = list(gab["per_kelas"].keys())
    cm = gab["matriks_kerancuan"]
    singkat = ["Etan.", "Etil.", "Amon.", "Asetal.", "Aseton", "Tol."]
    t3 = [
        "% DIBANGKITKAN OTOMATIS OLEH tools/bangkit_nilai_5a.py -- JANGAN DIEDIT MANUAL.",
        "\\begin{table}[htbp]",
        "\\centering",
        "\\caption{Matriks kerancuan penuh 6$\\times$6 model utama (Regresi Logistik) pada himpunan uji beku B8--B10. Baris = label aktual, kolom = label prediksi. Sumber: \\texttt{hasil/matriks\\_kerancuan.csv}.}",
        "\\label{tbl:kerancuan}",
        "\\begin{tabular}{@{}lrrrrrr@{}}",
        "\\toprule",
        "\\textbf{Aktual $\\backslash$ Prediksi} & " + " & ".join(f"\\textbf{{{s}}}" for s in singkat) + " \\\\",
        "\\midrule",
    ]
    for nama, baris in zip(nama_kelas, cm):
        t3.append(f"{nama.capitalize()} & " + " & ".join(str(v) for v in baris) + " \\\\")
    t3 += [
        "\\bottomrule",
        "\\end{tabular}",
        "\\end{table}",
    ]
    (DOK / "tabel_matriks_kerancuan.tex").write_text("\n".join(t3) + "\n", encoding="utf-8")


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
        "% Sumber: hasil/metrik_P2.json, hasil/kuantisasi_simulasi.json, hasil/ringkasan_m4.json, hasil/ringkasan_m5_m6.json",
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
    (DOK / "nilai.tex").write_text("\n".join(lines) + "\n", encoding="utf-8")
    bangkit_tabel_latex(met)
    bangkit_ota_timeline_dat()
    print("Berhasil membangkitkan: dok/nilai.tex, tabel_per_lipatan.tex, tabel_per_kelas.tex, tabel_matriks_kerancuan.tex, dat/ota_timeline.dat")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
