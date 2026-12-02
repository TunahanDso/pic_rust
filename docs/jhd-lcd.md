# Proteus 8 JHD LCD variant

Build: `cargo run --release -- examples/calculator_jhd/main.rs calculator_jhd.hex`.

JHD-2X16-I2C uses the AiP31068-style native I2C interface. 7-bit address 0x3E, write byte 0x7C. Command control byte 0x00; character control byte 0x40. No PCF8574 expander or nibble pulse sequence. All PIC/keypad connections unchanged. 4 MHz XT, MSSP 100 kHz. This variant is built in CI but the existing PCF8574 regression model does not verify its display behavior; test in Proteus. The original calculator remains unchanged.
