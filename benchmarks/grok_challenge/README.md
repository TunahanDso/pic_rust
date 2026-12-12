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
