# CEP-06B1 — PIC16F887 asynchronous UART TX model

Reference: Microchip DS40001291H, sections 12.1.1 and 12.3, [data sheet](https://ww1.microchip.com/downloads/aemDocuments/documents/OTH/ProductDocuments/DataSheets/40001291H.pdf). Experimental F887 only, XT 4 MHz, normal polarity 8N1 asynchronous transmission. Requires SPEN/TXEN set and SYNC/TX9/SENDB/SCKP/WUE/ABDEN clear. No receive or automatic interrupts.

| BRG16 | BRGH | Instruction cycles per bit |
|---|---|---|
| 0 | 0 | 16*(SPBRG+1) |
| 0 | 1 | 4*(SPBRG+1) |
| 1 | 0 | 4*(SPBRGH:SPBRG+1) |
| 1 | 1 | SPBRGH:SPBRG+1 |

Frame duration is ten bit periods: start low, eight data bits LSB first, stop high. Nominal baud = 1,000,000 / bit_cycles at 4 MHz. TXREG is a one-byte holding queue; separate active frame. Model starts an idle frame at the beginning boundary of the write instruction and immediately chains queued bytes at the previous frame end. TXIF means supported transmitter and empty holding queue; TRMT means no active frame. Flags normalized at the end of each executed instruction, including after firmware attempts to write them. Real TXIF propagation delay (second cycle after TXREG write), baud-generator phase and inter-frame transfer delay are not modeled. Raw writes to full queue or unsupported mode rejected as model diagnostics, not exact hardware behavior. Configuration changes to BRG/control abort pending and active bytes in this model (not a silicon error flag). No success fabricated for unsupported modes.

Host API: uart_bit_cycles() -> Option<u32>, uart_tx_level() -> Option<bool> (separate virtual line, not RC6/PORTC or electrical routing), uart_tx_events() -> bounded read-only VecDeque of UartTxFrame (byte, start_cycle, end_cycle, bit_cycles), uart_tx_diagnostics() -> (rejected writes, aborted bytes, dropped history entries). History holds at most 1024 completed frames. Reset clears all. No external device communication, file writes or GUI UART console. Other devices keep existing register behavior.

Six regression definitions: four BRG modes with seven configurations including full 16-bit divisor, frame timing, 8N1 bit order, two-byte buffering/overflow and read-only flag behavior, abort/reset/unsupported, history limit, generated polling firmware. Candidate CI pending. Independent timing oracle, checked bounded HAL, RX FIFO/framing/overrun and IDE console follow separately. Physical timing and bench qualification not claimed.

TR: F887 için ilk UART gönderim modeli. TXREG ve TSR ayrı; TXIF tampon, TRMT çerçeve durumudur. Sanal hat ve tamamlanan bayt olayları fiziksel seri haberleşme değildir. Gerçek donanım gecikmeleri, RX, kesme ve HAL sonraki aşamalardır.

Beta.2.21 adds [UART TX HAL](uart-hal.md) and independent Python observation audit of eight BRG configurations. No model scope expansion to RX or physical pins.

Beta.2.22 adds the [separate RX FIFO model](uart-rx-model.md) sharing the baud registers, independent of TXEN. TX scope otherwise unchanged.

Beta.2.24 adds [UART Terminal Studio](uart-studio.md) completed frame history, escaped ASCII and HEX copying. Virtual-only; no physical serial transport.
