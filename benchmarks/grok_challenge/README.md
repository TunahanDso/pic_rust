# TRS-CH-003 — Grok challenge intake

Original C frozen at fcb0cc4. Exact XC8 4.00 / DFP 1.9.176 run
49019771817: all O0/O1/O2/O3/Os exit 1, no HEX, diagnostic
"original.c:54:9: error: bit-field (null) too large (9 bits)".

Separately labeled diagnostic run 49019935171 splits only the unnamed
9-bit padding into 1 and 8 bits. This is NOT the accepted challenge
source, and bitfield layout equivalence has not been established.
O0 succeeds (2759 words, 173 data bytes); Os succeeds (1741 words,
168 data bytes). XC8 advisory 1510 duplicates three non-reentrant
handlers in multiple call graphs. Neither image has been runtime
verified. Do not claim XC8 cannot lower recursion or indirect calls.

Independent host witness: Ackermann(2,2)=7, 27 activations, depth 8
(source call tree, not measured hardware stack). Ninth list push makes
a cycle. INTCON=0xA0 leaves PEIE clear; UART alone cannot trigger
the interrupt. TRISA is not set. Signed counter overflow is not
portable wrapping. Actual target ABI and software/runtime stack
behavior require evidence. No physical silicon test.

Challenge intake requires corrected source from its author,
reference build/behavior and explicit bounded-resource assumptions.
Keep original C and all variants separate. General compiler
development continues independently of this challenge.


## Author revision 2 — compile acceptance

Source revision2.c preserved at e9d865e; workflow fcad5ec,
run 49024320955, artifact 16638007203. Real XC8 4.00 / DFP 1.9.176
all five variants produce HEX with exit 0.

| Optimization | Program words | Data bytes |
|---|---:|---:|
| O0 | 2709 | 149 |
| O1 | 2450 | 149 |
| O2 | 2272 | 149 |
| O3 | 1860 | 144 |
| Os | 1706 | 144 |

Compile acceptance only: no runtime/physical validation or measured
native stack peak. Revised code removes the original bitfield/union
and uses a bounded recyclable free list, enables PEIE, initializes TRISA,
and uses a leaf ISR. These are material changes to the challenge.
The fixed fib_rec(6) call is not independent proof of runtime-variable
recursion. The 8 MHz internal oscillator differs from current RustPIC
4 MHz XT. BRGH=1, BRG16=0, SPBRG=12 gives 8000000/(16*13)=38461.54 baud,
not 9600; 9600 requires SPBRG=51 in that mode. TMR0 prescale 256 gives
nominal 32.768 ms per overflow. Signed t0_ticks++ is not portably
wrapping, 16-bit foreground reads are non-atomic, and flag read/clear
may lose concurrent events. Native stack depth must be verified
from generated machine execution, not the introductory comment.
RustPIC equivalent not yet implemented. Keep both versions frozen.

CEP-09F full RustPIC CI 49024228804 passed after independent expression
oracle gained ADDLW/SUBLW semantics. Both frozen Gemini tests pass:
CH001 1277 words, CH002 328 words. Neither fixture changed.
