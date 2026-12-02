# Architecture

Rust syntax (syn) -> restricted operations IR -> PIC16 instruction encoder -> Intel HEX. Device layer handles selected SFRs, bank selection, reset, interrupt trap and configuration words. The first page is the only supported program region. Delay calls are expanded statically, with a shared delay subroutine. No Rust type checking or ownership semantics, general variables, function calls or interrupts yet. Next: independent assembler comparison, verified CI, hardware simulation, compact delay lowering, general GPIO and arithmetic/control flow.
