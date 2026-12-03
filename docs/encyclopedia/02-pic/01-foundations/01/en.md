# PIC16F887 architecture and RustPIC

PIC16F887: 8-bit data, 14-bit instruction words, 8192 flash words, 368 bytes RAM, four register banks, eight hardware return-stack levels. 4 MHz Fosc means 1 MHz instruction cycles, with longer branch instructions. RustPIC parses a limited Rust subset via syn and emits native code. Full ownership, borrow checking, panic and standard library are not implemented.

<!-- practical-notes -->

Harvard architecture separates code and data. W is the working register; STATUS carries flags and bank selection; TRIS controls direction. CALL pushes a return address; RETURN pops it. Compiler emits reset vector 0x0000, interrupt vector 0x0004 and configuration words; unused interrupt vector traps.

Check: 1000 single-cycle instructions at 4 MHz? 1 ms excluding extra branch cycles.
