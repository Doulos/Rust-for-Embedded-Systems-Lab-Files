#![no_main]
#![no_std]

use panic_semihosting as _;
use cortex_m::{asm::dsb, asm::isb, peripheral::MPU};
use cortex_m_rt::{entry, exception, ExceptionFrame};
use stm32f4xx_hal as hal;
use cortex_m_semihosting::hprintln;


// [TODO] Add the use clause for the ArrayVec type inside the arrayvec create 


// initialize some RAM to a known 2K byte pattern
const PATTERN: u32 = 0xdeadbeef;
#[used]
#[unsafe(link_section = ".data")]
static mut DATA: [u32; 512] = [PATTERN; 512];


// [TODO] define MPU attributes


// [TODO] Add a struct type used to define a region's configuration called RegionConfig


// [TODO] Add the mpu copnfiguration function


#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {

// [TODO] Add a mutable variable of type ArrayVec called `regions` containing elements of type RegionConfig and a maximum size of 8


    // Region 0 (Base region no-access)
    regions.push(RegionConfig {
        region_number: 0,
        base_addr: 0x0,
        attributes: (ARM_MPU_EXEC_NEVER
            | ARM_MPU_AP_NONE
            | ARM_MPU_ACCESS_NORMAL
            | ARM_MPU_REGION_SIZE_4GB),
    });


// [TODO] Configure the regions 1, 2, 3 based on the instructions found inside your workbook
    // Region 1 (FLASH)
    // Region 2 (RAM)
    // Region 3 (Stack limit region)


// [TODO] Add a call to the `configure_mpu()` function passing the `regions` variable **by reference (borrow)**    


    // Calling the factorial function with a large enough number to cause a stack overflow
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
