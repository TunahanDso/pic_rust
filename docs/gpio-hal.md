# CEP-05C — F887 GPIO HAL and HAL resource checks

Experimental PIC16F887 non-interrupt firmware at XT 4 MHz only. PORTC=2, PORTD=3 are the only whole-port identifiers. PORTA/B/E, alternate-function routing and per-pin ownership deferred. Reserve the complete selected port. Use unloaded outputs for initial tests.

| Intrinsic | Contract |
|---|---|
| hal_gpio_configure(port, input_mask, initial_latch) | All literal; mask and latch 0..255. Set TRIS=255 first, write full latch, apply final TRIS. Mask bit 1=input, 0=output. |
| hal_gpio_read(port) | Literal port, returns sampled u8 pin values. |
| hal_gpio_write(port, value) | Literal port, ordinary supported u8 expression. Writes entire output latch. |

No PORT bit read-modify-write generated. Reading pins is not reading an independent output latch. Changing directions temporarily floats the entire port and can affect external circuits; no electrical safety guarantee. External input levels must be defined. No validation of configuration order, direction or wiring.

## Static resource checker

All recognized HAL calls are analyzed during lowering, including every user function and both branches. Any dual PWM call claims Timer2 and whole PORTC; Timer2 HAL claims Timer2; PORTC GPIO HAL claims PORTC. Same family may repeat; different owners fail compilation with resource and both families. PORTD GPIO can coexist with PWM; Timer0/1 independent.

Conservative program-wide exclusion, not a general borrow checker, flow-sensitive lease or peripheral lifetime system. Stop does not release claims. Unused helpers and mutually exclusive branches participate. Raw read_reg/write_reg, legacy GPIO, startup, external wiring and unmapped alternate functions are outside this checker; do not mix conflicting raw accesses. GPIO HAL does not manage UART/MSSP/parallel-port modes. Normal legacy firmware unchanged.

Six regression definitions: both ports, runtime writes/calls, conflicts in both orders/across functions/branches, independent resources, invalid arguments/target/ISR. Example examples/hal_gpio_pwm/main.rs. CI pending. No physical validation.

TR: PORTC ve PORTD tam port işlemleri. PWM kullanan kaynakta Timer2 HAL ve PORTC GPIO HAL karışımı reddedilir; PORTD kullanılabilir. Ham register erişimi, çalışma sırası, fiziksel pin yükleri ve kaynak yaşam süresi denetlenmez.

Beta.2.21 UART HAL claims the whole PORTC resource, conflicting with PWM and PORTC GPIO HAL; PORTD GPIO and timers remain independent. Raw accesses still outside the checker.
