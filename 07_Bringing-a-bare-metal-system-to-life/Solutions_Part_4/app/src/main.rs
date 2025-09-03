#![no_main]
#![no_std]

// Halt on panic
use panic_halt as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::pac::{interrupt, Interrupt, NVIC};

use cortex_m::asm;
use cortex_m::peripheral::syst::SystClkSource;
use cortex_m::Peripherals;
use cortex_m_rt::{exception, ExceptionFrame};
use cortex_m_semihosting::hprintln;

static mut TOGGLE: bool = false; // Global flag for LED state

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {
    let cp = Peripherals::take().unwrap();
    let mut syst = cp.SYST;

    // configures the system timer to trigger a SysTick exception every second
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(72_000_000); // period = 1s
    syst.enable_counter();
    syst.enable_interrupt();

    unsafe { NVIC::unmask(Interrupt::TIM2) };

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

    // trigger the `TIM2` interrupt
    NVIC::pend(Interrupt::TIM2);

    // Trigger a usage fault escalated to hard fault
    asm::udf();

    loop {}
}

#[exception]
fn SysTick() {
    unsafe {
        TOGGLE = !TOGGLE;
    }
}

#[exception]
unsafe fn HardFault(frame: &ExceptionFrame) -> ! {
    hprintln!("HardFault. frame={:?}", frame);
    loop {}
}

#[exception]
unsafe fn DefaultHandler(irqn: i16) {
    hprintln!("Unhandled IRQ {}", irqn);
    loop {}
}

#[interrupt]
fn TIM2() {
    hprintln!("Timer 2 Interrupt");
}
