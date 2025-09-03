#![no_main]
#![no_std]

use app::systick::SysTick;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::prelude::*;

// [TODO 4.1] Add the stm32f1xx_hal::pac crate use clause
use stm32f1xx_hal::pac;

#[entry]
fn main() -> ! {
    // Create an instance of the SysTick type using the new() associated function
    let systick = SysTick::new();

    // Set systick reload value to 0x00FFFFFF
    systick.set_reload_value(0x00FFFFFF); // 5 seconds

    // Enable the systick timer
    systick.enable();

    // GPIO operations

    // [TODO 4.1] Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // [TODO 4.1] Acquire the GPIOC peripheral
    let mut gpioc = dp.GPIOC.split();

    // [TODO 4.1] Configure gpio C pin 13 as a push-pull output. The `crh` register is passed to the function
    // in order to configure the port. For pins 0-7, crl should be passed instead.
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    loop {
        // [TODO 4.1] Set the led variable high
        led.set_high();

        // Wait until the terminal count flag from the systic timer is raised
        while !systick.terminal_count() {}

        // [TODO 4.1] Set the led variable low
        led.set_low();

        // Wait until the terminal count flag from the systic timer is raised
        while !systick.terminal_count() {}
    }
}
