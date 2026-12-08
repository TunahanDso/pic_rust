# CEP-03A — F887 interrupt ABI foundation

Beta.2.6 candidate, RustPIC library 0.2.0-beta.4. **No user-facing interrupt syntax or generated ISR firmware yet.** The following context sequences are tested in isolated raw-instruction fixtures only. Reference basis: existing F887 register/ISA definitions and Microchip DS40001291H context-saving conventions; physical verification remains required.

| Resource | Fixture ABI |
|---|---|
| 0x0004 | First save instruction; no GOTO depending on interrupted PCLATH |
| 0x7D | W |
| 0x7E | Swapped STATUS |
| 0x7F | PCLATH |
| 0x70–0x7C | Unmodified by leaf handler |
| Stack | Hardware interrupt return address, max eight total entries |

Sequence: MOVWF 0x7D; SWAPF STATUS,W; MOVWF 0x7E; MOVF PCLATH,W; MOVWF 0x7F; CLRF PCLATH; clear RP0/RP1. Leaf body uses dedicated bank-zero bytes; no shared scratch or helper calls. Restore PCLATH, SWAPF saved STATUS,W, MOVWF STATUS, SWAPF saved W,F then SWAPF saved W,W (avoids changing flags), RETFIE. STATUS TO/PD silicon write restrictions are not represented by the current simple model; fixture holds them constant. IRP is preserved, no indirect addressing used. Interrupt source flags are not auto-cleared.

Simulator manual injection takes a boundary event only; checks F887, halted state, GIE, nested state, loaded vector/return PC, stack space; saves return PC and clears GIE. No latency cycles assigned to entry and no automatic flag arbitration. Existing standalone RETFIE execution retained; test active state cleared on return. Raw fixture only, not validated for arbitrary binaries; never use this as a firmware programmer.

Native compiler still traps at address 4 and rejects #[interrupt]; the current expression scratch includes 0x7D..0x7F. Do not attach this prologue to existing compiler output. Next ABI must reserve these bytes globally in interrupt-enabled builds, isolate ISR frame/temporaries and delay counters, restrict ISR operations and shared state, implement vector relocation and prove main+interrupt+handler stack budget. Start with leaf handler, no reentrancy, nesting or indirect addressing. ISR dispatch must be paired with source enable/flag handling and tested with actual peripherals. Hardware timing and silicon verification are independent gates.

Evidence: 512 combinations (4 banks × 4 pages × 8 arithmetic flag combinations × 4 W values) in Rust raw fixture and independent Python decoder using fixed golden context words. Rust fixture additionally clobbers arithmetic flags via ADDLW, checks masked/nested injection, stack depth 7/8, reset and unsupported targets. Rust encoded prologue/epilogue compared to exact golden words. No physical test, no full ISA equivalence and no user-facing syntax. Candidate CI pending.

TR: Kesme bağlamı için üç ortak RAM baytı ayrılmış test düzeneğinde W/STATUS/PCLATH korunur. Mevcut derleyici bu baytları hâlâ scratch olarak kullandığından ISR kodu üretimi açılmadı. Simülatör enjeksiyonu kontrollü test olayıdır; Timer/ADC kesmesi, gerçek süre ve fiziksel doğrulama ayrı aşamalardır.

## CEP-03B allocation policy (beta.2.7 candidate)

| Resource | Normal public mode | Internal F887 interrupt foreground | Isolated leaf |
|---|---|---|---|
| Static locals/params/spills | 0x20–0x6F (80) | 0x20–0x5F (64) | 0x69–0x6F (7) |
| Expression scratch | 0x73–0x7F (13) | 0x73–0x7C (10) | 0x60–0x67 (8) |
| Temporary | 0x72 | 0x72 | 0x68 |
| Delay counters | 0x70–0x71 | 0x70–0x71 | forbidden |
| Context | not reserved | 0x7D–0x7F reserved | reserved |
| User-call budget | 7 + delay | 6 + delay + interrupt | no calls |

The public compiler still uses normal mode, including existing reset/trap vector. Internal foreground compile and isolated leaf lowering are exercised by unit tests, not exported as a new mode. Leaf does not accept calls, delay, loops, aggregates or indexed expressions, including dynamic table traps. Raw SFR operations are not yet subject to the final ISR-specific peripheral allowlist. No vector linking, flag handling, shared state API or latency bound claimed. Tests check partition, reduced capacities, direct emitted file operands in a foreground example, simulation result, stack/recursion and leaf restrictions. This is the memory prerequisite, not a completed ISR compiler. Beta.2.6 exact commit passed all four CI workflows; beta.2.7 pending.
