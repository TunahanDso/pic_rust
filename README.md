# RustPIC

Experimental Rust-subset compiler for PIC16F887. Native PIC instructions and Intel HEX, without C. Not a full Rust compiler.

Run `cargo test` and `cargo run -- examples/blink/main.rs blink.hex`. Initial prototype supports only the exact GPIO loop example. Hardware timing and configuration remain unverified.
