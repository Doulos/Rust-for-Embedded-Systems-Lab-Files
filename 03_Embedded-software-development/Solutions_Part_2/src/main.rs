#![no_main]
#![no_std]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::prelude::*;

// [TODO 3.3] Add the use clause to access the SysTick structure

// [TODO 4.1] Add the stm32f1xx_hal::pac crate use clause

// [TODO 4.2] Add the stm32f1xx_hal::serial::Config use clause

// [TODO 4.2] Add the stm32f1xx_hal::serial::Serial use clause

// [TODO 4.2] Add the core::fmt::Write use clause

// [TODO 4.3] Add the stm32f1xx_hal::{i2c::{BlockingI2c, DutyCycle, Mode,} use clause

// [TODO 4.3] Create a struct named Coeffs with the fields ac5, ac6, mc, md; All of type i16

// [TODO 4.3] Add the address constants of the BMP180 sensor (see workbook)

#[repr(C)]
pub struct SysTick {
    pub csr: u32,
    pub rvr: u32,
    pub cvr: u32,
    pub calib: u32,
}

#[repr(C)]
#[allow(non_snake_case)]
struct PortConfiguration {
    pub GPIOx_CRL: u32,
    pub GPIOx_CRH: u32,
    pub GPIOx_IDR: u32,
    pub GPIOx_ODR: u32,
    pub GPIOx_BSRR: u32,
    pub GPIOx_BRR: u32,
    pub GPIOx_LCKR: u32,
}

const SYSTEM_TIMER_BASE_ADDRESS: u32 = 0xE000_E010;
const SYSTICK_COUNT_FLAG: u32 = 1 << 16;
const PORT_C_BASE_ADDRESS: u32 = 0x4001_1000;
const RCC_APB2ENR_ADDRESS: u32 = 0x4002_1000 + 0x18;

#[entry]
fn main() -> ! {
    // Position the SysTick structure at the address of the systick timer
    // by casting a constant address into a mutable reference to a SysTick struct
    let systick = unsafe { &mut *(SYSTEM_TIMER_BASE_ADDRESS as *mut SysTick) };

    // Reload  Value Register set to 0x000FFFFF
    // when timer starts or reachs 0, set automatically set is back to this value
    unsafe { core::ptr::write_volatile(&mut systick.rvr, 0x00FFFFFF) };

    // Timer Control and Status Register set so:
    // -Timer uses processor clock
    // -No exception is raised when value reaches zero
    // -Counter is enabled
    unsafe { core::ptr::write_volatile(&mut systick.csr, 0b000000000000000_0_0000000000000_101) };

    // [TODO 3.3] Create an instance of the SysTick type using the new() associated function

    // [TODO 3.3] Set systick reload value to 0x05FFFFFF

    // [TODO 3.3] Enable the systick timer

    // GPIO operations

    // [TODO 4.1] Get access to the device specific peripherals from the peripheral access crate

    // [TODO 4.1] Acquire the GPIOC peripheral

    // [TODO 4.1] Configure gpio C pin 13 as a push-pull output. The `crh` register is passed to the function
    // in order to configure the port. For pins 0-7, crl should be passed instead.

    // [TODO 4.2] Following the example code inside the  UART documentation (https://docs.rs/stm32f1xx-hal/latest/stm32f1xx_hal/serial/index.html), create the following variable:
    // flash, rcc, clocks, afio, gpioa, pin_tx, pin_rx, serial

    // [TODO 4.3] Using the same method used by the earlier GPIOC and GPIOA configurations, call the split() method
    // on GPIOB in order to export it from the PAC level to the HAL level.

    // [TODO 4.3] Acquire gpiob, PB6 and PB7 for I2C1, assigning them to scl and sda

    // [TODO 4.3] Create an instance of the Coeffs struct called calib_coeffs with default values set to 0

    // [TODO 4.3] Capture the I2C1 instance

    // [TODO 4.3] Read Device ID as Sanity Check

    // [TODO 4.3] Add and *complete* the following code (see workbook)

    let port_c_sfr = unsafe { &mut *(PORT_C_BASE_ADDRESS as *mut PortConfiguration) };

    // Enables IO port C clock, disable many other that are probably already disabled.
    unsafe { core::ptr::write_volatile(RCC_APB2ENR_ADDRESS as *mut u32, 1 << 4) };

    // Port Configuration Register High for Port C
    // everything is floating input, except pin PC13 which is open drain output
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_CRH,
            0b0100_0100_0110_0100_0100_0100_0100_0100,
        )
    };

    // loop {

    // Turn the LED on
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_ODR,
            0b0000000000000000_0000000000000000,
        )
    };

    // [TODO 4.2] Say hello using the writeln!() macro

    // [TODO 4.3] Kick off Temperature Measurement by writing 0x2E in register 0xF4

    while unsafe { (core::ptr::read_volatile(&mut systick.csr) & SYSTICK_COUNT_FLAG) == 0 } {}

    // [TODO] 3.3 Wait until the terminal count flag from the systick timer is raised

    // Turn the LED off
    unsafe {
        core::ptr::write_volatile(
            &mut port_c_sfr.GPIOx_ODR,
            0b0000000000000000_0010000000000000,
        )
    };

    // [TODO 4.2] Say goodbye using the writeln!() macro

    // [TODO 4.3] perform the MSB and LSB read operations by adding and **completing** this code (see workbook)

    // }

    panic!();
}
