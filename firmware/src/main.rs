#![no_std]
#![no_main]

use core::hint::black_box;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::time::Instant;
use esp_println::println;

mod akuisisi;
mod inferensi;
mod jaringan;
mod model;
mod ota;
mod telemetri;
mod vektor_acuan;

esp_bootloader_esp_idf::esp_app_desc!();

const JUMLAH_PENGULANGAN_WAKTU: usize = 1000;

fn jalankan_uji_m4(delay: &Delay) {
    println!("M4_MULAI,model={},cpu_mhz=240,cache=panas", inferensi::info_model());

    // 1. Uji 100 vektor acuan tanpa jaringan (T-INF-01 & T-INF-02)
    println!("ACUAN_HEADER,no,label_asli,label_py,label_papan,selisih_maks,latensi_us,p0,p1,p2,p3,p4,p5");
    let mut selisih_global_maks: f32 = 0.0;
    let mut jumlah_selisih: f64 = 0.0;
    let mut beda_label: u32 = 0;

    for i in 0..vektor_acuan::JUMLAH_VEKTOR_UJI {
        let t0 = Instant::now();
        let hasil = inferensi::jalankan_inferensi(black_box(&vektor_acuan::VEKTOR_UJI[i]));
        let dt_us = t0.elapsed().as_micros();

        let acuan = &vektor_acuan::KELUARAN_ACUAN_PY_F32[i];
        let mut selisih_baris_maks: f32 = 0.0;
        for c in 0..model::JUMLAH_KELAS {
            let diff = libm::fabsf(hasil.skor[c] - acuan[c]);
            if diff > selisih_baris_maks {
                selisih_baris_maks = diff;
            }
            jumlah_selisih += diff as f64;
        }
        if selisih_baris_maks > selisih_global_maks {
            selisih_global_maks = selisih_baris_maks;
        }
        let label_py = vektor_acuan::LABEL_ACUAN_PY_F32[i] as usize;
        if hasil.label_idx != label_py {
            beda_label += 1;
        }

        println!(
            "ACUAN_CSV,{},{},{},{},{:.7},{},{:.7},{:.7},{:.7},{:.7},{:.7},{:.7}",
            i,
            vektor_acuan::LABEL_ASLI[i],
            label_py,
            hasil.label_idx,
            selisih_baris_maks,
            dt_us,
            hasil.skor[0],
            hasil.skor[1],
            hasil.skor[2],
            hasil.skor[3],
            hasil.skor[4],
            hasil.skor[5],
        );
        // Jeda singkat agar UART CH343 tidak kehilangan baris
        delay.delay_millis(5);
    }

    let selisih_rerata = jumlah_selisih / ((vektor_acuan::JUMLAH_VEKTOR_UJI * model::JUMLAH_KELAS) as f64);
    println!(
        "ACUAN_RINGKASAN,jumlah={},selisih_maks={:.7},selisih_rerata={:.7},beda_label={}",
        vektor_acuan::JUMLAH_VEKTOR_UJI,
        selisih_global_maks,
        selisih_rerata,
        beda_label
    );

    // 2. Pemanasan cache (10 kali), lalu 1000 pengulangan waktu inferensi (T-INF-03)
    for k in 0..10 {
        let _ = black_box(inferensi::jalankan_inferensi(black_box(
            &vektor_acuan::VEKTOR_UJI[k % vektor_acuan::JUMLAH_VEKTOR_UJI],
        )));
    }

    println!("WAKTU_HEADER,iter,latensi_us");
    for iter in 0..JUMLAH_PENGULANGAN_WAKTU {
        let idx = iter % vektor_acuan::JUMLAH_VEKTOR_UJI;
        let t0 = Instant::now();
        let h = inferensi::jalankan_inferensi(black_box(&vektor_acuan::VEKTOR_UJI[idx]));
        let dt_us = t0.elapsed().as_micros();
        black_box(h);
        println!("WAKTU_CSV,{},{}", iter, dt_us);
        // Jeda 2 ms tiap 20 baris agar buffer serial stabil
        if iter % 20 == 19 {
            delay.delay_millis(2);
        }
    }

    println!("M4_SELESAI");
}

#[esp_hal::main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);
    let delay = Delay::new();

    // Tunggu 2 detik setelah boot agar skrip penangkap serial di PC siap
    delay.delay_millis(2000);
    jalankan_uji_m4(&delay);

    let mut detak: u32 = 0;
    loop {
        detak = detak.wrapping_add(1);
        println!("[M4] Selesai. Detak #{}", detak);
        delay.delay_millis(5000);
    }
}
