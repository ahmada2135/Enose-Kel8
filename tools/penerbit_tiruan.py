#!/usr/bin/env python3
"""
Penerbit Tiruan (Stub Publisher) Kelas 5A — Milestone M2.

Menerbitkan muatan JSON sesuai `kontrak/kontrak_mqtt_v1.0.md` (P2 / Dataset D2,
klasifikasi 6 gas, mode `replay`) dengan penanda wajib `"synthetic": true`
agar Kelas 5C dapat menguji ingestion, validasi skema, deduplikasi, dan dasbor
sebelum papan ESP32-S3 terhubung ke broker.

Kredensial TIDAK ditulis di kode; baca dari variabel lingkungan atau argumen CLI.
Contoh uji tanpa broker:
    python tools/penerbit_tiruan.py --dry-run --jumlah 3
Contoh kirim ke broker:
    python tools/penerbit_tiruan.py --host localhost --port 1883 --tenant kel02 --device-id g02-b01 --jumlah 10
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import random
import sys
import time

SCHEMA_VERSION = "1.0"
FW_VERSION = "0.1.0-stub"
MODEL_ID = "P2-stub"
MODEL_SHA256_STUB = "0" * 64
MAX_PAYLOAD_BYTES = 4096

KELAS_D2 = ["etanol", "etilena", "amonia", "asetaldehida", "aseton", "toluena"]


def utc_now_iso() -> str:
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def buat_medan_bersama(device_id: str, kategori: str, seq: int, uptime_ms: int) -> dict:
    return {
        "schema_version": SCHEMA_VERSION,
        "device_id": device_id,
        "msg_id": f"{device_id}-{kategori}-{seq:09d}",
        "ts": utc_now_iso(),
        "ts_sync": True,
        "uptime_ms": uptime_ms,
        "fw_version": FW_VERSION,
        "mode": "replay",
        "synthetic": True,  # WAJIB true untuk penerbit tiruan (Bagian 1.5)
    }


def buat_muatan_online(device_id: str, seq: int, uptime_ms: int, status: str, alasan: str) -> dict:
    payload = buat_medan_bersama(device_id, "state", seq, uptime_ms)
    payload.update({"status": status, "alasan": alasan, "slot_aktif": "A"})
    return payload


def buat_muatan_inference(device_id: str, seq: int, uptime_ms: int, rng: random.Random) -> dict:
    raw = [rng.uniform(0.01, 0.25) for _ in KELAS_D2]
    idx = rng.randrange(len(KELAS_D2))
    raw[idx] += rng.uniform(0.6, 1.5)
    total = sum(raw)
    skor = [round(v / total, 4) for v in raw]
    # Sesuaikan elemen terbesar agar jumlah = 1.0000
    selisih = round(1.0 - sum(skor), 4)
    skor[idx] = round(skor[idx] + selisih, 4)

    payload = buat_medan_bersama(device_id, "inf", seq, uptime_ms)
    payload.update(
        {
            "model_id": MODEL_ID,
            "model_sha256": MODEL_SHA256_STUB,
            "tugas": "klasifikasi",
            "label": KELAS_D2[idx],
            "label_idx": idx,
            "skor": skor,
            "nilai": None,
            "nilai_satuan": None,
            "latensi_inferensi_us": rng.randint(350, 950),
            "sumber_cuplikan": f"D2:batch08:baris{seq:05d}",
        }
    )
    return payload


def buat_muatan_health(device_id: str, seq: int, uptime_ms: int) -> dict:
    payload = buat_medan_bersama(device_id, "hlth", seq, uptime_ms)
    payload.update(
        {
            "heap_bebas_byte": 245760,
            "rssi_dbm": -58,
            "reconnect_count": 0,
            "publish_gagal_count": 0,
            "reset_reason": "power_on",
            "slot_aktif": "A",
        }
    )
    return payload


def buat_muatan_alarm(device_id: str, seq: int, uptime_ms: int, skor_maks: float) -> dict:
    payload = buat_medan_bersama(device_id, "alrm", seq, uptime_ms)
    payload.update(
        {
            "jenis": "keyakinan_rendah",
            "tingkat": "peringatan",
            "nilai_pemicu": skor_maks,
            "ambang": 0.50,
            "pesan": "Skor keyakinan inferensi di bawah ambang (data sintetis stub)",
        }
    )
    return payload


def buat_muatan_ota_idle(device_id: str, seq: int, uptime_ms: int) -> dict:
    payload = buat_medan_bersama(device_id, "ota", seq, uptime_ms)
    payload.update(
        {
            "campaign_id": None,
            "state": "IDLE",
            "state_sebelumnya": None,
            "alasan": None,
            "chunk_diterima": 0,
            "chunk_total": 0,
            "fw_version_berjalan": FW_VERSION,
            "fw_version_sasaran": None,
            "slot_aktif": "A",
            "slot_sasaran": "B",
        }
    )
    return payload


def validasi_muatan_lokal(topik: str, payload: dict, device_id: str) -> bytes:
    raw = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    assert len(raw) <= MAX_PAYLOAD_BYTES, f"Muatan {topik} melebihi {MAX_PAYLOAD_BYTES} byte"
    assert payload.get("schema_version") == SCHEMA_VERSION
    assert payload.get("device_id") == device_id
    assert payload.get("synthetic") is True, "Penerbit tiruan WAJIB synthetic=True"
    assert f"/{device_id}/" in topik
    return raw


def main() -> int:
    parser = argparse.ArgumentParser(description="Penerbit tiruan MQTT v1.0 (Kelas 5A, Kelompok 2, P2/D2).")
    parser.add_argument("--host", default=os.getenv("MQTT_BROKER_HOST", "localhost"))
    parser.add_argument("--port", type=int, default=int(os.getenv("MQTT_BROKER_PORT", "1883")))
    parser.add_argument("--tenant", default=os.getenv("MQTT_TENANT", "kel02"))
    parser.add_argument("--device-id", default=os.getenv("MQTT_DEVICE_ID", "g02-b01"))
    parser.add_argument("--username", default=os.getenv("MQTT_USERNAME", ""))
    parser.add_argument("--password", default=os.getenv("MQTT_PASSWORD", ""))
    parser.add_argument("--jumlah", type=int, default=5, help="Jumlah pesan inference yang diterbitkan.")
    parser.add_argument("--interval", type=float, default=1.0, help="Jeda antar pesan (detik), min 1.0 sesuai kontrak.")
    parser.add_argument("--seed", type=int, default=20262027)
    parser.add_argument("--tls", action="store_true", help="Aktifkan TLS (otomatis aktif pada port 8883, mis. HiveMQ Cloud).")
    parser.add_argument("--dry-run", action="store_true", help="Cetak & validasi muatan tanpa koneksi broker.")
    args = parser.parse_args()

    if args.interval < 1.0 and not args.dry_run:
        print("PERINGATAN: Laju telemetry/inference dibatasi maks 1/detik di kontrak; interval dinaikkan ke 1.0s.")
        args.interval = 1.0

    prefix = f"iot5/{args.tenant}/{args.device_id}"
    rng = random.Random(args.seed)
    t0 = time.monotonic()

    def uptime() -> int:
        return int((time.monotonic() - t0) * 1000) + 1000

    if args.dry_run:
        pesan_uji = [
            (f"{prefix}/state/online", 1, True, buat_muatan_online(args.device_id, 1, uptime(), "online", "boot")),
            (f"{prefix}/ota/status", 1, False, buat_muatan_ota_idle(args.device_id, 1, uptime())),
            (f"{prefix}/telemetry/health", 1, False, buat_muatan_health(args.device_id, 1, uptime())),
        ]
        for i in range(1, args.jumlah + 1):
            inf = buat_muatan_inference(args.device_id, i, uptime(), rng)
            pesan_uji.append((f"{prefix}/telemetry/inference", 1, False, inf))
        pesan_uji.append((f"{prefix}/event/alarm", 1, False, buat_muatan_alarm(args.device_id, 1, uptime(), 0.42)))
        pesan_uji.append((f"{prefix}/state/online", 1, True, buat_muatan_online(args.device_id, 2, uptime(), "offline", "shutdown")))

        for topik, qos, retained, payload in pesan_uji:
            raw = validasi_muatan_lokal(topik, payload, args.device_id)
            print(f"[DRY-RUN OK] {topik} (QoS={qos}, retained={retained}, {len(raw)} B)")
            print(f"  {raw.decode('utf-8')}")
        print(f"\nTotal {len(pesan_uji)} muatan sintetis lulus validasi kontrak v{SCHEMA_VERSION}.")
        return 0

    try:
        import paho.mqtt.client as mqtt  # type: ignore
    except ImportError:
        print("GALAT: paho-mqtt belum terpasang. Pasang dengan: pip install paho-mqtt", file=sys.stderr)
        return 1

    client = mqtt.Client(mqtt.CallbackAPIVersion.VERSION2, client_id=f"{args.device_id}-stub")
    if args.tls or args.port == 8883:
        import ssl
        client.tls_set(tls_version=ssl.PROTOCOL_TLS_CLIENT)
    if args.username:
        client.username_pw_set(args.username, args.password)

    lwt_topic = f"{prefix}/state/online"
    lwt_payload = validasi_muatan_lokal(
        lwt_topic, buat_muatan_online(args.device_id, 0, 0, "offline", "will"), args.device_id
    )
    client.will_set(lwt_topic, payload=lwt_payload, qos=1, retain=True)

    print(f"Menyambung ke broker {args.host}:{args.port} sebagai {args.device_id} ...")
    client.connect(args.host, args.port, keepalive=30)
    client.loop_start()

    try:
        pub = lambda sub, pl, qos=1, ret=False: client.publish(
            f"{prefix}/{sub}",
            validasi_muatan_lokal(f"{prefix}/{sub}", pl, args.device_id),
            qos=qos,
            retain=ret,
        ).wait_for_publish()

        pub("state/online", buat_muatan_online(args.device_id, 1, uptime(), "online", "boot"), qos=1, ret=True)
        pub("ota/status", buat_muatan_ota_idle(args.device_id, 1, uptime()), qos=1, ret=False)
        pub("telemetry/health", buat_muatan_health(args.device_id, 1, uptime()), qos=1, ret=False)

        for i in range(1, args.jumlah + 1):
            inf = buat_muatan_inference(args.device_id, i, uptime(), rng)
            pub("telemetry/inference", inf, qos=1, ret=False)
            print(f"[TERBIT {i}/{args.jumlah}] label={inf['label']} skor_maks={max(inf['skor']):.4f} msg_id={inf['msg_id']}")
            if max(inf["skor"]) < 0.50:
                pub("event/alarm", buat_muatan_alarm(args.device_id, i, uptime(), max(inf["skor"])), qos=1, ret=False)
            if i < args.jumlah:
                time.sleep(args.interval)

        pub("state/online", buat_muatan_online(args.device_id, 2, uptime(), "offline", "shutdown"), qos=1, ret=True)
    finally:
        client.loop_stop()
        client.disconnect()
    print("Selesai menerbitkan muatan tiruan (synthetic=true).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
