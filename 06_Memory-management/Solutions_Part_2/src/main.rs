#![no_main]
#![no_std]

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use panic_semihosting as _;
use cortex_m_rt::{entry, exception, ExceptionFrame};
use stm32f4xx_hal as hal;
use cortex_m_semihosting::hprintln;

// initialize some RAM to a known 2K byte pattern
const PATTERN: u32 = 0xdeadbeef;

#[used]
#[unsafe(link_section = ".data")]
static mut DATA: [u32; 512] = [PATTERN; 512];

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {

    // Calling the factorial function 
// #[TODO] Change the factorial input argument from 5 to 9
    let _result = factorial(9);
    loop {}
}

#[allow(clippy::empty_loop)]
#[allow(unused_variables)]
#[inline(never)]
#[unsafe(no_mangle)]
fn factorial(n: u32) -> u32 {
    // Allocate and initialize two kilobyte of stack memory to provoke stack overflow
    let use_stack: [u8; 2048] = [0xAA; 2048];

    // Overflow check
    if unsafe { DATA.last() } != Some(&PATTERN) {
        // DATA never gets updated so this code should never execute
        loop {}
    }

    match n {
        0 | 1 => 1,
        _ => n * factorial(n - 1),
    }
}

#[allow(clippy::empty_loop)]
#[exception]
unsafe fn HardFault(frame: &ExceptionFrame) -> ! {
    hprintln!("HardFault. frame={:?}", frame);
    loop {}
}

#[allow(clippy::empty_loop)]
#[exception]
unsafe fn DefaultHandler(irqn: i16) {
    hprintln!("unhandled IRQ {}", irqn);
    loop {}
}