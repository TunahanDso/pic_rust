# CEP-05F / CEP-06B4 — F887 native UART RX HAL

Experimental PIC16F887, XT 4 MHz, normal 8N1 non-interrupt firmware. Use hal_uart_configure(baud) first, then hal_uart_rx_enable(). Existing TX functions remain unchanged. All UART functions claim whole PORTC. No raw SFR mixing, general references, physical transport or interrupt integration.

| Intrinsic | Contract |
|---|---|
| hal_uart_rx_enable() -> u8 | 1 if configured mode verified and CREN set; 0 invalid configuration. |
| hal_uart_receive(destination, polls) -> u8 | Existing mutable scalar u8 variable, literal 1..255 polling budget. Clears destination before polling. On success writes one consumed byte into destination. |
| hal_uart_rx_recover() -> u8 | 1 if configured continuous receive mode verified and CREN toggled; 0 invalid mode. May abort incoming frame; no automatic FIFO drain. |

Receive status: 0 timeout, 1 success, 2 framing error (consume and discard bad head), 3 overrun (no intentional FIFO consumption), 4 invalid mode. Destination remains zero except success; zero is a valid data byte and must be interpreted using status. FERR inspected before RCREG. OERR checked before and after RCIF; asynchronous arrivals can still occur between instructions on hardware. Overrun indicates data loss; recovery does not restore lost data. Model retains unread entries when CREN cleared; physical transition behavior must be tested separately. SPEN reset/stop discards buffered data in model. Polls counts checks, not microseconds. Application decides retries and recovery. Mode requires configured TXEN and BRG settings as well as SPEN/CREN; receiver-only raw SFR mode is not supported by this HAL.

Example examples/hal_uart_echo/main.rs receives explicit virtual data, echoes via TX, indicates timeout/framing/overrun through status logic. Tests exercise valid zero, timeout, FERR, OERR, recovery, invalid destinations and modes, paged branches and echo. Independent raw-opcode observation adapter + Python oracle check four BRG modes, three scheduled frames, FIFO/RCIF/FERR/OERR and recovery/CPU pop. CI uart-rx-evidence.json marks physical_validation=false. No independent silicon or electrical model. Candidate CI pending.

TR: Alınan bayt ile dönüş durumu ayrı. Mutable u8 hedefi 0 ile temizlenir; yalnız başarı durumunda gelen veri yazılır. FERR hatalı baytı tüketir, OERR kurtarma gerektirir. CREN kayıp veriyi geri getirmez. Fiziksel yeterlilik yok.

Beta.2.24 adds [UART Terminal Studio](uart-studio.md) for virtual echo experiments; HAL and compiler unchanged.
