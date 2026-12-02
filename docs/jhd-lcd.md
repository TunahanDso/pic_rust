# Proteus 8 JHD LCD calculator

Build: `cargo run --release -- examples/calculator_jhd/main.rs calculator_jhd.hex`.

Uses the GPIO/open-drain software I2C sequence demonstrated by the user's JHD probe in Proteus 8. Hardware MSSP is disabled. RC3=SCL, RC4=SDA, external 4.7k pullups, JHD write address 0x7C (7-bit 0x3E). Command control 0x80 and data control 0x40. On boot displays RUSTPIC READY for approximately one second then clears. The original PCF8574 calculator is unchanged; the MSSP diagnostic remains available separately.

Keypad: RD0..3 columns, RD4..7 rows with pull-downs. Tap and release each key; stable press/release debounce. First three columns map to 1..9, *, 0, #; fourth column invalid. '*' means addition, '#' evaluates. Test 12*56# => 68, 99*99# => 198, 123 => MAX 2 DIGITS, * => INVALID INPUT. Result held approximately 3 s, warnings 1 s, plus LCD transfer overhead.

Status: user observed RUSTPIC on JHD probe in Proteus, with RD3 high. The integrated calculator has not yet been tested in Proteus. Existing independent regression model covers PCF8574/MSSP only, not GPIO I2C. Bus errors halt and indicate RD0 (stuck) or RD1 (NACK); do not press keys during fault diagnosis.
