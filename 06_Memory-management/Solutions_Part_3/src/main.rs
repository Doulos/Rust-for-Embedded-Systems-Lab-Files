#![no_main]
#![no_std]

use panic_semihosting as _;
use cortex_m::{asm::dsb, asm::isb, peripheral::MPU};
use cortex_m_rt::{entry, exception, ExceptionFrame};
use stm32f4xx_hal as hal;
use cortex_m_semihosting::hprintln;


// #[TODO] Add the use clause for the ArrayVec type inside the arrayvec create 
use arrayvec::ArrayVec;


// initialize some RAM to a known 2K byte pattern
const PATTERN: u32 = 0xdeadbeef;
#[used]
#[unsafe(link_section = ".data")]
static mut DATA: [u32; 512] = [PATTERN; 512];


// #[TODO] define MPU attributes
const ARM_MPU_REGION_SIZE_32B: u32 = 0x04 << 1;
const ARM_MPU_REGION_SIZE_32KB: u32 = 0x0E << 1;
const ARM_MPU_REGION_SIZE_1MB: u32 = 0x13 << 1;
const ARM_MPU_REGION_SIZE_4GB: u32 = 0x1F << 1;

const ARM_MPU_AP_NONE: u32 = 0x0 << 24;
const ARM_MPU_AP_FULL: u32 = 0x3 << 24;
const ARM_MPU_AP_RO: u32 = 0x6 << 24;

const ARM_MPU_ACCESS_NORMAL: u32 = 0x8 << 16; // Non cached, non shared
const ARM_MPU_EXEC_NEVER: u32 = 0x1 << 28;


// #[TODO] Add a struct type used to define a region's configuration called RegionConfig
struct RegionConfig {
    region_number: u32,
    base_addr: u32,
    attributes: u32,
}


// #[TODO] Add the mpu copnfiguration function
fn configure_mpu(regions: &ArrayVec<RegionConfig, 8>) {
    unsafe {
        let mpu = &*MPU::PTR;

        // Disable the MPU during configuration
        mpu.ctrl.write(0);

        for region in regions {
            // Select region number
            mpu.rnr.write(region.region_number);
            // Set region base address
            mpu.rbar.write(region.base_addr & 0xFFFFFFE0);
            // Set size, access permissions, and other attributes
            mpu.rasr.write(region.attributes | 1);
        }

        // Enable the MPU 
        mpu.ctrl.write(1);

        // Ensure changes take effect immediately
        dsb();
        isb();
    }
}

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {

// #[TODO] Add a variable of type ArrayVec called `regions` containing elements of type RegionConfig and a maximum size of 8
    let mut regions = ArrayVec::<RegionConfig, 8>::new();


    // Region 0 (Base region no-access)
    regions.push(RegionConfig {
        region_number: 0,
        base_addr: 0x0,
        attributes: (ARM_MPU_EXEC_NEVER
            | ARM_MPU_AP_NONE
            | ARM_MPU_ACCESS_NORMAL
            | ARM_MPU_REGION_SIZE_4GB),
    });


// #[TODO] Configure the regions 1, 2, 3 based on the instructions found inside your workbook
    // Region 1 (FLASH)
    regions.push(RegionConfig {
        region_number: 1,
        base_addr: 0x08000000,
        attributes: (ARM_MPU_AP_RO | ARM_MPU_ACCESS_NORMAL | ARM_MPU_REGION_SIZE_1MB),
    });

    // Region 2 (RAM)
    regions.push(RegionConfig {
        region_number: 2,
        base_addr: 0x20000000,
        attributes: (ARM_MPU_EXEC_NEVER
            | ARM_MPU_AP_FULL
            | ARM_MPU_ACCESS_NORMAL
            | ARM_MPU_REGION_SIZE_32KB),
    });

    // Region 3 (Stack limit region)
    regions.push(RegionConfig {
        region_number: 3,
        base_addr: 0x200037F8,
        attributes: (ARM_MPU_EXEC_NEVER
            | ARM_MPU_AP_NONE
            | ARM_MPU_ACCESS_NORMAL
            | ARM_MPU_REGION_SIZE_32B),
    });


// #[TODO] Add a call to the `configure_mpu()` function passing the `regions` variable **by reference (borrow)**    
    configure_mpu(&regions);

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
