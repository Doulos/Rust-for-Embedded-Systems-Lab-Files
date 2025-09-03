#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr::addr_of;
use core::ptr::addr_of_mut;
use core::ptr::copy_nonoverlapping;
use core::ptr::write_bytes;

unsafe extern "C" {
    // Start and end of the `.data` in SRAM at runtime
    static mut _glob_RW: u32;
    static mut _eglob_RW: u32;

    // Start and end of the `.bss` in SRAM
    static mut _glob_ZI: u32;
    static mut _eglob_ZI: u32;

    // Load address in flash for the data section
    static _sidata: u32;
}

#[used]
#[unsafe(no_mangle)]
static mut GLOB_I1: u32 = 0xDEADBEEF;

use core::mem::MaybeUninit;
#[used]
#[unsafe(no_mangle)]
static mut GLOB_I2: MaybeUninit<u32> = MaybeUninit::uninit();

const CONST_I3: u32 = 0xBADBABEE;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// The reset handler
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _start() -> ! {
    unsafe {
        // Copy .data from flash to SRAM
        let data_size =
            (addr_of!(_eglob_RW) as *const u32 as usize)
                .saturating_sub(addr_of!(_glob_RW) as *const u32 as usize);
        if data_size > 0 {
            copy_nonoverlapping(
                &_sidata as *const u32,
                addr_of_mut!(_glob_RW) as *mut u32,
                data_size / core::mem::size_of::<u32>(),
            );
        }

        // Zero-initialize the `.bss` section
        let bss_size =
            (addr_of!(_eglob_ZI) as *const u32 as usize)
                .saturating_sub(addr_of!(_glob_ZI) as *const u32 as usize);
        if bss_size > 0 {
            write_bytes(
                addr_of_mut!(_glob_ZI) as *mut u32,
                0,
                bss_size / core::mem::size_of::<u32>(),
            );
        }

        main()
    }
}

fn main() -> ! {
    unsafe {
        GLOB_I2.write(0xCAFEBABE);
    }

    unsafe {
        let _val = GLOB_I1; // Access the variable so it can't be optimized away
    }

    let mut i1: u32 = 0xAABBCCDD;
    let mut i2: u32 = 0x11223344;

    let i3 = reverse_bytes_sw(i1);
    i1 = reverse_bytes_sw(i2);
    i2 = i3;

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
pub fn unused_reverse_bytes_sw(value: u32) -> u32 {
    ((value & 0xFF000000) >> 24)
        | ((value & 0x00FF0000) >> 8)
        | ((value & 0x0000FF00) << 8)
        | ((value & 0x000000FF) << 24)
}

// The reset vector, a pointer into the reset handler
#[unsafe(link_section = ".vector_table.reset_vector")]
#[unsafe(no_mangle)]
pub static RESET_VECTOR: unsafe extern "C" fn() -> ! = _start;
