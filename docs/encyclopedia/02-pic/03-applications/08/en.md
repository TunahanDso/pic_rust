# I2C: open drain, address and ACK

RC3 pin 18 SCL, RC4 pin 23 SDA; individual 4.7k pull-ups. Software I2C uses a zero PORTC latch and TRISC 0 to drive LOW, 1 to release. START: SDA falls with SCL high; STOP: SDA rises with SCL high. Eight bits then ACK low on the ninth clock. JHD 7-bit 0x3E → write 0x7C. Current PCF8574A model: 0x38 → 0x70; hardware addresses can vary. This is the JHD diagnostic firmware; do not press keypad keys.

<!-- practical-notes -->

Transaction example: START → 0x7C → ACK → 0x80 → ACK → 0x01 → ACK → STOP clears JHD. Send MSB first. Shift the 7-bit address left; low bit selects write/read. Idle is HIGH with pull-ups; never drive HIGH against a low device. Handle SCL timeout. Probe indicators: RD0 bus stuck, RD1 NACK, RD3 complete.
