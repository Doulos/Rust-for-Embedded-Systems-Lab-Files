use fugit::ExtU32;
use embedded_hal::digital::v2::OutputPin;
use core::convert::Infallible;
use core::sync::atomic::{AtomicBool, Ordering};

//use cortex_m_semihosting::hprintln;

use crate::{
    channel::Receiver,
    time::{Ticker, TimerWrapper},
    buttons_sm::ButtonEvent,
};

#[derive(Clone, Copy, Debug)]
pub enum SafetyStateMachineState {
    Init,
    EventLogging,
    LockDown,
}

// Add generic parameters for the LED pins with OutputPin trait bounds
pub struct SafetyStateMachine<'a, LED1PIN, LED2PIN, LED3PIN>
where
    LED1PIN: OutputPin<Error = Infallible>,
    LED2PIN: OutputPin<Error = Infallible>,
    LED3PIN: OutputPin<Error = Infallible>,
{
    state: SafetyStateMachineState,
    failure_count: u8,
    abort_signal: &'static AtomicBool,
    incr_receiver: Receiver<'a, ButtonEvent>,
    reset_receiver: Receiver<'a, ButtonEvent>,
    ticker: &'a Ticker,
    poll_timer: TimerWrapper<'a>,
    led1: LED1PIN,
    led2: LED2PIN,
    led3: LED3PIN,
}

// Update the implementation block with the generic parameters
impl<'a, LED1PIN, LED2PIN, LED3PIN> SafetyStateMachine<'a, LED1PIN, LED2PIN, LED3PIN>
where
    LED1PIN: OutputPin<Error = Infallible>,
    LED2PIN: OutputPin<Error = Infallible>,
    LED3PIN: OutputPin<Error = Infallible>,
{
    pub fn new(
        ticker: &'a Ticker,
        abort_signal: &'static AtomicBool,
        led1: LED1PIN,
        led2: LED2PIN,
        led3: LED3PIN,
        incr_receiver: Receiver<'a, ButtonEvent>,
        reset_receiver: Receiver<'a, ButtonEvent>,
    ) -> Self {
        SafetyStateMachine {
            state: SafetyStateMachineState::Init,
            failure_count: 0,
            abort_signal,
            incr_receiver,
            reset_receiver,
            ticker,
            poll_timer: TimerWrapper::new(0_u32.millis(), ticker),
            led1,
            led2,
            led3,
        }
    }

    pub fn poll(&mut self) {
        if !self.poll_timer.is_ready() {
            return;
        }

        // State machine logic
        match self.state {
            SafetyStateMachineState::Init => {
                //hprintln!("SafetyStateMachineState::Init");
                // Reset failure count and abort signal
                self.failure_count = 0;
                self.abort_signal.store(false, Ordering::Relaxed);

                // Turn off all LEDs when in Init state
                self.led1.set_high().unwrap();
                self.led2.set_high().unwrap();
                self.led3.set_high().unwrap();

                // Check for the first increment press
                if let Some(ButtonEvent::Pressed) = self.incr_receiver.receive() {
                    self.failure_count += 1;

                    // Turn on LED1 on first press
                    self.led1.set_low().unwrap();
                    self.state = SafetyStateMachineState::EventLogging;
                }
            }
            SafetyStateMachineState::EventLogging => {
                //hprintln!("SafetyStateMachineState::EventLogging");
                // Check for subsequent increment presses
                if let Some(ButtonEvent::Pressed) = self.incr_receiver.receive() {
                    self.failure_count += 1;

                    // Control LEDs based on failure count
                    if self.failure_count == 2 {
                        self.led2.set_low().unwrap();
                    } else if self.failure_count >= 3 {
                        // Handles count 3 and any count above 3
                        self.led3.set_low().unwrap();
                        self.state = SafetyStateMachineState::LockDown;
                    }
                }
            }
            SafetyStateMachineState::LockDown => {
                //hprintln!("SafetyStateMachineState::LockDown");
                // Send abort signal
                self.abort_signal.store(true, Ordering::Relaxed);

                // Check for reset press to return to Init
                if let Some(ButtonEvent::Pressed) = self.reset_receiver.receive() {
                    self.state = SafetyStateMachineState::Init;
                    // Clearing spurious events
                    self.reset_receiver.receive();
                    self.incr_receiver.receive();
                }
            }
        }
        // Reset the timer for the next 500ms interval
        self.poll_timer = TimerWrapper::new(500_u32.millis(), self.ticker);
    }
}