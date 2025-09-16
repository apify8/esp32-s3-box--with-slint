#![no_std]
#![no_main]

use log::{error, info};
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
#[panic_handler]
fn panic(p: &core::panic::PanicInfo) -> ! {
    error!("Panic: {}", p);
    loop {}
}

#[main]
fn main() -> ! { 
    esp_println::logger::init_logger(log::LevelFilter::Debug);
    info!("hello world................");
    info!("start esp demo...");
    error!("hello world");
    info!("debug test test");
    app::run();
    loop {
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
    }
}
