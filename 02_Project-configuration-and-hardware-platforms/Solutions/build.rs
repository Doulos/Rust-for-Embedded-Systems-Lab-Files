
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Get the directory where Cargo should place output artifacts
    let out_dir = env::var("OUT_DIR").unwrap();
    let out_path = PathBuf::from(out_dir);

    // Path to the delay_cycles.o file
    let delay_cycles_file = out_path.join("delay_cycles.o");

    // Assemble the ARM assembly file into an object file
    Command::new("arm-none-eabi-as")
        .args(["-mcpu=cortex-m0", "-o", delay_cycles_file.to_str().unwrap() , "delay_cycles.S"])
        .status()
        .expect("Failed to assemble ARM assembly file");

    // Tell Cargo to rerun the build script if `delay.s` changes
    println!("cargo:rerun-if-changed=delay_cycles.S");

    // Link the object file
    println!("cargo:rustc-link-arg={}", delay_cycles_file.to_str().unwrap());
}
