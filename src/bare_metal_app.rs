//! Example bare metal program. Make it your own by customizing Cargo.toml!
//!
//! Run:
//!
//! `cargo embed --bin bare-metal-app`

#![cfg(all(feature = "firmware", target_arch = "riscv32"))] 
#![no_std]
#![no_main]

// Bring in panic handler
use panic_rtt_target as _;

use esp_hal::{delay::Delay, esp_riscv_rt::entry};
use rtt_target::{rprintln, rtt_init_print};

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!(env!("CARGO_CRATE_NAME"));

    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Set GPIO7 as an output, and set its state high initially.
    let (_, led_pin) = peripherals.GPIO7.split();
    led_pin.set_to_push_pull_output();
    led_pin.set_output_high(true);

    // Initialize the Delay peripheral, and use it to toggle the LED state in a loop.
    let delay = Delay::new();

    let mut i = 0;

    loop {
        i = (i + 1) % 10;
        rprintln!("blink {}", i);

        led_pin.set_output_high(!led_pin.is_set_high());
        delay.delay_millis(500u32);
    }
}
