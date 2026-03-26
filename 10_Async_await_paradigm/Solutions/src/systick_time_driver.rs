use core::cell::Cell;

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m::peripheral::SYST;
use cortex_m_rt::exception;
use critical_section::Mutex;
use embassy_time_driver::{AlarmHandle, Driver};
use portable_atomic::{AtomicBool, AtomicU64, Ordering};

const TICK_HZ: u32 = 1_000;
const ALARM_DISARMED: u64 = u64::MAX;

#[derive(Clone, Copy)]
struct AlarmState {
    allocated: bool,
    timestamp: u64,
    callback: Option<fn(*mut ())>,
    ctx: usize,
}

impl AlarmState {
    const fn new() -> Self {
        Self {
            allocated: false,
            timestamp: ALARM_DISARMED,
            callback: None,
            ctx: 0,
        }
    }
}

struct SysTickDriver;
static NOW: AtomicU64 = AtomicU64::new(0);
static INITIALIZED: AtomicBool = AtomicBool::new(false);
// `embassy-time` only needs one alarm for the generic queue in this demo.
static ALARM: Mutex<Cell<AlarmState>> = Mutex::new(Cell::new(AlarmState::new()));

embassy_time_driver::time_driver_impl!(static EMBASSY_TIME_DRIVER: SysTickDriver = SysTickDriver);

pub fn init(mut syst: SYST, core_clock_hz: u32) {
    if INITIALIZED.swap(true, Ordering::AcqRel) {
        return;
    }

    let reload = core_clock_hz / TICK_HZ;
    assert!(reload > 0);
    assert!(reload <= 0x01_00_00_00);

    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(reload - 1);
    syst.clear_current();
    syst.enable_interrupt();
    syst.enable_counter();
}

#[exception]
fn SysTick() {
    let now = NOW.fetch_add(1, Ordering::AcqRel) + 1;

    let mut callback = None;
    let mut ctx = 0usize;

    critical_section::with(|cs| {
        let mut alarm = ALARM.borrow(cs).get();
        if alarm.timestamp != ALARM_DISARMED && now >= alarm.timestamp {
            callback = alarm.callback;
            ctx = alarm.ctx;
            // Disarm before invoking the callback so a reschedule can happen immediately.
            alarm.timestamp = ALARM_DISARMED;
            ALARM.borrow(cs).set(alarm);
        }
    });

    if let Some(callback) = callback {
        callback(ctx as *mut ());
    }
}

impl Driver for SysTickDriver {
    fn now(&self) -> u64 {
        NOW.load(Ordering::Acquire)
    }

    unsafe fn allocate_alarm(&self) -> Option<AlarmHandle> {
        critical_section::with(|cs| {
            let mut alarm = ALARM.borrow(cs).get();
            if alarm.allocated {
                None
            } else {
                alarm.allocated = true;
                ALARM.borrow(cs).set(alarm);
                Some(AlarmHandle::new(0))
            }
        })
    }

    fn set_alarm_callback(&self, _alarm: AlarmHandle, callback: fn(*mut ()), ctx: *mut ()) {
        critical_section::with(|cs| {
            let mut alarm = ALARM.borrow(cs).get();
            alarm.callback = Some(callback);
            alarm.ctx = ctx as usize;
            ALARM.borrow(cs).set(alarm);
        });
    }

    fn set_alarm(&self, _alarm: AlarmHandle, timestamp: u64) -> bool {
        let now = self.now();
        if timestamp <= now {
            return false;
        }

        critical_section::with(|cs| {
            let mut alarm = ALARM.borrow(cs).get();
            alarm.timestamp = timestamp;
            ALARM.borrow(cs).set(alarm);
        });

        self.now() < timestamp
    }
}
