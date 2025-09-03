#![no_std]

use core::fmt::Write;
use core::panic::PanicInfo;

use stm32f1xx_hal::{
    pac,
    prelude::*,
    serial,
};

// Panic handler (required for no_std)
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Define a structure representing the tune configuration
#[repr(C)]
pub struct TuneConfig {
    pub pulse_width: u16,
    pub duration: u8,
}

fn display_config(config: &TuneConfig) {
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them into the corresponding
    // HAL structs
    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain();

    // Freeze the configuration of all the clocks in the system and store the frozen frequencies in
    // `clocks`
    let clocks = rcc.cfgr.sysclk(8.MHz()).freeze(&mut flash.acr);

    // Prepare the GPIOA peripheral, PA9 and PA10 for USART1
    let mut gpioa = dp.GPIOA.split();
    let pin_tx = gpioa.pa9.into_alternate_push_pull(&mut gpioa.crh);
    let pin_rx = gpioa.pa10;

    // Set up the usart device. Take ownership over the USART register and tx/rx pins. The rest of
    // the registers are used to enable and configure the device.
    let mut serial = serial::Serial::new(
        dp.USART1,
        (pin_tx, pin_rx),
        &mut afio.mapr,
        serial::Config::default()
            .baudrate(9600.bps())
            .wordlength_8bits()
            .parity_none(),
        &clocks,
    );

    writeln!(serial, "Pulse width: {}\r", config.pulse_width).unwrap();
    writeln!(serial, "Duration: {}\r", config.duration).unwrap();

}

// FFI function callable from C
#[no_mangle]
pub extern "C" fn report(config: *const TuneConfig) {
    if config.is_null() {
        return;
    }

    unsafe {
        display_config(&*config);
    }
}