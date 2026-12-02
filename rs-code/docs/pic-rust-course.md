# PIC programming with RustPIC

## 01 · PIC16F887 architecture and RustPIC

PIC16F887: 8-bit data, 14-bit instruction words, 8192 flash words, 368 bytes RAM, four register banks, eight hardware return-stack levels. 4 MHz Fosc means 1 MHz instruction cycles, with longer branch instructions. RustPIC parses a limited Rust subset via syn and emits native code. Full ownership, borrow checking, panic and standard library are not implemented.

## 02 · First program: GPIO blink

fn main() is the entry point; loop repeats forever. gpio_high/low are RD0 intrinsics that write the PORTD latch. 500 ms on + 500 ms off ≈ 1 Hz. RD0 pin 19 should toggle in Proteus. Use a 330-ohm series resistor on a real LED. Exercise: change both delays to 250; expect 2 Hz.

## 03 · u8, variables and arithmetic

u8 ranges from 0 to 255. let a:u8=12; is immutable; let mut permits assignment. wrapping_add/sub explicitly wrap modulo 256: 255+1→0. Plain + and - are not supported. Two-digit addition fits in 0–198. Exercise: choose operands whose wrapped result is 0 and update the condition.

## 04 · Conditions, loops and bitwise operations

Supported: if/else, while, loop, break; comparisons == != < >=. Reverse operands for > and <=. & masks, | sets bits, ^ XOR, ! inverts all bits. Logical &&/|| and general bool variables are unsupported. The example blinks three times then stops. Exercise: change the count to five.

## 05 · Functions and hardware stack

Helpers accept zero or one immutable u8 parameter and return unit or a u8 tail expression. CALL/RETURN and W register are used. No recursion or reentrancy; at most seven user call levels with one reserved for delay. Use a local before combining function results in binary expressions. Exercise: call increment with two different inputs.

## 06 · Register access and GPIO

TRISD bit 1=input, 0=output. PORTD writes the latch and reads pin levels. read_reg/write_reg accept only allowed SFR names (PORTC/D, TRISC/D, SSPBUF, SSPCON, SSPCON2, SSPADD, SSPSTAT, PIR1). The compiler emits bank selection. Example: RD0 output, RD4 input with an external pull-down. RD4 high drives RD0 high. Set the latch before enabling output.

## 07 · Matrix keypad and debounce

RD0–RD3 columns, RD4–RD7 rows with individual 10k pull-downs. Drive one column high and leave others as inputs. Set TRISD=255, PORTD=mask, TRISD=!mask; read rows, then release all columns. Confirm press and release after 20 ms. Multiple keys may ghost; designed for single-key input. This example scans; the calculator template includes decoding and debouncing.

## 08 · I2C: open drain, address and ACK

RC3 pin 18 SCL, RC4 pin 23 SDA; individual 4.7k pull-ups. Software I2C uses a zero PORTC latch and TRISC 0 to drive LOW, 1 to release. START: SDA falls with SCL high; STOP: SDA rises with SCL high. Eight bits then ACK low on the ninth clock. JHD 7-bit 0x3E → write 0x7C. Current PCF8574A model: 0x38 → 0x70; hardware addresses can vary. This is the JHD diagnostic firmware; do not press keypad keys.

## 09 · LCD drivers: JHD and PCF8574

JHD native I2C: write address 0x7C, command control 0x80, data control 0x40. PCF8574 backpack drives RS/E/D4–D7 via an expander, two nibbles per byte. They are not interchangeable. RUSTPIC text was observed on Proteus with the JHD software driver. PCF uses MSSP and a different address. Check actual mapping, address and ACK. LCD command 1 clears, 128 selects row 1, 192 row 2.

## 10 · End-to-end calculator

Lab protocol a*b#: * adds, # evaluates. Max two digits; 99+99=198. State machine handles both operands, errors and result. Characters appear after release. Warnings about 1 s, result 3 s. JHD example uses software I2C. Tests: 12*56#→68; 99*99#→198; 0*0#→0; 123→MAX 2 DIGITS; *→INVALID INPUT. Integrated calculator and real hardware still require separate verification.

## 11 · Memory limits and safety

Backend limited to the first 2048 program words; 80 variable slots in bank zero and shared scratch RAM. Compiler rejects immutable assignment, some invalid expressions and recursion. Full Rust memory safety is not provided. Raw register writes can create electrical hazards; check direction and wiring. Arrays, references, modules, interrupts, general u16/u32, ownership and debugger are not supported. Passing compiler tests does not prove hardware correctness.
