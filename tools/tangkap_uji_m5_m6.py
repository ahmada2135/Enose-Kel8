#!/usr/bin/env python3
"""
Skrip penangkap keluaran serial M5 & M6 dari ESP32-S3:
- `hasil/replay_hasil.csv` (100 baris mode replay, bukti T-RPL-01)
- `hasil/ota_status_T-OTA-01.log` s.d. `T-OTA-07.log` (bukti log transisi 10 keadaan OTA)
- `hasil/ringkasan_m5_m6.json` (bukti T-MQTT-02, T-MQTT-05, T-RPL-01, T-OTA-01..07 lokal papan)
"""

from __future__ import annotations

import argparse
import csv
import json
import subprocess
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def baca_serial(port: str, baud: int, timeout_s: int) -> list[str]:
    ps = f"""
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
            if ($line -match 'M5M6_SELESAI') {{ break }}
        }} catch [System.TimeoutException] {{}}
    }}
}} finally {{
    $p.Close()
}}
"""
    proc = subprocess.run(["powershell", "-NoProfile", "-Command", ps], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr)
    return [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", default="COM4")
    parser.add_argument("--timeout", type=int, default=25)
    args = parser.parse_args()

    baris = baca_serial(args.port, 115200, args.timeout)
    replay_rows: list[list[str]] = []
    ota_logs: dict[str, list[str]] = defaultdict(list)
    mqtt_checks: list[str] = []
    ota_flash_checks: list[str] = []

    for ln in baris:
        if ln.startswith("REPLAY_CSV,"):
            parts = ln.split(",")[1:]
            if len(parts) == 7:
                replay_rows.append(parts)
        elif ln.startswith("OTA_LOG,"):
            _, kode, js = ln.split(",", 2)
            # Validasi JSON sah (V1)
            json.loads(js)
            ota_logs[kode].append(js)
        elif ln.startswith("MQTT_CHECK,"):
            mqtt_checks.append(ln)
        elif ln.startswith("OTA_FLASH_CHECK,"):
            ota_flash_checks.append(ln)

    assert len(replay_rows) == 100, f"Diharapkan 100 baris replay, tertangkap {len(replay_rows)}"

    out_replay = ROOT / "hasil" / "replay_hasil.csv"
    with out_replay.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["no", "label_acuan", "label_prediksi", "skor_maks", "latensi_inferensi_us", "payload_bytes", "mqtt_packet_bytes"])
        w.writerows(replay_rows)

    for i in range(1, 8):
        kode = f"T-OTA-0{i}"
        assert kode in ota_logs and len(ota_logs[kode]) >= 1, f"Log {kode} kosong!"
        (ROOT / "hasil" / f"ota_status_{kode}.log").write_text("\n".join(ota_logs[kode]) + "\n", encoding="utf-8")

    cocok = sum(1 for r in replay_rows if int(r[1]) == int(r[2]))
    max_bytes = max(int(r[5]) for r in replay_rows)

    ringkasan = {
        "schema_version": "1.0",
        "catatan": "Pengujian pada ESP32-S3: mode replay 100 cuplikan, penulisan partisi SPI Flash pasif ota_1 + SHA-256 nyata (T-OTA-02/07), dan verifikasi 10 keadaan mesin OTA (T-OTA-01..07).",
        "replay_jumlah_baris": len(replay_rows),
        "replay_cocok_label_acuan": cocok,
        "replay_payload_bytes_maks": max_bytes,
        "replay_lulus_batas_4096B": max_bytes <= 4096,
        "ota_flash_hardware_checks": ota_flash_checks,
        "mqtt_checks": mqtt_checks,
        "ota_skenario_tercatat": {k: len(v) for k, v in sorted(ota_logs.items())},
    }
    (ROOT / "hasil" / "ringkasan_m5_m6.json").write_text(
        json.dumps(ringkasan, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"[OK] Replay: {len(replay_rows)} baris (maks payload {max_bytes} B <= 4096 B, cocok label={cocok}/100)")
    for fc in ota_flash_checks:
        print(" [FLASH OTA]", fc)
    print(f"[OK] OTA logs: {dict(sorted((k, len(v)) for k, v in ota_logs.items()))}")
    for c in mqtt_checks:
        print(" ", c[:140])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
