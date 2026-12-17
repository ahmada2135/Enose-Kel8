#![no_std]
#![no_main]

extern crate alloc;

use core::fmt::Write as _;
use core::hint::black_box;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::rng::Rng;
use esp_hal::time::Instant;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;
use esp_storage::FlashStorage;
use heapless::String;

mod akuisisi;
mod inferensi;
mod jaringan;
mod model;
mod ota;
mod telemetri;
mod vektor_acuan;

esp_bootloader_esp_idf::esp_app_desc!();

fn cetak_ota(kode: &str, klien: &ota::KlienOta, boot_id: u32, seq: &mut u32, uptime_ms: u64, camp: &str) {
    *seq = seq.wrapping_add(1);
    if let Some(js) = klien.format_status_json(jaringan::MQTT_DEVICE_ID, boot_id, *seq, uptime_ms, camp) {
        println!("OTA_LOG,{},{}", kode, js);
    }
}

fn jalankan_uji_replay_dan_mqtt(delay: &Delay, t_boot: Instant, boot_id: u32) {
    let mut topik_online: String<96> = String::new();
    let _ = write!(
        &mut topik_online,
        "iot5/{}/{}/state/online",
        jaringan::MQTT_TENANT,
        jaringan::MQTT_DEVICE_ID
    );
    let lwt_json = telemetri::buat_muatan_online(
        jaringan::MQTT_DEVICE_ID,
        boot_id,
        0,
        0,
        "1970-01-01T00:00:00Z",
        false,
        "offline",
        "will",
        "A",
    )
    .unwrap();
    let pkt_conn = jaringan::buat_paket_connect_lwt(
        jaringan::MQTT_DEVICE_ID,
        &topik_online,
        lwt_json.as_bytes(),
        30,
    )
    .unwrap();
    println!("MQTT_CHECK,connect_lwt_bytes={},lwt_json={}", pkt_conn.len(), lwt_json);

    let mut limiter = telemetri::PembatasLaju::baru(1000);
    let mut lolos_laju = 0_u32;
    for t_sim in [0_u64, 200, 500, 1000, 1400, 2000] {
        if limiter.boleh_terbit(t_sim) {
            lolos_laju += 1;
        }
    }
    println!(
        "MQTT_CHECK,rate_limit_lolos={},rate_limit_ditahan={}",
        lolos_laju,
        limiter.jumlah_ditahan()
    );

    let mut topik_inf: String<96> = String::new();
    let _ = write!(
        &mut topik_inf,
        "iot5/{}/{}/telemetry/inference",
        jaringan::MQTT_TENANT,
        jaringan::MQTT_DEVICE_ID
    );
    let mut sumber = akuisisi::SumberReplay::baru();
    let mut contoh_dicetak = false;
    while let Some((no, label_asli, fitur)) = sumber.berikutnya() {
        let t0 = Instant::now();
        let hasil = inferensi::jalankan_inferensi(black_box(fitur));
        let dt_us = t0.elapsed().as_micros();
        let up_ms = t_boot.elapsed().as_millis();

        let mut src_id: String<32> = String::new();
        let _ = write!(&mut src_id, "D2:replay:{:03}", no);
        let payload = telemetri::buat_muatan_inference(
            jaringan::MQTT_DEVICE_ID,
            boot_id,
            (no as u32) + 1,
            up_ms,
            "1970-01-01T00:00:00Z",
            false,
            &hasil,
            dt_us,
            &src_id,
        )
        .unwrap();
        let pkt_pub =
            jaringan::buat_paket_publish(&topik_inf, payload.as_bytes(), 1, false, (no as u16) + 1)
                .unwrap();

        if !contoh_dicetak {
            println!("MQTT_CHECK,sample_inf_json={}", payload);
            contoh_dicetak = true;
        }
        println!(
            "REPLAY_CSV,{},{},{},{:.6},{},{},{}",
            no,
            label_asli,
            hasil.label_idx,
            hasil.skor[hasil.label_idx],
            dt_us,
            payload.len(),
            pkt_pub.len()
        );
        delay.delay_millis(5);
    }
}

fn jalankan_uji_ota(delay: &Delay, t_boot: Instant, boot_id: u32) {
    let mut seq: u32 = 0;

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t01",
            fw_version: "0.2.0",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 4096,
            chunk_size_byte: 2048,
            chunk_count: 2,
            fw_sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.terima_manifes(&m);
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        let _ = k.terima_potongan(0);
        let _ = k.terima_potongan(1);
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.verifikasi_hash(true);
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.mulai_reboot();
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.masuk_self_test();
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        let inf_ok = ota::KlienOta::uji_mandiri_inferensi();
        k.selesaikan_self_test(true, inf_ok, true);
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.kembali_idle(Some("kampanye_selesai"));
        cetak_ota("T-OTA-01", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t02",
            fw_version: "0.2.0",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 2048,
            chunk_size_byte: 2048,
            chunk_count: 1,
            fw_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        let _ = k.terima_potongan(0);
        cetak_ota("T-OTA-02", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.verifikasi_hash(false);
        cetak_ota("T-OTA-02", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.kembali_idle(Some("kampanye_dibatalkan"));
        cetak_ota("T-OTA-02", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t03",
            fw_version: "0.2.0",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 6144,
            chunk_size_byte: 2048,
            chunk_count: 3,
            fw_sha256: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        let _ = k.terima_potongan(0);
        cetak_ota("T-OTA-03", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.timeout_unduhan();
        cetak_ota("T-OTA-03", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.kembali_idle(Some("kampanye_dibatalkan"));
        cetak_ota("T-OTA-03", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t04",
            fw_version: "0.2.0-failtest",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 2048,
            chunk_size_byte: 2048,
            chunk_count: 1,
            fw_sha256: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        let _ = k.terima_potongan(0);
        k.verifikasi_hash(true);
        k.mulai_reboot();
        k.masuk_self_test();
        cetak_ota("T-OTA-04", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.selesaikan_self_test(true, false, true);
        cetak_ota("T-OTA-04", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.kembali_idle(Some("kampanye_dibatalkan"));
        cetak_ota("T-OTA-04", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t05",
            fw_version: "0.2.0-bootfail",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 2048,
            chunk_size_byte: 2048,
            chunk_count: 1,
            fw_sha256: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        let _ = k.terima_potongan(0);
        k.verifikasi_hash(true);
        k.mulai_reboot();
        cetak_ota("T-OTA-05", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.picu_rollback_watchdog();
        cetak_ota("T-OTA-05", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.kembali_idle(Some("kampanye_dibatalkan"));
        cetak_ota("T-OTA-05", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.2.0", 2);
        let m = ota::ManifesOta {
            campaign_id: "ota-t06",
            fw_version: "0.1.0",
            fw_version_code: 1,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 2048,
            chunk_size_byte: 2048,
            chunk_count: 1,
            fw_sha256: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        cetak_ota("T-OTA-06", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }

    {
        let mut k = ota::KlienOta::baru("0.1.0", 1);
        let m = ota::ManifesOta {
            campaign_id: "ota-t07",
            fw_version: "0.2.0",
            fw_version_code: 2,
            min_fw_version_code: 1,
            allow_downgrade: false,
            fw_size_byte: 6144,
            chunk_size_byte: 2048,
            chunk_count: 3,
            fw_sha256: "1111111111111111111111111111111111111111111111111111111111111111",
            timeout_unduh_s: 120,
            timeout_self_test_s: 30,
        };
        k.terima_manifes(&m);
        for s in [2_u32, 0, 2, 1, 0] {
            let _ = k.terima_potongan(s);
        }
        cetak_ota("T-OTA-07", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        k.verifikasi_hash(true);
        cetak_ota("T-OTA-07", &k, boot_id, &mut seq, t_boot.elapsed().as_millis(), m.campaign_id);
        delay.delay_millis(10);
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Alokasi heap 72 KiB untuk driver Wi-Fi esp-radio + Embassy
    esp_alloc::heap_allocator!(size: 72 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut flash = FlashStorage::new(peripherals.FLASH).multicore_auto_park();
    let delay = Delay::new();
    let t_boot = Instant::now();
    let boot_id: u32 = Rng::new().random();

    Timer::after(Duration::from_secs(2)).await;
    println!(
        "M5M6_MULAI,fw={},device={},boot_id={:08x},heap_free={}",
        telemetri::FW_VERSION,
        jaringan::MQTT_DEVICE_ID,
        boot_id,
        esp_alloc::HEAP.free()
    );

    if !ota::KlienOta::cek_pending_verify_flash(&mut flash) {
        match ota::KlienOta::uji_flash_partisi_nyata(&mut flash) {
            Ok(h) => {
                println!(
                    "OTA_FLASH_CHECK,status=OK,slot_aktif={},slot_pasif={},ukuran_slot_pasif={},t_ota_07_idempoten_sha256_cocok={},t_ota_02_hash_salah_ditolak={},sha256_prefix={:02x}{:02x}{:02x}{:02x}",
                    h.slot_aktif,
                    h.slot_pasif,
                    h.ukuran_slot_pasif,
                    h.hash_flash_cocok,
                    h.hash_salah_ditolak,
                    h.sha256_prefix[0],
                    h.sha256_prefix[1],
                    h.sha256_prefix[2],
                    h.sha256_prefix[3]
                );
            }
            Err(e) => println!("OTA_FLASH_CHECK,status=ERR,alasan={}", e),
        }
    } else {
        println!("OTA_FLASH_CHECK,status=SKIP_PENDING_VERIFY");
    }

    jalankan_uji_replay_dan_mqtt(&delay, t_boot, boot_id);
    jalankan_uji_ota(&delay, t_boot, boot_id);
    println!("M5M6_SELESAI");

    // Jika WIFI_SSID & MQTT_BROKER_HOST telah diisi di .env saat build,
    // langsung jalankan klien Wi-Fi + TCP/TLS 1.3 + MQTT 3.1.1 + OTA nyata!
    if let (Some(ssid), Some(broker_host)) = (jaringan::WIFI_SSID, jaringan::MQTT_BROKER_HOST) {
        jaringan::jalankan_klien_mqtt_wifi(
            spawner,
            peripherals.WIFI,
            &mut flash,
            boot_id,
            ssid,
            jaringan::WIFI_PASSWORD,
            broker_host,
            t_boot,
        )
        .await;
    }

    println!("[JARINGAN] WIFI_SSID/MQTT_BROKER_HOST belum diisi di .env (menunggu broker Kelas 5C).");
    let mut detak: u32 = 0;
    loop {
        detak = detak.wrapping_add(1);
        println!("[READY] Menunggu integrasi broker 5C. Detak #{}", detak);
        Timer::after(Duration::from_secs(5)).await;
    }
}
