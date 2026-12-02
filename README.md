# RustPIC

Experimental Rust-subset compiler targeting PIC16F887. Direct native PIC16 machine instructions and Intel HEX, no C compiler. Not full Rust or a rustc backend.

## 0.1.0-alpha.1

`cargo test`

`cargo run -- examples/calculator/main.rs calculator.hex`

Examples: blink, arithmetic, keypad_scan, lcd, calculator. Explicit u8 locals, mutability, wrapping arithmetic, conditions, loops, nonrecursive native subroutines, selected SFR intrinsics, XT 4 MHz, page zero only. Calculator follows the Experiment 4 addition protocol. No Proteus or silicon verification yet. See docs/calculator.md, docs/functions.md, docs/language.md. Cargo examples are disabled because these inputs use compiler intrinsics.
