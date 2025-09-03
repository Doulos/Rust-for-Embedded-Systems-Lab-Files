#![no_main]
#![no_std]

use cortex_m_rt::entry;
use stm32f1xx_hal::{
    pac,
    prelude::*,
};

use core::sync::atomic::{AtomicBool, Ordering};

//use cortex_m_semihosting::hprintln;

//use panic_semihosting as _;
use panic_halt as _;

// Modules imports
mod time;
mod channel;
mod fan_sm;
mod safety_sm;
mod buttons_sm;

use buttons_sm::ButtonEvent;
use channel::Channel;
use safety_sm::SafetyStateMachine;
use time::Ticker;

// Abort signal definition
static ABORT_SIGNAL: AtomicBool = AtomicBool::new(false);

#[entry]
fn main() -> ! {
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them into the corresponding
    // HAL structs
    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain();

    // Freeze the configuration of all the clocks in the system and store the frozen frequencies in
    // `clocks`
    let clocks = rcc.cfgr.sysclk(8.MHz()).freeze(&mut flash.acr);

    // Prepare the GPIOA and GPIOB peripherals
    let mut gpioa = dp.GPIOA.split();
    let mut gpiob = dp.GPIOB.split();

    // Disable JTAG/SWD pins BEFORE splitting GPIO ports
    // This frees PA15, PB3, PB4. Keeps SWD (PA13, PA14) active.
    let (pa15, pb3, pb4) = afio.mapr.disable_jtag(gpioa.pa15, gpiob.pb3, gpiob.pb4);

    // Configure LED pins 
    let mut led1 = gpioa.pa10.into_push_pull_output(&mut gpioa.crh);
    let mut led2 = gpiob.pb8.into_push_pull_output(&mut gpiob.crh);
    let mut led3 = gpiob.pb9.into_push_pull_output(&mut gpiob.crh);

    // Ensure they start in an off state
    led1.set_high();
    led2.set_high();
    led3.set_high();

    // Prepare the GPIOA, and GPIOB peripherals, PA15, PB4 and PB5 for the restart_button, incr_button and reset_button
    let restart_button = pa15.into_pull_up_input(&mut gpioa.crh);
    let incr_button = pb4.into_pull_up_input(&mut gpiob.crl);
    let reset_button = gpiob.pb5.into_pull_up_input(&mut gpiob.crl);

    // Prepare the GPIOA peripheral, PA9 for the fan
    let mut fan = gpioa.pa9.into_push_pull_output(&mut gpioa.crh);

    // Turn the fan off
    fan.set_high();

    // Channels
    let incr_channel: Channel<ButtonEvent> = Channel::new();
    let reset_channel: Channel<ButtonEvent> = Channel::new();
    let restart_channel: Channel<ButtonEvent> = Channel::new();

    // Create a timer from TIM2
    let ticker = Ticker::new(dp.TIM2, &clocks);

    // incr_button debouncing processes
    let mut incr_button_task = buttons_sm::ButtonTask::new(
        &ticker,
        incr_button,
        incr_channel.get_sender(),
    );

    // incr_button debouncing processes
    let mut reset_button_task = buttons_sm::ButtonTask::<_>::new(
        &ticker,
        reset_button,
        reset_channel.get_sender()
    );

    // restart_button debouncing processes
     let mut restart_button_task = buttons_sm::ButtonTask::<_>::new(
        &ticker,
        restart_button,
        restart_channel.get_sender()
    );

    // Safety state machine
    let mut safety_state_machine = SafetyStateMachine::new(
        &ticker,
        &ABORT_SIGNAL,
        led1,
        led2,
        led3,
        incr_channel.get_receiver(),
        reset_channel.get_receiver(),
    );

    // Fan state machine
    let mut fan_state_machine = fan_sm::FanStateMachine::new(
        &ticker,
        &ABORT_SIGNAL,
        fan,
        restart_channel.get_receiver(),
    );

    // Application Loop
    loop {
        //hprintln!("Entering main loop");
        safety_state_machine.poll();
        fan_state_machine.poll();
        incr_button_task.poll();
        reset_button_task.poll();
        restart_button_task.poll();
    }
}
