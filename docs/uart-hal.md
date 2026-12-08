# CEP-05E / CEP-06B2 — F887 native UART TX HAL

Experimental native PIC16F887, XT 4 MHz, non-interrupt firmware, 8N1 TX only. Configure once before using; reserve EUSART and PORTC exclusively. UART peripheral overrides TX pin direction on supported hardware; virtual line remains separate from PORTC in simulator. HAL does not provide a physical transport or delivery acknowledgement.

| Intrinsic | Contract |
|---|---|
| hal_uart_configure(baud) | Literal 1200/2400/4800/9600/19200/38400. Disable TX/RX and interrupts, configure normal polarity BRG16/BRGH and enable TX. May abort previous transmission. |
| hal_uart_send(value, polls) -> u8 | Supported byte expression evaluated once; literal 1..255 polling checks. 1 means TXREG write issued when TXIF ready, 0 means timeout or invalid mode; not transmission complete. Two NOPs after write allow flag propagation. |
| hal_uart_flush(polls) -> u8 | 1 when TXIF and TRMT both indicate empty, 0 on timeout/invalid mode. Does not cancel queued bytes. |
| hal_uart_stop() | Disable EUSART and set RC6/7 input direction. May abort queued/active data; flush first. |

BRG16=BRGH=1; bit cycles rounded to nearest 1,000,000 / requested baud, divisor=cycles-1. At 9600 bit cycles=104, nominal actual baud=9615.38. Poll count is not microseconds; bounded per call, application retry loops may wait indefinitely. No general u16 data support. Mode checks SPEN, TXEN, SYNC, TX9, SENDB, BRGH, BRG16, polarity, wake/auto-baud. Do not change raw SFRs while using HAL. No guarantee of delivery to receiver, line electrical levels or baud clock tolerance.

Static family claims: UART claims whole PORTC, conflicts with dual PWM and PORTC GPIO HAL; PORTD GPIO and timers can coexist. No flow-sensitive release or raw SFR checks. Example examples/hal_uart_tx/main.rs sends OK, drains, signals completion on PORTD and stops. Five HAL regression definitions cover baud, dynamic value, timeout, invalid modes, paged branches and conflicts.

Independent oracle: tests/uart_observation.rs observes hand-encoded setup, two accepted bytes and one rejected third write; tests/verify_uart_timing.py compares waveform bits, flags, event counts, timestamps and diagnostic counters to closed-form expectations across eight BRG cases. 14,240 planned instruction-boundary observations. CI artifact uart-evidence.json marks physical_validation=false. Not a second simulator or hardware timing measurement. Candidate CI pending.

TR: send tampon kabulü, flush gönderim boşalmasıdır. 0 zaman aşımı veya geçersiz mod, 1 ilgili başarı durumudur. Fiziksel teslim onayı değildir. RX ve gerçek seri port henüz yok.

Beta.2.22 adds a simulator RX model only. Native UART HAL remains TX-only; use documented raw SFR polling for RX experiments. See [RX model](uart-rx-model.md).

Beta.2.23 extends the UART family with [RX HAL](uart-rx-hal.md). Existing configure remains TX-only until explicit RX enable; stop disables both directions. Raw register and hardware limitations remain.
