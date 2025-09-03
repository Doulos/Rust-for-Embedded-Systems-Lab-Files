#![no_std]
#![no_main]

// [TODO] Add crate wide attributes to avoid warnings
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

// Imports
use cortex_m_rt::entry;
use nb::block;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*, timer::Timer};

// [TODO] Include bindings.rs that contains the extern function declatrations
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

const GPIOC: u32 = 0x40011000;
const GPIO_PIN_13: u16 = 0x2000;

#[entry]
fn main() -> ! {
    // Get access to the core peripherals from the cortex-m crate
    let cp = cortex_m::Peripherals::take().unwrap();

    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them into the corresponding
    // HAL structs
    let mut flash = dp.FLASH.constrain();

    let rcc = dp.RCC.constrain();

    // Freeze the configuration of all the clocks in the system and store
    // the frozen frequencies in `clocks`
    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    let mut timer = Timer::syst(cp.SYST, &clocks).counter_hz();
    let frequency = 1;
    timer.start(frequency.Hz()).unwrap();

    // Acquire the GPIOC peripheral
    let mut gpioc = dp.GPIOC.split();

    // Configure gpio C pin 13 as a push-pull output. The `crh` register is passed to the function
    let mut _led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    loop {
        // [TODO] make an unsafe call to gpio_set()
        unsafe {
            // Call C function in bindings.rs that sets the pin high
            gpio_set(GPIOC, GPIO_PIN_13);
        }
        
        block!(timer.wait()).unwrap();
        
        // [TODO] make an unsafe cal to gpio_clear()
        unsafe {
            // Call C function in bindings.rs that sets the pin low
            gpio_clear(GPIOC, GPIO_PIN_13);
        }
        block!(timer.wait()).unwrap();
    }
}
