#![no_std]
#![no_main]

use panic_halt as _;
use core::slice;

use stm32f1xx_hal::{
    i2c::{BlockingI2c, DutyCycle, Mode},
    prelude::*,
    stm32,
};

use embedded_graphics::{
    image::{Image, ImageRaw},
    pixelcolor::BinaryColor,
    prelude::*,
};

use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};

// The maximum length of the string that can be passed
const MAX_STR_LEN: usize = 512;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn display_icon(input_ptr: *const u8, len: usize) {

    let mut data: &'static [u8] = &[0xFF; MAX_STR_LEN];

    unsafe {
        //Ensuring the pointer is not null and the length is within bounds
        if input_ptr.is_null() || len > MAX_STR_LEN {
            // data remains unchaged 
        } else {
            data = slice::from_raw_parts(input_ptr, len);
        }
    }

    let dp = stm32::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();

    let rcc = dp.RCC.constrain();

    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    let mut afio = dp.AFIO.constrain();

    let mut gpiob = dp.GPIOB.split();

    let scl = gpiob.pb8.into_alternate_open_drain(&mut gpiob.crh);
    let sda = gpiob.pb9.into_alternate_open_drain(&mut gpiob.crh);

    let i2c = BlockingI2c::i2c1(
        dp.I2C1,
        (scl, sda),
        &mut afio.mapr,
        Mode::Fast {
            frequency: 400_000.Hz(),
            duty_cycle: DutyCycle::Ratio2to1,
        },
        clocks,
        1000,
        10,
        1000,
        1000,
    );

    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();

    let raw: ImageRaw<BinaryColor> = ImageRaw::new(data, 64);

    let im = Image::new(&raw, Point::new(32, 0));

    im.draw(&mut display).unwrap();

    display.flush().unwrap();
}
