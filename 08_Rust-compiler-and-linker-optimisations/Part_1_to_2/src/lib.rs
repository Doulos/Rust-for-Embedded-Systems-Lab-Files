#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub fn reverse_bytes_sw(value: u32) -> u32 {
    ((value & 0xFF000000) >> 24)
        | ((value & 0x00FF0000) >> 8)
        | ((value & 0x0000FF00) << 8)
        | ((value & 0x000000FF) << 24)
}

// [TODO 1.3] Add the single_precision_operation function

// [TODO 2.1] Add the dangerous_optimisation function

// [TODO 2.1] Add the safe_optimisation function

// [TODO 2.2] Add the inc and func_1 functions

// [TODO 2.3] Add func_2, func_3, func_4

// [TODO 2.4] Add func_5, func_6
