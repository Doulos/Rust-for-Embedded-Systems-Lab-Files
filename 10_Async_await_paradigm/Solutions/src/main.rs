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
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;
use panic_semihosting as _;

static CHANNEL: Channel<CriticalSectionRawMutex, u8, 4> = Channel::new();

static THREAD_ONE_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static THREAD_TWO_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static CHANNEL_DEMO_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();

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

#[embassy_executor::task]
async fn thread_two() {
    for i in 100..=102 {
        let _ = hprintln!("thread_two: before await {}", i);
        let value = ready_immediately(i).await;
        let _ = hprintln!("thread_two: after await {}", value);
    }

    let _ = hprintln!("thread_two: done");
    THREAD_TWO_DONE.signal(());
}

#[embassy_executor::task]
async fn producer_thread() {
    let sender = CHANNEL.sender();

    for i in 0..=9 {
        let _ = hprintln!("producer: ready to send {}", i);
        sender.send(i).await;
        let _ = hprintln!("producer: queued {}", i);

        if i != 9 {
            Timer::after_millis(50).await;
        }
    }

    let _ = hprintln!("producer: done");
}

#[embassy_executor::task]
async fn consumer_thread() {
    let receiver = CHANNEL.receiver();

    loop {
        let _ = hprintln!("consumer: waiting");
        let value = receiver.receive().await;
        let _ = hprintln!("consumer: got {}", value);
        let _ = hprintln!("consumer: processing {}", value);
        Timer::after_millis(180).await;
        let _ = hprintln!("consumer: finished {}", value);

        if value == 9 {
            let _ = hprintln!("consumer: done");
            CHANNEL_DEMO_DONE.signal(());
            break;
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let cp = cortex_m::Peripherals::take().unwrap();
    systick_time_driver::init(cp.SYST, 8_000_000);

    let _ = hprintln!("--- .await on an immediately-ready future ---");
    let _ = hprintln!("Expected: each task tends to run straight through.");
    spawner.spawn(thread_one()).unwrap();
    spawner.spawn(thread_two()).unwrap();
    THREAD_ONE_DONE.wait().await;
    THREAD_TWO_DONE.wait().await;

    let _ = hprintln!("");
    let _ = hprintln!("--- buffered channel plus async delays ---");
    let _ = hprintln!("Expected: the producer gets ahead, fills the channel, then waits.");
    let _ = hprintln!("Expected: the consumer wakes more slowly because it processes each item with a delay.");

    spawner.spawn(producer_thread()).unwrap();
    spawner.spawn(consumer_thread()).unwrap();
    CHANNEL_DEMO_DONE.wait().await;

    let _ = hprintln!("");
    let _ = hprintln!("Completed.");
}
