#![no_std]
pub mod backend;
pub mod uimgr;
extern crate alloc;

use alloc::boxed::Box;
use backend::{EspBackend, TimerState};
use core::cell::RefCell;
use esp_hal::clock::CpuClock;

use gui::MainWindow;
use log::{debug, info};
use slint::ComponentHandle;

fn config() {
    // init_logger(log::LevelFilter::Debug);
    // Initialize peripherals first.
    let cfg = esp_hal::Config::default().with_cpu_clock(CpuClock::_240MHz);

    let peripherals = esp_hal::init(cfg);

    // Initialize the PSRAM allocator.
    esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);

    slint::platform::set_platform(Box::new(EspBackend {
        peripherals: RefCell::new(Some(peripherals)),
        window: RefCell::new(None),
        timer_state: RefCell::new(TimerState::default()),
    }))
    .expect("backend already initialized");

    info!("Peripherals initialized");
    debug!("debug test test");

    debug!("app config ok...");
}

pub fn run() {
    debug!("app start...");
    config();
    let main_window = MainWindow::new().unwrap();
    uimgr::init(&main_window);
    main_window.run().unwrap();
}
