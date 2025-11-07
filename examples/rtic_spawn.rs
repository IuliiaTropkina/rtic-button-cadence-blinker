//! Spawn a software task using RTIC
//!
//! While the main job of RTIC is to configure and coordinate the execution of hardware dispatchers
//! ("interrupts"), RTIC allows delegation of tasks to software interrupts. Software interrupts are
//! scheduled by hardware tasks such as `fn button` in this example, and executed later, when there
//! are no higher priority tasks in-flight.
//!
//! ```sh
//! # Run on target
//! cargo embed --example rtic_spawn
//! ```

#![cfg(all(feature = "firmware", target_arch = "riscv32"))] 
#![no_std]
#![no_main]

// Bring in panic handler
use panic_rtt_target as _;

#[rtic::app(device = esp32c3, dispatchers = [FROM_CPU_INTR0])]
mod app {
    use rtt_target::{rprintln, rtt_init_print};

    use esp_hal::{
        self as _,
        gpio::{Event, Input, InputConfig, Pull},
    };

    #[shared]
    struct Shared {}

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
        let peripherals = esp_hal::init(esp_hal::Config::default());

        // Configure the ESP to fire an interrupt when the button is pressed
        let config = InputConfig::default().with_pull(Pull::Up);
        let mut button = Input::new(peripherals.GPIO9, config);
        button.listen(Event::FallingEdge);

        (Shared {}, Local { button })
    }

    /// The `button` task dispatches a software task
    #[task(binds = GPIO, local = [button])]
    fn button(cx: button::Context) {
        rprintln!("button pressed");
        cx.local.button.clear_interrupt();
        software_task::spawn().unwrap();
    }

    /// This is a task dispatched via software interrupt
    ///
    /// Note that you will need to have declared a CPU interrupt such as `FROM_CPU_INTR0` in the
    /// list of dispatchers in RTICs app definition at the top of this module.
    #[task]
    async fn software_task(_cx: software_task::Context) {
        rprintln!("this is from another task");
    }
}
