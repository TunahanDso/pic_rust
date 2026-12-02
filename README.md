# RustPIC

Experimental Rust-subset compiler targeting PIC16F887. Direct native PIC16 instructions and Intel HEX without C. Not a full Rust compiler or rustc backend.

## 0.0.4 — native subroutines

`cargo test`

`cargo run -- examples/blink/main.rs blink.hex`

`cargo run -- examples/arithmetic/main.rs arithmetic.hex`

`cargo run -- examples/keypad_scan/main.rs keypad.hex`

`cargo run -- examples/lcd/main.rs lcd.hex`

Supports explicit u8 locals, mutable assignments, lexical blocks, wrapping arithmetic, bitwise operations, comparisons, conditionals, loops, break, register intrinsics, compact delays, and restricted nonrecursive user functions. XT 4 MHz, first 2048 words only. LCD example is an unverified MSSP/PCF8574A test, not a full calculator. See docs/language.md and docs/functions.md. Examples are inputs to RustPIC, not Cargo host examples. Hardware validation required before deployment.
