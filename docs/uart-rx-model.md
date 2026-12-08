# CEP-06B3 — F887 UART receive FIFO model

Reference: Microchip PIC16F882/883/884/886/887 DS40001291H, asynchronous reception sections 12.1.2.2–12.1.2.5. Experimental PIC16F887, XT 4 MHz, normal-polarity continuous asynchronous eight-bit reception only. SPEN/CREN set, RX9/SREN/ADDEN/SYNC clear, supported BRG and polarity. TXEN not required. No sampled start/stop edges, noise, clock drift, electrical routing, auto-baud, address detection, sleep/wake or UART interrupt dispatch.

Host API: Machine::uart_receive(byte, framing_error) schedules one incoming frame at current instruction boundary if receiver supported, not halted, no active incoming frame and no overrun. Completion after ten nominal bit periods, with explicit FERR from host, not inferred from waveform. Only one pending frame; host must wait until completion before scheduling another. No external serial transport, automatic loopback or arbitrary queue. Unsupported/busy/overrun host injection returns an error.

| Behavior | Model |
|---|---|
| FIFO | Two unread entries, each byte with FERR |
| RCIF | Set while unread FIFO nonempty, independent of interrupt enables |
| FERR | Status of current head; inspect before reading RCREG; zero if FIFO empty in this model |
| OERR | Third completed unread frame discarded; prior two preserved; subsequent receive scheduling blocked until recovery |
| RCREG | CPU file-register read consumes head; empty read returns 0 with diagnostic; writes ignored |
| Host memory/peek | Non-consuming, empty memory returns 0, peek returns None |
| CREN clear | Abort incoming, clear OERR; unread FIFO retained in model |
| SPEN clear | Abort incoming, discard FIFO and clear OERR |
| Configuration change | Abort pending frame on relevant baud/control changes; not an exact silicon transition model |

Read-only flags normalized at instruction boundaries, including attempts to write RCIF/FERR/OERR. CPU bit operations that read RCREG also consume a byte; use MOVF/read_reg, never read-modify-write. FERR does not block further reception. Overrun-lost count refers to third completed frame; rejected host scheduling is separate. Diagnostics also count accepted frames, aborted pending frames and empty CPU reads. Machine reset clears all receive state and diagnostics. No FIFO history beyond two unread entries. Do not equate zero with no data; inspect RCIF or host Option.

Five regression definitions include four baud modes, exact model completion, non-consuming peek, CPU pop, read-only flags, per-head FERR, overrun lockout/recovery, SPEN/CREN, reset, independent TX enable and compiled raw-SFR polling. Tests pending at introduction. No independent RX oracle, RX HAL, physical bench or electrical timing claim.

TR: Sanal alıcıya host açık bayt ve FERR bilgisi verir; on bit süresinde tamamlanır. İki bayt FIFO doluyken üçüncü çerçeve kaybolur, OERR yeni alımı engeller. RCREG CPU okuması tüketir, IDE gözlemi tüketmez. CREN temizleme OERR'yi kaldırır; SPEN temizleme alıcıyı sıfırlar. Fiziksel dalga örnekleme yapılmaz.

Beta.2.23 adds [native RX HAL and independent observation oracle](uart-rx-hal.md). Scope remains boundary-modeled virtual frames, not sampled RX wire.

Beta.2.24 adds [UART Terminal Studio](uart-studio.md) with explicit single-frame scheduling and non-consuming FIFO/flag view. No physical serial transport or automated batch queue.
