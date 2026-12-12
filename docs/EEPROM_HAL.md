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


## Verified initial implementation and Timer0 extension

Initial EEPROM full RustPIC CI 49029946560 passed, including protocol
and reset tests. Byte shift full CI 49029458298 passed all four tests.
The Timer0 extension adds explicit foreground atomic_read_u8 and
atomic_write_u8 on mutable byte statics; ISR direct access still
requires the established unsafe scope. A byte store evaluates its
RHS before the single MOVWF; it is not an atomic read-modify-write.
No general shared references or reentrant interrupts added.
Timer0 leaf permits PORTC in addition to PORTD; whole-port RMW
retains electrical pin-read caveats and requires caller coordination.
EEPROM is now permitted in Timer0 foreground only, never ISR, and
other HAL interrupt restrictions remain. Timer0 enable optionally
accepts a literal prescale 1/2/4/8/16/32/64/128/256; no argument
preserves legacy no-prescale behavior.
Candidate shared-byte regression at d509c31; full source-equivalent
CH004 RustPIC dialect fixture and native 15-overflow heartbeat,
display, reboot and interrupt-during-write tests at aa919d7.
The newer extension requires its own CI confirmation. No physical
hardware validation or claim of C/Rust matched configuration yet.
