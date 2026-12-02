# Architecture

Rust syntax (syn) -> validated restricted AST -> typed u8 variable slots / direct symbolic control-flow lowering -> PIC16 instruction encoder -> Intel HEX. This is direct lowering, not a general optimizing IR. Device layer handles selected SFRs, bank selection, reset, interrupt trap and configuration words. First page only. Delay calls use a shared routine and count loops. See language.md for accepted subset. No Rust ownership/type system equivalence, no general function calls. Next: independently tested execution model, reusable functions, I2C and LCD, calculator validation.
