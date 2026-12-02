# PIC16 encoder

The encoder models all 35 classic mid-range instruction mnemonics, using canonical encodings. File operands are seven bits; bank selection is explicit. CALL/GOTO operands are eleven bits; page selection is explicit. No automatic bank/page allocation yet. Representative unit tests are not independent assembler verification. CI builds the compiler and emits the experimental GPIO HEX; it is not hardware-ready.
