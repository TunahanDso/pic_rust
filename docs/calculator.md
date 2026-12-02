# Experiment 4 validation application

Input is `a*b#`, where * denotes addition per the lab sheet (not multiplication). Up to two digits per operand; one or two allowed, including leading zeros. `#` executes. Malformed order, invalid buttons and multiple simultaneous keys produce INVALID INPUT; third digit produces MAX 2 DIGITS. Warnings remain nominally 1 s, result on row 2 for nominally 3 s, then clear/restart. Result range 0..198 fits u8. Keypad uses RD0..3 columns and RD4..7 externally pulled-down rows. Layout 1 2 3 /; 4 5 6 X; 7 8 9 -; * 0 # +; fourth column rejected. One column driven at a time; double scan with press/release debounce. MSSP on RC3/RC4 uses 0x70 write address, conventional PCF8574 mapping. Bus timeout or NACK halts (no recovery/UI diagnostic). Test in Proteus before physical hardware. The lab explicitly calls for C coding; submit a separate C reference implementation unless the instructor approves an alternative. This alpha is a compiler subset and validation application, not a complete Rust implementation.

`cargo run -- examples/calculator/main.rs calculator.hex`

Manual cases: 12*56# -> 68; 99*99# -> 198; 0*0# -> 0; 356 -> MAX 2 DIGITS; * or 12## -> INVALID INPUT. Single-key interaction, release each key. Verify 1s/3s display and reset. Proteus LCD mapping, clock configuration and real key wiring must be verified.
