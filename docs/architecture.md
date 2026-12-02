# Architecture

Rust syntax (syn) -> validated restricted AST -> PIC16 instruction words -> Intel HEX.

The initial prototype recognizes only the canonical GPIO toggle loop. It does not implement Rust type checking, ownership, ABI, interrupts, delay, or configuration words. The loop toggles RD0 rapidly, not at visible LED blink speed. Do not connect to hardware until configuration and electrical validation are complete.

Next: explicit IR, device definitions, instruction encoder, reset/configuration words, delay, general GPIO, control flow, tests against an independent assembler, Proteus, and physical PIC. Calculator follows with keypad and I2C LCD drivers.
