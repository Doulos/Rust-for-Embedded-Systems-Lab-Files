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

#[unsafe(no_mangle)]
pub fn single_precision_operation(left_operant: f32, right_operant: f32) -> f32 {
    left_operant + right_operant
}

static mut VAR_X: u32 = 0x0;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn dangerous_optimisation() {
    unsafe {
        VAR_X = 0;
        while VAR_X != 255 {}
    }
    loop {}
}

use core::ptr::{addr_of_mut, read_volatile, write_volatile};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn safe_optimisation() {
    unsafe {
        write_volatile(addr_of_mut!(VAR_X) as *mut u32, 0);
        while read_volatile(addr_of_mut!(VAR_X) as *mut u32) != 255 {}
    }
    loop {}
}

#[unsafe(no_mangle)]
#[inline(always)]
//#[inline]
fn inc(x: u32) -> u32 {
    x + 1
}

#[unsafe(no_mangle)]
fn func_1(mut x: u32) -> u32 {
    x = inc(x);
    x = inc(x);
    x
}

#[unsafe(no_mangle)]
fn func_2(val_1: u32, val_2: u32) -> u32 {
    val_1 / val_2
}

#[unsafe(no_mangle)]
fn func_3(val_1: u32) -> u32 {
    val_1 / 4
}

#[unsafe(no_mangle)]
fn func_4(val_1: u32) -> u32 {
    val_1 / 9
}

#[unsafe(no_mangle)]
fn func_5(val_1: i32) -> i32 {
    val_1 * 2
}

#[unsafe(no_mangle)]
fn func_6(val_1: i16) -> i32 {
    (val_1 * 2) as i32
}
