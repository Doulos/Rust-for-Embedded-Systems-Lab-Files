#![no_main]
#![no_std]

use app::systick::SysTick;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::prelude::*;
use stm32f1xx_hal::pac;
// [TODO 4.2] Add the stm32f1xx_hal::serial::Config use clause
use stm32f1xx_hal::serial::Config;
// [TODO 4.2] Add the stm32f1xx_hal::serial::Serial use clause
use stm32f1xx_hal::serial::Serial;
// [TODO 4.2] Add the core::fmt::Write use clause
use core::fmt::Write;

#[entry]
fn main() -> ! {
    // Create an instance of the SysTick type using the new() associated function
    let systick = SysTick::new();

    // Set systick reload value to 0x0FFFFFFF
    systick.set_reload_value(0x0FFFFFFF); // 5 seconds

    // Enable the systick timer
    systick.enable();

    // GPIO operations
    let dp = pac::Peripherals::take().unwrap();
    let mut gpioc = dp.GPIOC.split();
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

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

    loop {
        led.set_high();

        // [TODO 4.2] Say hello using the writeln!() macro        
        writeln!(serial, "Ahoy!").unwrap();
       
        // Wait until the terminal count flag from the systic timer is raised
        while !systick.terminal_count() {}
       
        led.set_low();
        
        // [TODO 4.2] Say goodbye using the writeln!() macro        
        writeln!(serial, "Fair winds me heartie!").unwrap();

        // Wait until the terminal count flag from the systic timer is raised
        while !systick.terminal_count() {}
    }
}