#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr::addr_of;
use core::ptr::addr_of_mut;
use core::ptr::copy_nonoverlapping;
use core::ptr::write_bytes;
use cortex_m_semihosting::hprintln;

// [TODO 2.1] Add the use clause for the `cortex_m` crate selecting both the `asm` module and the `peripheral::syst::SystClkSource` structure
use cortex_m::asm;
use cortex_m::peripheral::syst::SystClkSource;

// [TODO 2.2] Create a static mutable variable named `TOGGLE` of type `bool` with a default value of `false`
static mut TOGGLE: bool = false; // Global flag for LED state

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

// The reset handler
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset() {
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
    loop {}
}

fn main() -> ! {
    // [TODO 2.3] Get access to the core peripherals from the cortex-m crate
    let cp = cortex_m::Peripherals::take().unwrap();

    // [TODO 2.3] Capture the systick timer peripheral (`cp.SYST`) and bind it to the mutable variable `syst`
    let mut syst = cp.SYST;

    //[TODO 2.3] Configure the SysTick timer to trigger an interrupt every 1 second
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(72_000_000 - 1); // 72 MHz core clock
    syst.clear_current();
    syst.enable_interrupt();
    syst.enable_counter();

    // [TODO 3.1] Create  a `for` loop that itterates 10 times. For each itteration, wait for an interrupt signal using the `asm::wfi()` intrinsic.
    // Additionally, test the value of `TOGGLE`; Based on its value, print two different messages using semi-hosting. Lastly,
    // once the 10 itterations are done, cause an execution fault by executing the following statement: `asm::udf()`.
    loop {
        for _ in 0..10 {
            hprintln!("Waiting for an interrupt...");
            // Put the core to sleep until an interrupt occurs
            asm::wfi();
            if unsafe { TOGGLE } {
                hprintln!("Hello!"); // You need to implement this function according to your application's logic
            } else {
                hprintln!("How do you do?"); // You need to implement this function according to your application's logic
            }
        }
        asm::udf();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union Vector {
    handler: unsafe extern "C" fn(),
    reserved: usize,
}

// The reset vector, a pointer into the reset handler
#[unsafe(link_section = ".vector_table.exceptions")]
#[unsafe(no_mangle)]
static EXCEPTIONS: [Vector; 15] = [
    Vector { handler: reset },
    Vector { handler: NMI },
    Vector {
        handler: hard_fault,
    },
    Vector {
        handler: memory_fault,
    },
    Vector { handler: bus_fault },
    Vector {
        handler: usage_fault,
    },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { handler: svc_call },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { handler: pend_sv },
    Vector { handler: sys_tick },
];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn NMI() {
    hprintln!("NMI handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hard_fault() {
    hprintln!("Hard Fault handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memory_fault() {
    hprintln!("Memory Fault handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bus_fault() {
    hprintln!("Bus Fault handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn usage_fault() {
    hprintln!("Usage Fault handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn svc_call() {
    hprintln!("SVCall handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pend_sv() {
    hprintln!("PendSV handler"); // You need to implement this function according to your application's logic
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_tick() {
    //[TODO 2.2] Invert the current value of `TOGGLE`
    unsafe {
        TOGGLE = !TOGGLE;
    }
}

// [TODO 1.3] Create a default handler function that simply loops forever.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn default_handler() {
    loop {}
}

// [TODO 1.3] Create a immutable static array variable of 68 entries called: INTERRUPTS, associated with a linker section name: .vector_table.interrupts. Each entry calls default handler function defined earlier.
#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
static INTERRUPTS: [Vector; 68] = [Vector {
    handler: default_handler,
}; 68];
