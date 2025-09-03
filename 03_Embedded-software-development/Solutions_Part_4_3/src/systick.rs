use core::ptr::{read_volatile, write_volatile};

/// Representation of the SysTick registers.
/// The layout of this structure matches the memory-mapped hardware registers.
// [TODO 3.2] Define the SysTick public struct
#[repr(C)]
pub struct SysTick {
    /// Control and Status Register (CSR)
    pub csr: u32,
    /// Reload Value Register (RVR)
    pub rvr: u32,
    /// Current Value Register (CVR)
    pub cvr: u32,
    /// Calibration Value Register (CALIB)
    pub calib: u32,
}

impl SysTick {
    // Base memory address for the SysTick registers.
    // According to the Cortex-M documentation, SysTick registers start at 0xE000_E010.
    const SYSTEM_TIMER_BASE_ADDRESS: u32 = 0xE000_E010;
    const SYSTICK_COUNT_FLAG: u32 = 1 << 16;

    // Returns a mutable reference to the SysTick registers.
    //
    // This function uses an unsafe block to cast the base address to a mutable reference.
    // It assumes that the SysTick registers are correctly mapped in memory and that only
    // one mutable reference exists.
    pub fn new() -> &'static mut Self {
        unsafe { &mut *(Self::SYSTEM_TIMER_BASE_ADDRESS as *mut Self) }
    }

    // Sets the reload value for the SysTick timer.
    //
    // When the timer counts down to 0, it will automatically reload this value.
    pub fn set_reload_value(&mut self, value: u32) {
        // Write the given reload value to the Reload Value Register (RVR).
        // [TODO 3.2] Load the value argument into the rvr register of the SysTick struct]
        unsafe { write_volatile(&mut self.rvr, value) };
    }

    // Enables the SysTick timer with a specific configuration:
    // - Uses the processor clock.
    // - Disables the interrupt on reaching zero.
    // - Starts the counter.
    pub fn enable(&mut self) {
        // Define bit masks for the Control and Status Register (CSR):
        // [TODO 3.2] Set the CSR to enable the timer with the processor clock and no exception
        const CSR_ENABLE: u32 = 1 << 0; // Bit 0: Counter enable.
        const CSR_TICKINT: u32 = 1 << 0; // Bit 1: Tick interrupt (0 = disabled).
        const CSR_CLKSOURCE: u32 = 1 << 2; // Bit 2: Clock source (1 = processor clock).

        // Combine the required bits:
        // Enable the counter and select the processor clock.
        // Note: We intentionally leave CSR_TICKINT as 0 to disable interrupts.
        let csr_value = CSR_ENABLE | CSR_CLKSOURCE | CSR_TICKINT;

        // Write the configuration to the CSR using a volatile write.
        unsafe { write_volatile(&mut self.csr, csr_value) };
    }

    // Reads the current value of the SysTick counter.
    //
    // This value is taken from the Current Value Register (CVR).
    pub fn get_current_value(&self) -> u32 {
        // Perform a volatile read to get the current timer count.
        unsafe { read_volatile(&self.cvr) }
    }

    // Returns true if the terminal count is reached
    pub fn terminal_count(&self) -> bool {
        // [TODO 3.2] Read the count flag of the CSR and return `true` if it is set
        unsafe { (read_volatile(&self.csr) & Self::SYSTICK_COUNT_FLAG) != 0 }
    }
}
