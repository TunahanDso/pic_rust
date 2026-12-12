# PIC16F887 data EEPROM — initial HAL and simulator contract

## Scope

General data EEPROM support, not a Claude-specific lowering. PIC16F887
only; 4 MHz device profile. Existing HAL non-interrupt firmware
restriction remains. No Flash self-programming, EEPROM interrupts,
dynamic addresses, board qualification or host-file persistence.

- `hal_eeprom_read(address)` returns a byte at literal address 0..255.
- `hal_eeprom_write(address, value)` evaluates the byte expression once,
  waits for an earlier write, sets EEADR/EEDAT, selects data EEPROM,
  saves GIE, masks interrupts, enables WREN, emits the adjacent
  55/AA/WR sequence, clears WREN, restores former GIE, waits for
  WR to clear, consumes EEIF. Blocking, no timeout/readback guarantee.
- EEPROM control registers are not exposed as unrestricted raw pointers.
- Model uses EEDAT 0x10c, EEADR 0x10d, EECON1 0x18c, EECON2 0x18d;
  EECON2 reads zero. New Machine starts erased (0xff); reset retains
  completed bytes. A write commits after a deterministic 4000 instruction
  cycles, not a calibrated electrical timing claim.
- Model rejects malformed unlock sequences and interruptions during
  unlock. Reset during an in-flight write cancels the modeled update
  and sets WRERR. Retaining the old byte in that simulation is an
  explicit deterministic policy, not a silicon atomicity guarantee.
  Endurance, supply loss, partial programming, configuration protection,
  and real EEPROM timing variation remain unmodeled.

## Verification

Independent Rust tests in tests/eeprom_hal.rs and simulator.rs cover
six boot increments, fresh Machine erasure, address 0/255 isolation,
read after write, interrupted write, invalid operands/targets and
malformed unlock patterns. Candidate at ce7818a; CI 49029946560 and
matched XC8 benchmark 49029946571 queued at documentation time.
Byte shift candidate 6dfb7e8 CI 49029458298 also queued.
Do not mark these as passing until actual CI evidence is available.

Datasheet: Microchip DS40001291H, section 10 (Data EEPROM and Flash),
https://ww1.microchip.com/downloads/en/devicedoc/40001291h.pdf

Next steps: explicit shared byte ISR policy, bank/port-safe GPIO
operations in ISR, Timer0 foreground configuration, independent native
EEPROM timing/reset oracles, and a source-equivalent CH-004 fixture.
Do not remove other compiler safety restrictions to satisfy the challenge.
