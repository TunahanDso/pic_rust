# TRS-CH-005 — Claude real-time stopwatch

Frozen source: controller.c (ee006e3). Do not modify to make a benchmark pass.
XC8 compile, native RustPIC port, matched config, measured code size,
and physical execution are separate milestones. No CH-005 result yet.

## Independent behavior oracle

At XT 4 MHz, instruction clock 1 MHz, PR2=249, prescale 4,
postscale 1: 1000 cycles per Timer2 period; 4-digit scan 250 Hz,
10 periods per BCD increment. Counter wraps 99.99 -> 00.00.
UART SPBRG=25, BRGH=1, BRG16=0: 104 cycles/bit, 1040 cycles/frame.
Software RX ring has seven usable entries. Commands s/r/b. Stop emits
T SS.cc\r\n; best query emits B SS.cc\r\n only when best != 0xffff.
Start increments on the same tick; stop snapshots before increment.
Reset is ignored while running. Press history 0x07 is a specific
8-bit pattern, not a general three-sample debounce.

Acceptance cases: Timer2 only, RX only, both pending, RX FIFO drain
and overrun recovery, all GIE/PEIE/RCIE gating combinations, digit
blanking before segment change, decimal point only at digit 1,
BCD carry at 00.09/00.99/09.99/99.99, start/stop/reset ordering,
button history and simultaneous button priority, ring wrap/full,
UART output bytes and timing, EEPROM address isolation, sequence
255 -> 0, erased EEPROM, reboot after complete write, interruption
at every journal byte, interrupt while foreground EEPROM is busy.
Measure ISR worst-case cycles including source dispatch and helpers,
and verify no lost Timer2 periods under supported stimulus.

## Original-source caveats (do not silently fix the benchmark)

- XOR checksum written last does not ensure crash-atomic replacement:
  old slot (seq=0, hi=0x12, lo=0x34, checksum=0x83); new slot
  (seq=8, hi=0x1a, lo=0x56) has a torn intermediate
  (8,0x1a,0x34,0x83) after two completed byte writes. It passes
  the old checksum despite not being the old or new record.
- Best is scanned across only eight retained records after reboot;
  the all-time best can disappear after overwrite.
- rx_tail is foreground-owned but observed by ISR and not volatile;
  verify actual compiler behavior. Mailbox cmd and done can coalesce
  events; no lossless command guarantee. UART framing errors are not
  explicitly checked; RCREG read clears RCIF only when FIFO is empty.
- Physical power interruption and electrical timing are not implied
  by the deterministic simulator.

## General compiler/simulator roadmap

CEP-14A: RX interrupt arbitration with Timer2 (candidate af639f2;
native fixture verifies enable gates, shared vector, FIFO retrigger).
Next: typed multi-source ISR dispatch and context/stack validation;
dynamic byte EEPROM addresses; shared-array ownership and protected
snapshot operations; signed byte arithmetic and GPIO pin ownership.
Keep safety restrictions for unsupported combinations. No
challenge-specific compiler special cases. Compare against XC8 only
after equivalent configuration and behavior are established.
