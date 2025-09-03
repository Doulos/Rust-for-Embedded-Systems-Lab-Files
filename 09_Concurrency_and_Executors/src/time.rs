//use cortex_m_semihosting::hprintln;

use fugit::{Duration, Instant, ExtU32};
use stm32f1xx_hal::{
    pac::TIM2,
    prelude::*,
    timer::{CounterMs, TimerExt},
};

type TickInstant = Instant<u32, 1, 1_000>; // Base frequency 1kHz, storage u32
type TickDuration = Duration<u32, 1, 1_000>; // Base frequency 1kHz, storage u32

// Wraps a Ticker reference and manages timer state for polling.
pub struct TimerWrapper<'a> {
    // Store start time and duration as raw ticks (u32)
    start_ticks: u32,
    duration_ticks: u32,
    ticker: &'a Ticker,
}

impl<'a> TimerWrapper<'a> {
    // Creates a new timer that will be ready after the specified `duration`.
    pub fn new(duration: TickDuration, ticker: &'a Ticker) -> Self {
        let start_ticks = ticker.now_ticks();
        let duration_ticks = duration.ticks();
        //hprintln!("TimerWrapper::new - StartTicks: {}, DurationTicks: {}", start_ticks, duration_ticks);
        Self {
            start_ticks,
            duration_ticks,
            ticker,
        }
    }

    // Checks if the elapsed time since creation has reached or passed the duration,
    // correctly handling the 16-bit timer wrap-around.
    pub fn is_ready(&self) -> bool {
        let current_ticks = self.ticker.now_ticks(); // Get current raw ticks (0-65535)

        // Calculate elapsed time using wrapping subtraction.
        let elapsed_ticks = current_ticks.wrapping_sub(self.start_ticks);

        //hprintln!("TimerWrapper::is_ready - NowTicks: {}, StartTicks: {}, Elapsed: {}, Duration: {}",
        //    current_ticks, self.start_ticks, elapsed_ticks, self.duration_ticks);

        // Compare elapsed time with the required duration.
        elapsed_ticks >= self.duration_ticks
    }
}

// Keeps track of time using TIM2 configured for millisecond ticks (1kHz).
pub struct Ticker {
    timer: CounterMs<TIM2>,
}

impl Ticker {
    // Creates a new Ticker, configuring and starting TIM2.
    pub fn new(tim2: TIM2, clocks: &stm32f1xx_hal::rcc::Clocks) -> Self {
        let mut timer = tim2.counter_ms(clocks);
        // Start the timer to free-run up to its maximum 16-bit value (0xFFFF = 65535)
        let _ = timer.start(65535_u32.millis()); // Use ExtU32 here for HAL compatibility
        //hprintln!("Ticker::new - Configured TIM2 with CounterMs (1kHz), free-running to 65535.");
        Self { timer }
    }

    // Returns the current time as a fugit::Instant<u32, ...>
    // Note: The underlying value wraps at 65535, not u32::MAX.
    pub fn now(&self) -> TickInstant {
        self.timer.now()
    }

    // Returns the current raw timer count (milliseconds 0-65535) as a u32.
    // This is preferred for manual wrap-around calculations.
    pub fn now_ticks(&self) -> u32 {
        self.timer.now().ticks()
    }
}

// Helper function to create u32-based durations
pub fn ms(milliseconds: u32) -> TickDuration {
    // Use ExtU32 trait method
    milliseconds.millis()
}