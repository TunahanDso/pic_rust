# Proteus and hardware validation

Load the new HEX into PIC16F887 Program File and set 4 MHz. Verify RD0 with blink first. LCD uses RC3=SCL, RC4=SDA and two 4.7k pull-ups. JHD and PCF8574 protocols differ. Proteus Demo may not authorize custom VSM designs. Real hardware needs power, ground, MCLR, oscillator, 100 nF bypass and a compatible programmer; open RS Programmer to flash the chip.

<!-- practical-notes -->

Isolation sequence
1. If blink fails, check program file, clock, reset, power.
2. If blink works but LCD is blank, check address, protocol, pull-ups and SDA/SCL.
3. If LCD works but keypad does not, check RD0–3/RD4–7 order and resistors.
4. Hold and release keys for more than 20 ms; input is processed on release.
5. Complete boundary/error tests. Simulation is not a complete electrical model.
