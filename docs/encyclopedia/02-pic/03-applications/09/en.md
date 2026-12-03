# LCD drivers: JHD and PCF8574

JHD native I2C: write address 0x7C, command control 0x80, data control 0x40. PCF8574 backpack drives RS/E/D4–D7 via an expander, two nibbles per byte. They are not interchangeable. RUSTPIC text was observed on Proteus with the JHD software driver. PCF uses MSSP and a different address. Check actual mapping, address and ACK. LCD command 1 clears, 128 selects row 1, 192 row 2.

<!-- practical-notes -->

JHD init example: command(56), command(8), command(1), command(6), command(12), command(128). Then character(82) → R. ASCII 48..57 digits, 42 *, 35 #. PCF8574 mapping assumes P0 RS, P1 RW, P2 E, P3 backlight; hardware may differ. PCF and A variants have different address ranges. Check device properties.
