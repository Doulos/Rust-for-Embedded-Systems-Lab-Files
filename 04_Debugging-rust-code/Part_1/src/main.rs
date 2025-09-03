#![no_main]
#![no_std]

use cortex_m_rt::entry;
use stm32f1xx_hal as _;

//[TODO 1.2] Comment out this use clause.
use panic_halt as _;

//[TODO 1.2] Add a use clause to include the PanicInfo structure from the core::panic module.

// [TODO 1.1] Add a use clause to include both the `dbg`, `debug` and `hprintln` macros from the cortex_m_semihosting crate.

//[TODO 1.2] Create a used defined panic handler printing a panic message of your choice and executing
//the debug::exit(debug::EXIT_FAILURE) statement to cleanly terminate the QEMU session.

#[entry]
fn main() -> ! {

    let user = "Ferris";
    let quote = "Life moves pretty fast";
    
    for iterations in 0.. 10 {
        //[TODO 1.1] using the `dbg!()` macro print-out the value of the `iterations` variables.

        //[TODO 1.1] Using the `hprintln!()` macro and the existing variables `user` and `quote`, generate the semi-hosted message: "Ferris says: Life moves pretty fast." 
    }

    //[TODO 1.2] Call the panic macro indicating that something has gone wrong.

  
    loop { }
}
