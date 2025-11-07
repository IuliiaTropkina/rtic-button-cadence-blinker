//! Blink a led
//!
//! This assumes that a LED is connected to the pin assigned to `led`. The hardware led on ESP32-C3
//! Rust DevKit is bound to GPIO7. Some ESP32-C3 devkits have the led on another pin.
//!
//! Run on target:
//!
//! cargo embed --example blinky

#![cfg(all(feature = "firmware", target_arch = "riscv32"))] // esp32c3 is RISC-V, not ARM
#![no_std]
#![no_main]

// Bring in a panic handler from a library
//
// Every Rust program requires a panic handler, which is a special function that gets called when
// any unhandled error is encountered.
use panic_rtt_target as _;

use esp_hal::{delay::Delay, esp_riscv_rt::entry};
use rtt_target::{rprintln, rtt_init_print};

// This is a very basic bare metal program. The [`esp_riscv_rt::entry`] macro is used to transform
// the main function into a platform-specific program entry point.
#[entry]
fn main() -> ! {
    // This call is required to configure RTT-based serial output
    rtt_init_print!();

    // Retrieve the program's name from the host's environment at time of compilation
    rprintln!(env!("CARGO_CRATE_NAME"));

    // Obtain an instance of all device peripherals
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Split off the pin connected to the led
    let (_, led_pin) = peripherals.GPIO7.split();

    // Set GPIO7 as an output, and set its state high initially.
    led_pin.set_to_push_pull_output();
    led_pin.set_output_high(true);

    // Initialize the Delay peripheral, and use it to toggle the LED state in a loop.
    let delay = Delay::new();

    let mut i = 0;

    loop {
        // Count from 0..=9 and repeat
        i = (i + 1) % 10;
        rprintln!("blink {}", i);

        // Invert led state
        led_pin.set_output_high(!led_pin.is_set_high());

        delay.delay_millis(500u32);
    }
}
