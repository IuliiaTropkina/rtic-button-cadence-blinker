//! Configure an RTIC task bound to `fn button` to fire when the button is pressed.
//!
//! ```sh
//! # Run on target
//! cargo embed --example rtic_button
//! ```

#![cfg(all(feature = "firmware", target_arch = "riscv32"))] 
#![no_std]
#![no_main]

// Bring in panic handler
use panic_rtt_target as _;

#[rtic::app(device = esp32c3)]
mod app {
    use rtt_target::{rprintln, rtt_init_print};

    use esp_hal::{
        self as _,
        gpio::{Event, Input, InputConfig, Pull},
    };

    // The button example requires no resource sharing between tasks
    #[shared]
    struct Shared {}

    // The button "peripheral" is required by one task only, and only for the purposes of clearing
    // the interrupt line.
    #[local]
    struct Local {
        button: Input<'static>,
    }

    #[init]
    fn init(_: init::Context) -> (Shared, Local) {
        // This call is required to configure RTT-based serial output
        rtt_init_print!();

        // Retrieve the program's name from the host's environment at time of compilation
        rprintln!(env!("CARGO_CRATE_NAME"));

        // Obtain an instance of all device peripherals
        //
        // Note how peripheral configuration is handled the same way regardless of whether the
        // program is bare metal or RTIC.
        let peripherals = esp_hal::init(esp_hal::Config::default());

        // Configure the ESP to fire an interrupt when the button is pressed
        let config = InputConfig::default().with_pull(Pull::Up);
        let mut button = Input::new(peripherals.GPIO9, config);
        button.listen(Event::FallingEdge);

        (Shared {}, Local { button })
    }

    #[task(binds = GPIO, local = [button])]
    fn button(cx: button::Context) {
        rprintln!("button pressed");

        // The interrupt line needs to be cleared manually. Neglecting this will cause the interrupt
        // to fire repeatedly, resulting in stack trashing in some cases. Try it :)
        cx.local.button.clear_interrupt();
    }
}
