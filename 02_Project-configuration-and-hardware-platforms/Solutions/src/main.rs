#![no_std]
#![no_main]

unsafe extern "C" {
    fn delay_cycles(ms: u32);
}

use cortex_m::peripheral::syst;
use cortex_m_semihosting::debug::{self, EXIT_FAILURE, EXIT_SUCCESS};
use cortex_m_semihosting::hprintln;

use cortex_m_rt::entry;

use cortex_m::{
    //    interrupt::Mutex,
    peripheral::{syst::SystClkSource, SYST},
};


use nrf51_hal as _;

//use panic_semihosting as _;

struct TickCounter {
    // keep syst as a resource
    syst: SYST,
}

impl TickCounter {
    pub fn new(mut syst: SYST, clocks: &SystClkSource) -> TickCounter {
        syst.set_clock_source(*clocks);

        TickCounter { syst }
    }

    pub fn delay_ms(&mut self, time_ms: u32) {
        self.syst.set_reload(time_ms * (16000000 / 1000) - 1);
        self.syst.clear_current();
        self.syst.enable_counter();

        while !self.syst.has_wrapped() {
            hprintln!("Waiting for time");
        }
        self.syst.disable_counter();
    }
}

#[entry]
fn main() -> ! {
    let core_periphs = cortex_m::Peripherals::take().unwrap();
    let mut systick = TickCounter::new(core_periphs.SYST, &SystClkSource::Core);


    #[cfg(feature = "systick")]
    systick.delay_ms(1000);
    

    #[cfg(not(feature = "systick"))]
    unsafe {
        hprintln!("Waiting for cycles");
        delay_cycles(24000000); // Delay for 1 second
    }

    hprintln!("Done");

    panic!("All your bases are ours!"); 

    loop {
    }
}

// Optional: Custom panic handler if more control is needed
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    hprintln!("Custom Panic: {:?}", info);
    debug::exit(EXIT_SUCCESS);
    loop {}
}