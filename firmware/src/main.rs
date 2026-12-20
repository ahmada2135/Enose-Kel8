#![no_std]
#![no_main]

extern crate alloc;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::rng::Rng;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::system::reset_reason;
use esp_hal::time::{Duration as HalDuration, Instant};
use esp_hal::timer::timg::{MwdtStage, TimerGroup};
use esp_println::println;
use esp_storage::FlashStorage;

mod akuisisi;
#[cfg(feature = "tls-verify")]
mod ca_emqx;
mod inferensi;
mod jaringan;
mod model;
mod ota;
mod telemetri;
mod vektor_acuan;

esp_bootloader_esp_idf::esp_app_desc!();

/// Memetakan penyebab reset perangkat keras ESP32-S3 ke label kontrak `telemetry/health`.
fn nama_reset_reason() -> &'static str {
    match reset_reason() {
        Some(SocResetReason::ChipPowerOn) => "power_on",
        Some(SocResetReason::CoreSw) | Some(SocResetReason::CpuSw) => "software",
        Some(SocResetReason::CoreMwdt0)
        | Some(SocResetReason::CoreMwdt1)
        | Some(SocResetReason::CoreRtcWdt)
        | Some(SocResetReason::CpuMwdt0)
        | Some(SocResetReason::CpuMwdt1)
        | Some(SocResetReason::CpuRtcWdt)
        | Some(SocResetReason::SysRtcWdt)
        | Some(SocResetReason::SysSuperWdt) => "watchdog",
        Some(SocResetReason::SysBrownOut) | Some(SocResetReason::CorePwrGlitch) => "brownout",
        Some(SocResetReason::CoreDeepSleep) => "deep_sleep",
        Some(SocResetReason::CoreUsbUart) | Some(SocResetReason::CoreUsbJtag) => "usb_reset",
        _ => "other",
    }
}

/// Mode uji M4 eksplisit (`--features uji-m4`): 100 vektor acuan + 1.000 pengulangan latensi.
#[cfg(feature = "uji-m4")]
fn jalankan_benchmark_m4() {
    use core::hint::black_box;
    use esp_hal::delay::Delay;

    let delay = Delay::new();
    println!(
        "M4_MULAI,fw={},device={},cpu_mhz=240,cache=panas",
        telemetri::FW_VERSION,
        jaringan::MQTT_DEVICE_ID
    );
    for no in 0..vektor_acuan::JUMLAH_VEKTOR_UJI {
        let t0 = Instant::now();
        let h = inferensi::jalankan_inferensi(black_box(&vektor_acuan::VEKTOR_UJI[no]));
        let dt_us = t0.elapsed().as_micros();
        let acuan = &vektor_acuan::KELUARAN_ACUAN_PY_F32[no];
        let mut max_diff = 0.0_f32;
        for c in 0..model::JUMLAH_KELAS {
            let d = libm::fabsf(h.skor[c] - acuan[c]);
            if d > max_diff {
                max_diff = d;
            }
        }
        println!(
            "ACUAN_CSV,{},{},{},{},{:.7},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
            no,
            vektor_acuan::LABEL_ASLI[no],
            vektor_acuan::LABEL_ACUAN_PY_F32[no],
            h.label_idx,
            max_diff,
            dt_us,
            h.skor[0],
            h.skor[1],
            h.skor[2],
            h.skor[3],
            h.skor[4],
            h.skor[5]
        );
        delay.delay_millis(2);
    }

    // 10 pemanasan cache sebelum 1.000 pengulangan latensi
    for _ in 0..10 {
        let _ = black_box(inferensi::jalankan_inferensi(black_box(
            &vektor_acuan::VEKTOR_UJI[0],
        )));
    }
    for it in 0..1000_usize {
        let v = &vektor_acuan::VEKTOR_UJI[it % vektor_acuan::JUMLAH_VEKTOR_UJI];
        let t0 = Instant::now();
        let _ = black_box(inferensi::jalankan_inferensi(black_box(v)));
        let dt_us = t0.elapsed().as_micros();
        println!("WAKTU_CSV,{},{}", it, dt_us);
    }
    println!("M4_SELESAI");
}

/// Mode uji lokal M5/M6 eksplisit (`--features uji-m5m6`).
/// TIDAK pernah dipanggil pada build operasional/produksi agar partisi fallback A/B aman.
#[cfg(feature = "uji-m5m6")]
fn jalankan_uji_lokal_m5_m6(flash: &mut FlashStorage<'static>, t_boot: Instant, boot_id: u32) {
    use core::fmt::Write as _;
    use core::hint::black_box;
    use esp_hal::delay::Delay;
    use heapless::String;

    let delay = Delay::new();
    println!(
        "M5M6_MULAI,fw={},device={},boot_id={:08x},heap_free={}",
        telemetri::FW_VERSION,
        jaringan::MQTT_DEVICE_ID,
        boot_id,
        esp_alloc::HEAP.free()
    );

    if !ota::KlienOta::cek_pending_verify_flash(flash) {
        match ota::KlienOta::uji_flash_partisi_nyata(flash) {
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
    }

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
        ota::KlienOta::slot_aktif_kode(flash),
    )
    .unwrap();
    let pkt_conn = jaringan::buat_paket_connect_lwt(
        jaringan::MQTT_DEVICE_ID,
        &topik_online,
        lwt_json.as_bytes(),
        30,
    )
    .unwrap();
    println!(
        "MQTT_CHECK,connect_lwt_bytes={},lwt_json={}",
        pkt_conn.len(),
        lwt_json
    );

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
    while let Some((no, sumber_id, label_asli, fitur)) = sumber.berikutnya() {
        let t0 = Instant::now();
        let hasil = inferensi::jalankan_inferensi(black_box(fitur));
        let dt_us = t0.elapsed().as_micros();
        let up_ms = t_boot.elapsed().as_millis();
        let payload = telemetri::buat_muatan_inference(
            jaringan::MQTT_DEVICE_ID,
            boot_id,
            (no as u32) + 1,
            up_ms,
            "1970-01-01T00:00:00Z",
            false,
            &hasil,
            dt_us,
            sumber_id,
        )
        .unwrap();
        let pkt_pub = jaringan::buat_paket_publish(
            &topik_inf,
            payload.as_bytes(),
            1,
            false,
            (no as u16) + 1,
        )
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
    println!("M5M6_SELESAI");
}

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Alokasi heap 88 KiB untuk Wi-Fi esp-radio + Embassy + verifikasi sertifikat RSA TLS 1.3
    esp_alloc::heap_allocator!(size: 88 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let timg1 = TimerGroup::new(peripherals.TIMG1);
    let mut wdt = timg1.wdt;

    let mut flash = FlashStorage::new(peripherals.FLASH).multicore_auto_park();
    let t_boot = Instant::now();
    let boot_id: u32 = Rng::new().random();
    let reset_str = nama_reset_reason();
    let slot_aktif = ota::KlienOta::slot_aktif_kode(&mut flash);
    let pending_verify = ota::KlienOta::cek_pending_verify_flash(&mut flash);

    // Penjaga rollback pasca-watchdog pada tahap awal boot:
    // Bootloader bawaan espflash (ESP-IDF v5.5.1) tidak mengaktifkan CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE.
    // Bila chip baru saja di-reset oleh watchdog hardware saat citra masih PendingVerify,
    // tandai otadata = Invalid lalu reset agar bootloader segera kembali ke slot valid sebelumnya.
    if pending_verify && reset_str == "watchdog" {
        println!(
            "[OTA-WDT] Terdeteksi reset watchdog saat PendingVerify (slot={}, fw={}, reset={}) -> menandai otadata Invalid & rollback ke slot lama!",
            slot_aktif,
            telemetri::FW_VERSION,
            reset_str
        );
        let _ = ota::KlienOta::tandai_rollback_flash(&mut flash);
        Timer::after(Duration::from_millis(200)).await;
        esp_hal::system::software_reset();
    }

    // Aktifkan hardware watchdog (MWDT TIMG1):
    // - Saat PendingVerify: tenggat sesuai timeout_self_test_s (bawaan 30 dtk) -> rollback otomatis jika macet
    // - Saat operasi normal: tenggat 60 dtk (diberi makan berkala di lingkar telemetri/OTA)
    let wdt_ms: u64 = if pending_verify {
        let st_s = ota::KlienOta::muat_persisten_flash(&mut flash)
            .map(|p| p.timeout_self_test_s)
            .unwrap_or(30);
        (st_s as u64).saturating_mul(1000)
    } else {
        60_000
    };
    wdt.set_timeout(MwdtStage::Stage0, HalDuration::from_millis(wdt_ms));
    wdt.enable();

    Timer::after(Duration::from_secs(1)).await;
    println!(
        "[BOOT] fw={} code={} device={} slot={} boot_id={:08x} reset={} pending_verify={} heap_free={} wdt_ms={}",
        telemetri::FW_VERSION,
        jaringan::FW_VERSION_CODE,
        jaringan::MQTT_DEVICE_ID,
        slot_aktif,
        boot_id,
        reset_str,
        pending_verify,
        esp_alloc::HEAP.free(),
        wdt_ms
    );

    // Mode uji eksplisit (HANYA dikompilasi bila feature flag diaktifkan)
    #[cfg(feature = "uji-m4")]
    {
        wdt.disable();
        jalankan_benchmark_m4();
    }

    #[cfg(feature = "uji-m5m6")]
    {
        wdt.disable();
        jalankan_uji_lokal_m5_m6(&mut flash, t_boot, boot_id);
        wdt.enable();
    }

    // Mode uji terkendali T-OTA-05 (`--features uji-watchdog-hang`):
    // Saat PendingVerify, sengaja macet tanpa memberi makan MWDT agar reset perangkat keras TIMG1
    // memicu rollback otomatis bootloader ke slot sebelumnya dan melaporkan `boot_gagal_watchdog`.
    #[cfg(feature = "uji-watchdog-hang")]
    if pending_verify {
        println!(
            "[UJI-WDT] Mode uji-watchdog-hang aktif pada PendingVerify: menghentikan wdt.feed() untuk T-OTA-05 ({} ms)...",
            wdt_ms
        );
        loop {
            core::hint::spin_loop();
        }
    }

    // Mode operasional produksi (NON-destruktif: tidak menyentuh slot pasif saat boot normal!)
    if let (Some(ssid), Some(broker_host)) = (jaringan::WIFI_SSID, jaringan::MQTT_BROKER_HOST) {
        jaringan::jalankan_klien_mqtt_wifi(
            spawner,
            peripherals.WIFI,
            &mut flash,
            &mut wdt,
            boot_id,
            reset_str,
            ssid,
            jaringan::WIFI_PASSWORD,
            broker_host,
            t_boot,
        )
        .await;
    }

    println!("[JARINGAN] WIFI_SSID/MQTT_BROKER_HOST belum diisi di .env.");
    let mut detak: u32 = 0;
    loop {
        wdt.feed();
        detak = detak.wrapping_add(1);
        println!("[READY] Mode operasional siap (slot={}). Detak #{}", slot_aktif, detak);
        Timer::after(Duration::from_secs(5)).await;
    }
}
