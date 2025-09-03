#![no_main]
#![no_std]

use panic_halt as _;
use cortex_m_rt::entry;
use stm32f1xx_hal::prelude::*;

// [TODO 3.3] Add the use clause to access the SysTick structure
use app::systick::SysTick;

#[repr(C)]
#[allow(non_snake_case)]
struct PortConfiguration {
   pub GPIOx_CRL: u32,
   pub GPIOx_CRH: u32,
   pub GPIOx_IDR: u32,
   pub GPIOx_ODR: u32,
   pub GPIOx_BSRR: u32,
   pub GPIOx_BRR: u32,
   pub GPIOx_LCKR: u32,
}

const SYSTEM_TIMER_BASE_ADDRESS: u32 = 0xE000_E010;
const SYSTICK_COUNT_FLAG: u32 = 1 << 16;
const PORT_C_BASE_ADDRESS: u32 = 0x4001_1000;
const RCC_APB2ENR_ADDRESS: u32 = 0x4002_1000 + 0x18;

#[entry]
fn main() -> ! {
    
    // [TODO 3.3] Create an instance of the SysTick type using the new() associated function
    let systick = SysTick::new();

    // [TODO 3.3] Set systick reload value to 0x00FFFFFF
    systick.set_reload_value(0x00FFFFFF);

    // [TODO 3.3] Enable the systick timer
    systick.enable();
    
    // GPIO operations
    let port_c_sfr = unsafe { &mut *(PORT_C_BASE_ADDRESS as *mut PortConfiguration) };

    // Enables IO port C clock, disable many other that are probably already disabled.
    unsafe { core::ptr::write_volatile(RCC_APB2ENR_ADDRESS as *mut u32, 1 << 4) };

    // Port Configuration Register High for Port C
    // everything is floating input, except pin PC13 which is open drain output
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_CRH,
            0b0100_0100_0110_0100_0100_0100_0100_0100,
        )
    };

    // Turn the LED on
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_ODR,
            0b0000000000000000_0000000000000000,
        )
    };

    // Wait until the terminal count flag from the systic timer is raised
    while !systick.terminal_count() {}

    // Turn the LED off
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_ODR,
            0b0000000000000000_0010000000000000,
        )
    };
    
    panic!();
}
