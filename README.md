# RustPIC

Experimental Rust-subset compiler for PIC16F887; emits native PIC16 instructions and Intel HEX directly, without C. Not a full Rust compiler or rustc backend.

## v0.0.2
`cargo test` and `cargo run -- examples/blink/main.rs blink.hex`.

Accepts one `fn main()` with a loop containing `gpio_high()`, `gpio_low()` and `delay_ms(1..=1000)` literal calls in arbitrary order within page capacity. RD0 only, XT 4 MHz. Emits configuration words and a minimal reset startup. Timing is calculated, not measured. No hardware validation yet; test with a separate LED circuit in Proteus first, not the calculator keypad.

See docs/architecture.md and docs/device.md.
