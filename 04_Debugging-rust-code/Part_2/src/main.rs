#![no_main]
#![no_std]

use cortex_m_rt::{entry, exception, ExceptionFrame};
use stm32f1xx_hal as _;
use panic_halt as _;
use cortex_m_semihosting::{debug, hprintln, hio};

use core::fmt::Write;

use cortex_m::asm;

#[unsafe(no_mangle)]
fn cause_hardfault() {
    // Inject an illegal assembly instruction to create a hard fault.
    unsafe {
        asm::udf();
    }
}

#[unsafe(no_mangle)]
fn dummy_function(arg: u32) -> u32 {
    // Placeholder function to demonstrate stepping in gdb
    let mut x = arg + 1976;
    x += 1;
    x
}


#[entry]
fn main() -> ! {
    hprintln!("Starting...");

    dummy_function(9); // Step into this function    
    cause_hardfault(); // This will trigger a hard fault, providing an opportunity to examine the backtrace
    
    hprintln!("The end...");

    debug::exit(debug::EXIT_SUCCESS);
   
    loop { }
}

#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    hprintln!("HardFault!");
    hprintln!("----------");
    if let Ok(mut hstdout) = hio::hstdout() {
        writeln!(hstdout, "{:#?}", ef).ok();
    }
    loop {}
}
