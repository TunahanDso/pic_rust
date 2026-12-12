# TRS-CH-004 — Claude EEPROM and hexadecimal display

Frozen original.c at 2a53a28. Real XC8 4.00 / PIC16Fxxx DFP 1.9.176,
run 49029259374, artifact 16640545438: every optimization level
compiled, no source changes.

| Optimization | Program words | Data bytes |
|---|---:|---:|
| O0 | 207 | 10 |
| O1 | 191 | 10 |
| O2 | 178 | 10 |
| O3 | 166 | 9 |
| Os | 166 | 9 |

This is compile acceptance, not native runtime or hardware acceptance.
At a 4 MHz external oscillator, internal Timer0 clock Fosc/4 and
prescale 256, an overflow nominally takes 65.536 ms, 15 overflows
983.04 ms (ignoring initial write inhibit/latency). Counter is modulo
256; display is hexadecimal, not decimal. An erased 0xff EEPROM byte
yields 0 on first boot; EEPROM contains only the boot increment, not
elapsed seconds. LED toggles each 15 overflows, full period 1.96608 s.
RC0 ^= 1 is a port read-modify-write operation, not a separate latch.
Configuration words must be compared before performance comparisons.
EEPROM write completion, reset during write, retention and physical
endurance need separately defined tests; this source is not a robust
persistent elapsed-time clock.

RustPIC gaps: persistent EEPROM HAL and simulator model; byte shared
static ISR policy; safe GPIO bit operations inside IRQ, independent
interrupt initialization; byte logical shifts (new candidate).
Existing const-table optimizer, byte arithmetic, Timer0 support are
reusable, not challenge-specific. Source-equivalent Rust port not yet
implemented. No physical hardware test.

General compiler work: literal byte logical shifts 0..7 (including
SWAPF + mask at shift 4), inference and conservative right-shift
range proof for table accesses. Candidate tests at 6dfb7e8 cover
all 4096 byte/count/direction cases, 256 nested expression inputs,
256 table accesses and rejected invalid counts/types. CI 49029458298
pending at time of this entry. Do not equate candidate tests with
verified results.
