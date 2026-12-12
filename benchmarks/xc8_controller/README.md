# Frozen Controller: RustPIC vs MPLAB XC8 4.00

## Verified baseline, 2026-12-11

Workflow [48859917564](https://github.com/TunahanDso/pic_rust/actions/runs/48859917564), commit `0afbbd11b7e0bbe0abaaa763e6221c24dd61ca75`, artifact 16561309700.
XC8 4.00 (build date 2026-06-14), PIC16Fxxx DFP 1.9.176. Target PIC16F887, 4 MHz XT.
Both original sources retained. C SHA256 `6aa0b1fbdb095d1237e6fe1870180966cede8682c8fbb2b3303e0fed91ec4497`; Rust SHA256 `a4bd58788816b47f9a14da51d758c24d68d5893b70e901cbb8e7e0a74fbe22c5`.

| Variant | Program words | Elapsed cycles | Executed steps | Peak hardware stack | IRQ entries |
|---|---:|---:|---:|---:|---:|
| RustPIC | 486 | 41363 | 36841 | 2 | 161 |
| XC8 O0 | 422 | 41270 | 35891 | 3 | 161 |
| XC8 O1 | 371 | 41206 | 36647 | 3 | 160 |
| XC8 O2 | 365 | 41280 | 36551 | 3 | 161 |
| XC8 O3 | 351 | 41289 | 36381 | 3 | 161 |
| XC8 Os | 304 | 41254 | 35334 | 3 | 161 |

All six images passed the same 14 distinct PORTB transition oracle in the RustPIC simulator. Timer0 is externally configured after a 10,000-cycle reset settling interval. No physical hardware test. Both sources omit Timer0 setup; shared u16 access is not guaranteed atomic. Timer-paced elapsed cycles and instruction counts include foreground polling; do not use them alone as CPU throughput metrics.

All five XC8 memory summaries report 28 data bytes. RustPIC's 23 foreground variable slots exclude ISR and scratch; do not compare these as total RAM. XC8 Os MAP reports controller_step 181 words, main 32, isr body 22 (excluding interrupt entry), LUT 8 RETLW words plus shared dispatch. RustPIC ISR vector through RETFIE uses 54 words; Controller::step entry through end uses 364. These boundaries are not identical.

## Configuration mismatch

HEX configuration 1 is 0x23E1 for RustPIC and 0x20F1 for all XC8 variants; configuration 2 is 0x3FFF throughout. Both select XT and disable WDT. According to PIC16F88x datasheet DS41291D, Register 14-1, RustPIC enables PWRT and BOR; C disables both. The C comment claiming identical configuration is inaccurate. Keep the historical source and HEX unchanged; future matched-configuration physical tests must explicitly record configuration changes. The shared simulator does not establish reset/brownout equivalence.

## Evidence

Artifact contains original C and Rust sources, all six HEX files, RustPIC listing, all five XC8 ELF/MAP/listing/assembly files, compiler version, toolchain hashes, memory summaries and simulation reports. The downloaded archive passed ZIP integrity; an additional local parser verified every HEX record checksum, complete words, counts and configuration values. All five C copies are byte-identical. All 486 RustPIC address/opcode pairs match HEX. XC8 relocatable assembler listings are not claimed to be final linked absolute opcode listings.

XC8 Os saves 182 words (37.45% relative to RustPIC). RustPIC needs 59.87% more words relative to XC8 Os. No general superiority conclusion from a single test. Next optimization work: preserve baseline, measure isolated ISR/foreground cost under controlled stimuli, establish total RAM accounting, optimize mirrored SFR banks, sequential FSR and shared RETLW LUT, with exact source regression and before/after evidence.


## Revised C source — matched configuration verified

Gemini's revision 2 is preserved as controller_v2.c (first controller.c
retained). Only the explanatory comment, PWRTE=ON and BOREN=ON differ.
Source SHA256: 792efad4a476aa41bb67fea4487d705f9533376a45eadbbf45c0258996ee6abc.

Workflow 48865852876 at commit 426c68c7ad618877dca76ed615c919f1c58d5123
completed successfully; artifact 16565183603 contains all six builds.
The downloaded v1 and v2 archives were independently decoded and
compared at every programmed word address. For all five XC8 variants,
the ONLY changed word is configuration word 0x2007 (0x20F1 -> 0x23E1).
All program words and CONFIG2 are identical; the RustPIC HEX is
unchanged. All six variants now match CONFIG1=0x23E1, CONFIG2=0x3FFF.
Simulation-results.txt is byte-identical between the two workflows.
The table above therefore remains valid with matched configuration.
All six v2 HEX record checksums passed and all five C build copies
are byte-identical to the v2 input. No physical silicon test performed.
The optimization baseline remains 486 RustPIC / 304 XC8 Os words.


## CEP-09A/B — initial native optimizer

Keep the historical matched-configuration 486-word RustPIC / 304-word
XC8 Os benchmark unchanged. The first optimization is staged for
freestanding compact images, so the other established firmware timing
profiles are not silently altered. A known-bit forward analysis tracks
RP0, RP1 and IRP, merging only equal facts at CFG joins. Calls and
indirect writes invalidate bank facts; function entries and reset/IRQ
roots begin unknown. The pass preserves fixed vectors, ISR context
prologue and skip successors, excludes direct computed-PC code and
images beyond the compact page, then remaps all symbolic branches,
function entries and source inspection boundaries. No source-specific
pattern or hard-coded challenge output.

CEP-09B emits immediate bitwise instructions for valid literal byte
operands and bypasses the redundant high-byte test when an index is
a proven zero extension of a typed u8 to usize. Actual array/table
bounds checks are retained; arbitrary wide indices retain their
existing validation. New regressions check control-flow joins,
conditional skips, call/indirect invalidation, computed PC exclusion,
valid masked indexing and out-of-bounds trapping.

Measured by full RustPIC CI:
| Exact frozen source | Historical words | Bank pass 289d888 | Bank + narrow/literal 2c91d9b |
|---|---:|---:|---:|
| TRS-CH-001 | 1464 | 1324 | 1324 |
| TRS-CH-002 | 486 | 462 | 442 |

RustPIC CI runs 49013421808 and 49013551555 both passed, including
25/25 first-challenge TXREG lines and 14/14 controller PORTB transitions.
Historical simulator fixture cycle counts: CH001 102901 -> 99898;
CH002 44679 -> 44654 -> 44563. These are the original fixture timings,
not the separate XC8 shared benchmark timing. Bank-zero variable slots
remain 69 and 23 respectively. No physical hardware test. The new
common benchmark will separately compare the optimized native image
with the frozen revised C source. Remaining gap to XC8 Os: 138 words.
Next: shared RETLW LUT with placement/return-stack proof, sequential
FSR accesses, guard-based range analysis and redundant copy removal.


## CEP-09C — shared checked RETLW tables

RustPIC CI passed at e06bff9 (run 49017858061) and f68e9a0
(run 49017910027). Exact frozen CH002 is now 360 words (previous
442, original 486); CH001 remains 1324 words. Both original
behavior tests pass. All 256 possible byte indices were exercised:
eight valid indices return the expected table entries, all others
trap without producing a GPIO output. Equal literal table contents
share one routine, with eight RETLW entries; caller expression
scratch remains intact. Tables of 4–64 bytes in freestanding
firmware use a checked W-index dispatch, explicit low PCLATH
selection and a placement proof that the entire RETLW vector fits
in one 256-word block. Compact page-zero placement is required;
otherwise the compiler retries with the existing linear lowering.
The existing reserved leaf-call stack level is used, not an
additional unbounded recursive stack. The ISR cannot call tables
and preserves W/STATUS/PCLATH. The common XC8 benchmark must
remeasure actual peak stack; previous 2-level measurement is not
claimed for this version. The new boundary-execution regression at
c0f855b exercises 480 native lookups; CI confirmation pending.
No physical hardware test. Both source fixtures remain unchanged.


## CEP-09D — contiguous indirect transfers, general classic profiles

The common record/reference lowering now selects the validated bank-zero
FSR address once for a contiguous scalar/record transfer, then increments
FSR between bytes. No FSR value is carried across arbitrary expressions,
calls or branches. The existing leaf interrupt restrictions prohibit FSR
and INDF access, so an IRQ cannot clobber a transfer. Source borrow,
type and bounds checks are unchanged. This is not a benchmark-specific
rewrite and is enabled for ordinary as well as freestanding programs.

Full RustPIC CI c2a0565 (run 49018632932) passed with exact CH002
346 words, 23 foreground slots, 44604 original-fixture cycles, and
CH001 1277 words, 69 slots, 99248 cycles, peak stack 2. Both original
output oracles passed. New independent tests at b12e889 (run 49018739346)
passed for u16/u32 scalar reference transfers including carry propagation,
mixed record field updates with neighbor preservation, and scalar
reference transfers on every classic target in DEVICES.

Previous CEP-09C 480 page-boundary lookups passed in run 49018077560.
Matched common benchmark 49018077578 measured 360-word RustPIC
41215 elapsed cycles, 36328 steps, peak stack 3, 160 IRQ entries,
14/14 PORTB transitions. XC8 Os remained 304 words, 41254 cycles,
35334 steps, peak stack 3, 161 IRQ entries. Do not infer CPU throughput
from timer-paced totals. The 346-word image needs its own common
benchmark measurement. Historical matched C sources and original Rust
fixtures are unchanged. No physical hardware verification.

Development principle: benchmark fixtures are regression evidence,
not transformation rules. Optimizations must apply to a documented
semantic subset independent of source names or expected outputs and
have positive and negative tests. Expand profile scope only after
equivalence and timing regressions are assessed. Next: guard-range
proofs, checked arithmetic elimination, broader generic copy/branch
optimizations. Remaining flash gap to XC8 Os: 42 words.


## CEP-09E — scoped guard interval analysis (candidate)

General immutable local u8 binding interval analysis, keyed by
binding identity rather than identifier spelling. Refine true/false
comparison edges (including swapped operands, logical negation,
true conjunction and false disjunction), restore enclosing facts
after each branch/loop body/match arm. Mutable, static, indirect
and volatile bindings are not refined; no general relational or
unreachable-code reasoning. A checked byte addition loses its trap
only when the two upper bounds sum to at most 255; subtraction
only when the left lower bound is at least the right upper bound.
Operands are still lowered and validated in their original order.
All other checks remain. This is enabled in ordinary and freestanding
profiles, not an optimization of a specific benchmark AST.

Four candidate regressions include exhaustive byte-domain simulations
of independent guard examples, mutable/shadowed/disjunctive cases,
match guards, and image equality to explicitly wrapping arithmetic
under proven guard conditions across classic profiles. Candidate CI
runs 49019185309 and 49019217120 require confirmation.

Previous CEP-09D matched benchmark 49018894811 confirmed 346 words,
41278 elapsed cycles, 36228 steps, peak stack 3, 161 IRQ entries and
14/14 correct transitions; XC8 Os remains 304 words. These totals are
timer-paced and not standalone CPU throughput measurements.
No physical hardware test. Neither frozen Rust fixture nor the two
historical C benchmark sources changed. Future interval work:
mutable-place dataflow and invalidation, wider integers, and
bounds elimination using independently proven ranges.


## CEP-09F/G — immediate arithmetic and proven shared table entry

CEP-09F full RustPIC CI 49024228804 passed with CH002 328 words,
CH001 1277 words; independent expression/firmware models implement
ADDLW and SUBLW. CEP-09G uses stable immutable guard intervals
or byte AND masks to prove the full source index is within the
constant table. Normal typed index evaluation is unchanged.
An all-proven table has a four-word dispatch header instead of
eight; mixed callers share one RETLW vector and unproven callers
enter through the checked header. Wide/truncated indices and
insufficient masks are conservatively checked. No fixture-specific
rules, no removal of checks from unproven access sites.
Full CI 49025463900 at 82ea200 passed: CH002 324 words, 23
foreground slots, 44519 original-fixture cycles, 14/14 transitions;
CH001 1277 words, 69 slots, 99248 cycles, 25/25 lines.
Three new LUT regression tests pass, including 512 exhaustive
byte inputs in masked and mixed access cases. Additional guard
and nonzero high-byte tests added at edfa5f0; confirmation pending
at this entry. Matched XC8 workflow now triggers on compiler and
target backend edits (53b0135), common benchmark 49025621693
pending. Historical XC8 Os 304 words; gap 20 words.
Grok source archives remain evidence only, not optimization
targets or acceptance criteria. No physical hardware validation.
