# Memory limits and safety

Backend uses paged flash on classic profiles; 80 variable slots in bank zero and shared scratch RAM. Compiler rejects immutable assignment, some invalid expressions and recursion. Full Rust memory safety is not provided. Raw register writes can create electrical hazards; check direction and wiring. Fixed-size byte arrays and structs with byte fields are supported. References, modules, interrupts, general u16/u32, ownership and debugger are not supported. Passing compiler tests does not prove hardware correctness.

<!-- practical-notes -->

Common mistake: v2 can use target flash with page-selection overhead. A Rust library compiling on a PC does not imply it works on PIC. RustPIC intrinsics are lowered by its own backend, not C or std. Verification layers: AST/encoder unit tests → HEX execution model → Proteus → physical PIC. Stable release needs all layers.
