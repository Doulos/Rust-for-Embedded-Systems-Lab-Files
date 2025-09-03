use embedded_hal::digital::v2::OutputPin;
//use cortex_m_semihosting::hprintln;

use core::sync::atomic::{AtomicBool, Ordering};

// Import necessary time-related types and utilities.
use crate::time::{ms, Ticker, TimerWrapper};

// Import channel receiver and button event types.
use crate::{
    channel::Receiver,
    buttons_sm::ButtonEvent,
};

// Defines the possible states of the fan state machine.
enum FanState<'a> {
    Init,
    Cooling(TimerWrapper<'a>),
    Halted,
}

// Manages the state machine for controlling a fan.
pub struct FanStateMachine<'a, PIN>
where
    PIN: OutputPin<Error = core::convert::Infallible>,
{
    // The current state of the fan state machine.
    state: FanState<'a>,
    // A shared atomic boolean to signal an abort condition.
    abort_signal: &'static AtomicBool,
    // A channel receiver to get restart events
    restart_receiver: Receiver<'a, ButtonEvent>,
    // The output pin connected to the fan control.
    fan: PIN,
    // A reference to the system ticker for timing.
    ticker: &'a Ticker,
    // Timer to control the polling frequency of the state machine.
    poll_timer: TimerWrapper<'a>,
}

impl<'a, PIN> FanStateMachine<'a, PIN>
where
    PIN: OutputPin<Error = core::convert::Infallible>,
{
    // Creates a new FanStateMachine instance.
    pub fn new(
        ticker: &'a Ticker,
        abort_signal: &'static AtomicBool,
        fan: PIN,
        restart_receiver: Receiver<'a, ButtonEvent>,
    ) -> Self {
        FanStateMachine {
            // Start in the Init state.
            state: FanState::Init,
            abort_signal,
            restart_receiver,
            fan,
            ticker,
            // Initialise the poll timer to trigger immediately on the first poll.
            poll_timer: TimerWrapper::new(ms(0), ticker), // or 0_u32.millis()
        }
    }

    // Polls the fan state machine to update its state based on time, signals, and events.
    pub fn poll(&mut self) {
        // Only proceed if the poll timer has expired.
        if !self.poll_timer.is_ready() {
            return;
        }

        // Match the current state to determine the next action.
        match self.state {
            // In Init state, turn the fan on and transition to Cooling.
            FanState::Init => {
                //hprintln!("FanState::Init");
                // Turn the fan on
                self.fan.set_low().unwrap();
                // Start a 10-second timer for the Cooling state.
                self.state = FanState::Cooling(TimerWrapper::new(ms(10000), self.ticker)); // or 10000_u32.millis()
            }
            // In Cooling state, check for abort signal or timer expiry.
            FanState::Cooling(ref timer) => {
                //hprintln!("FanState::Cooling"); // Reduce noise maybe
                // Check if the external abort signal is set.
                let is_aborted = self.abort_signal.load(Ordering::Relaxed);
                // Transition to Halted if aborted or the cooling timer finished.
                if is_aborted || timer.is_ready() {
                    //hprintln!("Cooling finished or aborted.");
                    self.state = FanState::Halted;
                    // Clear any potentially queued restart events.
                    self.restart_receiver.receive();
                }
            }
            // In Halted state, turn the fan off and wait for a restart event.
            FanState::Halted => {
                //hprintln!("FanState::Halted"); // Reduce noise maybe
                // Turn the fan OFF
                self.fan.set_high().unwrap();
                // Check the abort signal again.
                let is_aborted = self.abort_signal.load(Ordering::Relaxed);

                // If a button press occurred and not aborted, transition back to Init.
                if (self.restart_receiver.receive() == Some(ButtonEvent::Pressed)) && !is_aborted {
                     //hprintln!("Restarting fan sequence.");
                    self.state = FanState::Init;
                }
            }
        }
        // Reset the poll timer for the next polling interval (e.g., 500ms).
        self.poll_timer = TimerWrapper::new(ms(500), self.ticker); // or 500_u32.millis()
    }
}