#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_println::println;

mod akuisisi;
mod inferensi;
mod jaringan;
mod model;
mod ota;
mod telemetri;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);
    let delay = Delay::new();

    println!("========================================");
    println!("IoT5 Kelas 5A — Firmware Edge (Jalur A: esp-hal no_std)");
    println!("Versi firmware : {}", env!("CARGO_PKG_VERSION"));
    println!("Status M1      : Boot minimal berhasil di ESP32-S3");
    println!("Status OTA     : {:?}", ota::OtaState::Idle);
    println!("========================================");

    let mut detak: u32 = 0;
    loop {
        detak = detak.wrapping_add(1);
        println!("[M1] Detak hidup #{}", detak);
        delay.delay_millis(2000);
    }
}
