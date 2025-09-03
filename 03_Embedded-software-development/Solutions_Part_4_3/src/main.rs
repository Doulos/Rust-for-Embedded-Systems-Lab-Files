#![no_main]
#![no_std]

use app::systick::SysTick;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::pac;
use stm32f1xx_hal::prelude::*;
// [TODO 4.2] Add the stm32f1xx_hal::serial::Config use clause
use stm32f1xx_hal::serial::Config;
// [TODO 4.2] Add the stm32f1xx_hal::serial::Serial use clause
use stm32f1xx_hal::serial::Serial;
// [TODO 4.2] Add the core::fmt::Write use clause
use core::fmt::Write;

// [TODO 4.3] Add the stm32f1xx_hal::{i2c::{BlockingI2c, DutyCycle, Mode,} use clause
use stm32f1xx_hal::i2c::{BlockingI2c, DutyCycle, Mode};

// [TODO 4.3] Create a struct named Coeffs with the fields ac5, ac6, mc, md all of type i16
struct Coeffs {
    ac5: i16,
    ac6: i16,
    mc: i16,
    md: i16,
}

// [TODO 4.3] Add the address constants of the BMP180 sensor
const BMP180_ADDR: u8 = 0x77;
const REG_ID_ADDR: u8 = 0xD0;
const AC5_MSB_ADDR: u8 = 0xB2;
const AC6_MSB_ADDR: u8 = 0xB4;
const MC_MSB_ADDR: u8 = 0xBC;
const MD_MSB_ADDR: u8 = 0xBE;
const CTRL_MEAS_ADDR: u8 = 0xF4;
const MEAS_OUT_LSB_ADDR: u8 = 0xF7;
const MEAS_OUT_MSB_ADDR: u8 = 0xF6;

#[entry]
fn main() -> ! {


    // Create an instance of the SysTick type using the new() associated function
    let systick = SysTick::new();

    // Set systick reload value to 0x00FFFFFF
    systick.set_reload_value(0x00FFFFFF); // 5 seconds

    // Enable the systick timer
    systick.enable();

    // Capturing the device peripherals
    let dp = pac::Peripherals::take().unwrap();

    // GPIOC pin 13 configuration ************************************************************************
    let mut gpioc = dp.GPIOC.split();
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // [TODO 4.2] UART1 configuration ********************************************************************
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

    // Set up the UART device. Take ownership over the USART register and tx/rx pins. The rest of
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

    // [TODO 4.3] I2C Sensor configuration ***************************************************************

    // [TODO 4.3] Using the same method used by the earlier GPIOC and GPIOA configurations, call the split() method
    // on GPIOB in order to export it from the PAC level to the HAL level.
    let mut gpiob = dp.GPIOB.split();

    // [TODO 4.3] Acquire gpiob, PB6 and PB7 for I2C1
    let scl = gpiob.pb6.into_alternate_open_drain(&mut gpiob.crl);
    let sda = gpiob.pb7.into_alternate_open_drain(&mut gpiob.crl);

    // [TODO 4.3] Create an instance of the Coeffs struct called calib_coeffs with default values set to 0
    let mut calib_coeffs = Coeffs {
        ac5: 0,
        ac6: 0,
        mc: 0,
        md: 0,
    };

    // [TODO 4.3] Capture the I2C1 instance
    let mut i2c = BlockingI2c::i2c1(
        dp.I2C1,
        (scl, sda),
        &mut afio.mapr,
        Mode::Fast {
            frequency: 400.kHz(),
            duty_cycle: DutyCycle::Ratio16to9,
        },
        clocks,
        1000,
        10,
        1000,
        1000,
    );


    // Preforming a scan on the I2C bus
    writeln!(serial, "Starting I2C Scan").unwrap();

    // I2C addresses are tipically 7 bits long, 0..127
    for address in 0..=127 {
        match i2c.write(address, &[1]) {
            Ok(_) => {
               write!(serial, "Found device at address {:#04X?}\n", address).unwrap();
            }
            Err(_) => {}
        }
    }

    // [TODO 4.3] Read Device ID as Sanity Check
    let mut rx_buffer: [u8; 2] = [0; 2];

    i2c.write_read(BMP180_ADDR, &[REG_ID_ADDR], &mut rx_buffer)
        .unwrap();

    if rx_buffer[0] == 0x55 {
        writeln!(serial, "Device ID is {}\r", rx_buffer[0]).unwrap();
    } else {
        writeln!(serial, "Device ID Cannot be Detected\r").unwrap();
    }

    // [TODO 4.3] Add and complete the following code:
    // Read Calibration Coefficients
    let mut rx_word: i16;

    // Read AC5
    i2c.write_read(BMP180_ADDR, &[AC5_MSB_ADDR], &mut rx_buffer)
        .unwrap();
    rx_word = ((rx_buffer[0] as i16) << 8) | rx_buffer[1] as i16;
    writeln!(serial, "AC5 = {} \r", rx_word).unwrap();
    calib_coeffs.ac5 = rx_word;

    // Read AC6
    i2c.write_read(BMP180_ADDR, &[AC6_MSB_ADDR], &mut rx_buffer)
        .unwrap();
    rx_word = ((rx_buffer[0] as i16) << 8) | rx_buffer[1] as i16;
    writeln!(serial, "AC6 = {} \r", rx_word).unwrap();
    calib_coeffs.ac6 = rx_word;

    // [TODO 4.3] Read the MC value from the I2C device and assign
    // the value to the mc field of the calib_coeffs variable
    i2c.write_read(BMP180_ADDR, &[MC_MSB_ADDR], &mut rx_buffer)
        .unwrap();
    rx_word = ((rx_buffer[0] as i16) << 8) | rx_buffer[1] as i16;
    writeln!(serial, "MC = {} \r", rx_word).unwrap();
    calib_coeffs.mc = rx_word;

    // [TODO 4.3] Read the MD value from the I2C device and assign
    // the value to the md field of the calib_coeffs variable
    i2c.write_read(BMP180_ADDR, &[MD_MSB_ADDR], &mut rx_buffer)
        .unwrap();
    rx_word = ((rx_buffer[0] as i16) << 8) | rx_buffer[1] as i16;
    writeln!(serial, "MD = {} \r", rx_word).unwrap();
    calib_coeffs.md = rx_word;


    // Application Loop
    loop {
        led.set_high();

        // [TODO 4.3] Kick off Temperature Measurement by writing 0x2E in register 0xF4
        i2c.write(BMP180_ADDR, &[CTRL_MEAS_ADDR, 0x2E]).unwrap();

        // Wait for measurment to complete
        while !systick.terminal_count() {}

        led.set_low();

        // [TODO 4.3] Collect Temperature Measurement
        // Read Measurement MSB
        // Achieving same as above using an alternate method syntax here to do a write followed by read
        i2c.write(BMP180_ADDR, &[MEAS_OUT_MSB_ADDR]).unwrap();
        i2c.read(BMP180_ADDR, &mut rx_buffer).unwrap();
        rx_word = (rx_buffer[0] as i16) << 8;

        // [TODO 4.3] perform the MSB and LSB read operations by adding and **completing** this code (see workbook)
        // Read Measurement LSB
        i2c.write(BMP180_ADDR, &[MEAS_OUT_LSB_ADDR]).unwrap();
        i2c.read(BMP180_ADDR, &mut rx_buffer).unwrap();

        rx_word |= rx_buffer[0] as i16;

        // Calculate Temperature According to Datasheet Formulas
        let x1 = (rx_word as i32 - calib_coeffs.ac6 as i32) * (calib_coeffs.ac5 as i32) >> 15;
        let x2 = ((calib_coeffs.mc as i32) << 11) / (x1 + calib_coeffs.md as i32);
        let b5 = x1 + x2;
        let t = ((b5 + 8) >> 4) / 10;

        // Print Temperature Value
        writeln!(serial, "Temperature = {:} \r", t).unwrap();

        while !systick.terminal_count() {}
    }
}
