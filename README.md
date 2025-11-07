# ESP32-C3 template

Basics to get started on working with the ESP32-C3 microcontroller and
[RTIC](https://rtic.rs/2/book/en/). This repository contains a setup for a simple program and some
basic examples on how to leverage the peripherals on the ESP. See the
[official repository](https://github.com/esp-rs/esp-hal) for more.

This repository also contains the feature-complete reference version of the program (tap-tempo-{version}).

If you're new here, check out the [software requirements](#software-requirements) at the bottom.

## Flashing and running programs and examples

ESP32-C3 programs can be run on the target device as follows.

```sh
# Run an example from the examples directory
cargo embed --example blinky --release

# Run your program, defined at src/bare_metal_app.rs
cargo embed --release --bin bare-metal-app

# Run your program, defined at src/rtic-app.rs
cargo embed --release --bin rtic-app

# Run the reference example (replace version number if necessary)
cargo flash --release --path tap-tempo-v0.1.0
```

## Checking your code and tools

```sh
# Check the program for syntactic correctness (much faster than build / run)
cargo check

# Format your code
cargo fmt

# Lint
cargo clippy
```

## Software requirements

Software components needed for running the examples (**Already satisfied on course VMs**):

- `PuTTY` or similar for monitoring the serial on the examples that use it
- `probe-rs-tools` for flashing and debugging the target
- A Rust toolchain from the `stable` channel (<https://rustup.rs/>).

We flash these examples using `cargo embed`, cargo-subcommand. Obtain the tools by running the
following commands according to advice at [probe-rs](https://probe.rs/) site (**Already done on the
course VM**):

1. `curl --proto '=https' --tlsv1.2 -LsSf
   https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh`
2. Setup udev rules for probe-rs: <https://probe.rs/docs/getting-started/probe-setup/>
3. Refresh udev rules `sudo udevadm control --reload-rules && sudo udevadm trigger`

## See also other supplementary documentation

- [Connecting to the device serial port via USB (FTDI chip required)](./doc/FT2232H%20Serial.md)
- [Using WSL with USB](./doc/USB%20on%20WSL.md)
- [Real-time Transfer (RTT)](./doc/Real-time%20Transfer.md)
