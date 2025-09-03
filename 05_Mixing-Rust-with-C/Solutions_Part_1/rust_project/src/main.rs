#![allow(clippy::empty_loop)]
#![no_main]
#![no_std]

// Giving access to the write() function to print messages via the UART
use core::fmt::Write;

// Boiler plate declarations for cortex-m, no_std based projects
use cortex_m::asm;
use cortex_m_rt::entry;
use panic_halt as _;

// Declarations required to simplify the use of strings in a no_std environment
use heapless::String;
use core::convert::TryFrom;

// HAL declarations for the selected MCU
use stm32f1xx_hal::{
    pac,
    prelude::*,
    serial::{Config, Serial},
};


// [TODO] FFI types required to interface with the C code
use core::ffi::{c_uchar, c_uint};

// [TODO] Linker directive indicating the C library containing the extern functions
#[link(name = "api")]
unsafe extern "C" {
    fn lfsr_xor_encrypt(data: *mut c_uchar, len: c_uint);
    fn lfsr_xor_decrypt(data: *mut c_uchar, len: c_uint);
}


#[entry]
fn main() -> ! {

    ////////////////////////////////////////////////////////////////////////////////////////////////
    // MCU Initialisation
    //
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them into the corresponding
    // HAL structs
    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();

    // Freeze the configuration of all the clocks in the system and store the frozen frequencies in
    // `clocks`
    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    // Prepare the alternate function I/O registers
    let mut afio = dp.AFIO.constrain();

    // Prepare the GPIOA peripheral
    let mut gpioa = dp.GPIOA.split();

    // USART1
    let pin_tx = gpioa.pa9.into_alternate_push_pull(&mut gpioa.crh);
    let pin_rx = gpioa.pa10;

    // Set up the usart device. Take ownership over the USART register and tx/rx pins. The rest of
    // the registers are used to enable and configure the device.
    let mut serial = Serial::new(
        dp.USART1,
        (pin_tx, pin_rx),
        &mut afio.mapr,
        Config::default()
            .baudrate(9600.bps())
            .wordlength_8bits()
            .parity_none(),
        &clocks,
    );
    //
    ////////////////////////////////////////////////////////////////////////////////////////////////

    

    let mut message: String<14> = String::try_from("clear messages").unwrap();

    // Flushing the UART buffers (ignore)
    write!(serial, "UART Initialisation\n\r").unwrap();
    
    writeln!(serial, "Original message: {}\r", message).unwrap();

    // [TODO] Call to lfsr_xor_encrypt()
    unsafe {
        lfsr_xor_encrypt(message.as_bytes_mut().as_mut_ptr(), message.len() as u32)
    };

    // [TODO] Print an initial message
    writeln!(serial, "Encrypted message: {}\r", message).unwrap();

    // [TODO] Call to lfsr_xor_decrypt()
    unsafe {
        lfsr_xor_decrypt(message.as_bytes_mut().as_mut_ptr(), message.len() as u32)
    };

    // [TODO] Print an initial message
    writeln!(serial, "Decoded message: {}\r", message).unwrap();

    // End the program
    loop {
        // Optionally put the microcontroller to sleep to save power
        asm::wfi();
    }
}
