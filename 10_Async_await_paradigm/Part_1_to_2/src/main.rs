//! Embassy async demos for the STM32VLDISCOVERY board model in QEMU.
//!
//! The local QEMU STM32F1 model does not implement enough RCC behavior for
//! `embassy_stm32::init()` to complete, so this demo uses a SysTick-backed
//! time driver instead of full HAL initialization.

#![no_std]
#![no_main]

mod systick_time_driver;

use cortex_m_semihosting::hprintln;
use embassy_stm32 as _;
use embassy_executor::Spawner;
use embassy_time::Timer;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use panic_semihosting as _;

static THREAD_ONE_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static THREAD_TWO_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();

async fn ready_immediately(value: u8) -> u8 {
    value
}

#[embassy_executor::task]
async fn thread_one() {
    for i in 0..=2 {
        let _ = hprintln!("thread_one: before await {}", i);
        let value = ready_immediately(i).await;
        let _ = hprintln!("thread_one: after await {}", value);
    }

    let _ = hprintln!("thread_one: done");
    THREAD_ONE_DONE.signal(());
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let cp = cortex_m::Peripherals::take().unwrap();
    systick_time_driver::init(cp.SYST, 8_000_000);

    let _ = hprintln!("--- .await on an immediately-ready future ---");
    let _ = hprintln!("Expected: each task tends to run straight through.");
    spawner.spawn(thread_one()).unwrap();
    THREAD_ONE_DONE.wait().await;

    let _ = hprintln!("");
    let _ = hprintln!("Completed.");
}
