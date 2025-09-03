#![no_main]
#![no_std]

use cortex_m_rt::entry;
use cortex_m::peripheral::{DWT, DCB};
use cortex_m_semihosting::{hprintln, debug};
use stm32f1xx_hal as _;
use panic_halt as _;

#[entry]
fn main() -> ! {
    
    // [TODO 3.1] Get access to the core peripherals from the cortex-m crate
    let cp = cortex_m::Peripherals::take().unwrap();

    // [TODO 3.1] Capture the Debug Control Block (DCB) and Data Watchpoint & Trace (DWT)
    let mut dcb = cp.DCB;
    let mut dwt = cp.DWT;

    // [TODO 3.2] Enable trace
    dcb.enable_trace();

    // [TODO 3.3] Enable the cycle counter (increments on each CPU clock)
    dwt.enable_cycle_counter();

    // Measure cycle counts in separate functions
    let elapsed_a = do_task_a(&mut dwt);
    hprintln!("Elapsed cycles: {}", elapsed_a);

    let elapsed_b = do_task_b(&mut dwt);
    hprintln!("Elapsed cycles: {}", elapsed_b);
    
    //debug::exit(debug::EXIT_SUCCESS);

    loop {}
}

// Measures the time it takes to perform "Task A" by reading the DWT cycle counter
fn do_task_a(_dwt: &mut DWT) -> u32 {
    // [TODO 3.3] Create a variable that holds a sample of the value of the `DWT::cycle_count()`
    let start = DWT::cycle_count();
    // Simulate some work:
    for _ in 0..500_000 {
        cortex_m::asm::nop();
    }
    // [TODO 3.3] Subtract the current the original cycle count value form the current `DWT::cycle_count()` value
    let end = DWT::cycle_count();
    end.wrapping_sub(start)
}

// Measures the time it takes to perform "Task B" by reading the DWT cycle counter.
fn do_task_b(_dwt: &mut DWT) -> u32 {
    // [TODO 3.3] Create a variable that holds a sample of the value of the `DWT::cycle_count()`
    let start = DWT::cycle_count();
    // Simulate different work:
    for _ in 0..1_000_000 {
        cortex_m::asm::nop();
    }
    // [TODO 3.3] Subtract the current the original cycle count value form the current `DWT::cycle_count()` value
    let end = DWT::cycle_count();
    end.wrapping_sub(start)
}
