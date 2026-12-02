# RustPIC

Experimental Rust-subset compiler targeting PIC16F887. Direct native PIC16 instructions and Intel HEX without C. Not a full Rust compiler or rustc backend.

## 0.0.3 — compiler core

`cargo test`

`cargo run -- examples/blink/main.rs blink.hex`

`cargo run -- examples/arithmetic/main.rs arithmetic.hex`

`cargo run -- examples/keypad_scan/main.rs keypad.hex`

Supports explicit u8 locals, mutable assignments, lexical blocks, wrapping arithmetic, bitwise operations, comparisons, conditionals, loops, break, register intrinsics and compact delays. XT 4 MHz, first 2048 words only. Not tested on physical hardware. See docs/language.md. Keypad scanning is a test fixture, not the final calculator. Next: independent simulator/assembler checks, function support, I2C/LCD drivers, calculator and Proteus validation before 0.1.
