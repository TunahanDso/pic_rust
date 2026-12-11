# Gemini challenge — frozen acceptance target (TRS-CH-001)

The user-supplied challenge is preserved verbatim in
[original.rs](../tests/fixtures/gemini_challenge/original.rs). It is a target,
not a supported program. The current compiler is expected to reject it;
the host tests in tests/gemini_challenge.rs do not execute PIC firmware.

## Acceptance levels

1. Preserve the input and record current rejection. Do not count a hand
   rewrite as compiling the original.
2. Specify a freestanding target runtime (startup, panic policy, pointer
   mapping, usize width, volatile semantics). The original standalone
   no_std/no_main binary lacks a panic handler and target startup/linking
   configuration. Supply platform support separately and report all changes.
3. Implement and test each language feature with independent positive and
   negative examples, then compile the unchanged source plus documented
   platform support.
4. Validate emitted Intel HEX, count flash words, unique GPR bytes and
   worst-case hardware stack depth. F887 limits: 8192 14-bit program
   words, 368 bytes total GPR RAM, eight return addresses. No hidden
   host execution or C translation.
5. Compare output to the host oracle under identical sampled inputs.
   Raw TXREG stores in the original do not wait for buffer readiness;
   distinguish MMIO write trace from actual transmitted UART bytes.
   A separate explicitly identified hardware-safe variant must configure
   ADC/UART and poll TX readiness; do not silently substitute it.
6. Reproduce on silicon with exact source/commit/HEX digest, clock,
   wiring, input samples, logic analyzer or serial capture.

## Feature gates

| Gate | Engineering requirement |
|---|---|
| Numeric | u16/u32, target usize, checked/wrapping arithmetic, shifts, casts, remainder |
| Aggregate | Multi-byte arrays, records, mutable field and slice indexing |
| Semantics | References, ownership, borrowing, lifetime and unsafe boundary |
| Dispatch | impl, traits, statically resolved calls, bounded dyn dispatch or proven devirtualization |
| Control | Runtime recursion with a proven bound or verified semantics-preserving lowering |
| Runtime | no_std target ABI, core subset, iterators, closures, strings, fmt::Write and formatting |
| Backend | Bank-aware layout, indirect addressing, code-size and stack accounting |
| Evidence | Independent simulator/oracle and hardware captures |

For this particular algorithm the depth is capped by the 12-element slice.
A compiler may transform the recursive accumulation into a loop if it proves
equivalence for the wrapping arithmetic. There is only one concrete Filter
implementation at the supplied call site; closed-world devirtualization may
avoid indirect CALL for this program, but does not demonstrate general dyn
Trait support. The formatting expression is constant, allowing a specialized
implementation if exact output and failure semantics are preserved. None of
these transformations is implemented by this fixture alone.

The two explicit u16 arrays require 40 payload bytes together (16 + 24);
this does not establish total RAM fit. Flash fit and cycle budgets are unknown
until the native compiler supports the code. Do not claim hardware validation
from a host oracle.

## Behavioral vectors

From cold start, raw sequence 15, 255, 0 produces:
```text
Val: 1, Chk: 0x0000000C
Val: 33, Chk: 0x0000018C
Val: 33, Chk: 0x00000000
```

After eight consecutive 255 inputs the filtered result is 255 and checksum
3060 (0x00000BF4); the next input 0 gives 223 and checksum zero.
These are reference expectations, not observations from the target.


# TRS-CH-002 — second challenge: interrupt-driven controller

Frozen source: [controller.rs](../tests/fixtures/gemini_challenge/controller.rs).
TRS-CH-001 remains active; this second benchmark does not replace it.

The original is expected to be rejected by the present compiler. It needs
a target startup/panic policy, explicit ISR ABI and a runtime that assigns
the reset/interrupt vectors. An extern C name alone does not bind an ISR
to address 0x0004. In the original main there is no Timer0 configuration
or T0IE/GIE enable; PORTB analog mode also needs configuration. The 16-bit
read of TICK_COUNT is non-atomic. Preserve the exact source and separately
document a hardware-correct variant with configured timer, digital GPIO,
explicit vector, bit-specific T0IF clear and interrupt-state-preserving
atomic snapshot. Volatile accesses alone do not provide atomicity. Do not
silently modify the frozen benchmark.

Current building blocks: bank switching for supported SFR intrinsics,
program-memory literal table lowering via comparison chains (not a RETLW
table), restricted Timer2 ISR context save/restore. Timer0 HAL polling
is not Timer0 ISR support. Missing: general raw pointers and unsafe,
static mutable storage, u16, enum payloads, match guards and or-patterns,
impl and references, Timer0 ISR and shared atomic snapshot. Each needs
its own tests and integration.

Acceptance: compare the host reference state-machine outputs under
deterministic ticks, including u16 wraparound and delayed ticks; independently
check timer vector and preserved context; verify program-memory placement,
RAM budget and flash words; then capture actual PORTB sequence on silicon.
Exact original plus documented platform support is a separate acceptance
gate from a corrected hardware-safe demonstration. PORTB output is a
byte pattern, not automatically a PWM waveform.

At 10-tick intervals starting from reset, expected outputs are
0, 0, 15, 35, 70, 120, 180, 225, 255, 255, 225, 180, 120, 70, 35, 15, 0, 0.
At last_tick=65530 in RampUp(2), tick 3 leaves output 35; tick 4 changes
it to 70. Host oracle test definitions are not target measurements.


## CEP-08C2 — explicit return and checked byte arithmetic (candidate)

Private user functions and inherent methods now support explicit return
statements. Scalar returns use the existing W or wide scratch ABI; unit
returns accept no value. Source CFG treats a return as a terminating edge,
including scope storage-death operations. Scalar function bodies must still
end with a typed tail expression or an explicit return; arbitrary proof
that all branches return is not implemented. Explicit returns in main and
ISR leaves remain unsupported. Return expressions embedded inside arbitrary
value expressions are outside the supported subset.

Plain u8 + and - now use the native ALU with carry-based overflow and
underflow checks. Overflow enters a nonreturning fault loop; this is the
toolchain's checked arithmetic policy, not a general Rust panic runtime.
Wrapping methods retain their existing behavior. Inference requires an
established u8 type or explicit context; unanchored integer expressions
remain rejected. Wide plain arithmetic rules are unchanged.

Eight new regression definitions exercise arithmetic boundaries, scalar
and unit return ABI, loops, source ownership termination, invalid inputs
and device profiles. The controller regression extracts the complete
original impl block verbatim from the frozen TRS-CH-002 source. It
replaces only the surrounding runtime and uses a const LUT and synthetic
ticks including early-return and rollover paths. This is not acceptance
of the complete original program. No frozen source was changed.
CEP-08C1 and CEP-08C2 require their own exact-commit CI confirmation.
Next: global storage, restricted volatile MMIO, unsafe syntax and Timer0
interrupt runtime, with explicit separation of original-source acceptance
and hardware initialization/atomicity fixes.


## CEP-08D3 — freestanding controller source acceptance candidate

The paired #![no_std] / #![no_main] attributes now select a narrow
freestanding convention. A public no_mangle extern "C" main() -> !
requires a final nonbreaking loop. A public no_mangle unsafe extern "C"
isr() is mapped to the F887 Timer0 vector; its unsafe function body is
lowered in the explicit leaf context. The generated entry checks T0IF
but does not clear it before the source handler. For this mode an ISR
may read INTCON and acknowledge T0IF by writing an immutable snapshot
masked with !0x04. Other interrupt-control volatile writes are rejected.
Foreground volatile GPIO/TRIS writes and explicitly non-atomic volatile
static reads are supported; the separate explicit atomic intrinsic remains
available. No hidden Timer0 initialization is inserted.

The unchanged TRS-CH-002 fixture now has candidate exact-source compile
and reset-idle acceptance, plus a separate simulator test that explicitly
configures Timer0 externally after reset and checks the complete first
ramp/hold transition sequence. External setup is a test stimulus, not
source behavior or an autonomous firmware claim. The original source
omits Timer0 configuration and interrupt enable and its shared u16 read
can tear. A hardware-corrected variant and physical verification remain
separate. TRS-CH-001 remains unsupported.

The prior Timer0 candidate's six dedicated Rust tests passed in workflow
48832217903, but the overall workflow failed because the old Timer2
negative test still rejected the newly supported Timer0 attribute.
That negative case now uses unsupported Timer1; the remaining negative
checks are preserved. All four volatile-MMIO workflows passed at
38d81425e9fe415e0ca17d1f36a2290b29de62db. The new exact-source acceptance
candidate and corrected suite must pass their own CI before either is
reported as successful. No frozen fixture content was altered.


### CEP-08D3A — ISR RAM pressure correction

The exact-source acceptance candidate at d053aba failed the compiler
workflow 48833685264, with bank-zero variable RAM exhaustion at line 60,
column 22 (TICK_COUNT.wrapping_add(1)). The seven-byte ISR variable region
must coexist with its immutable INTCON snapshot, the assignment staging
area, and expression temporaries. No ISR RAM reservation was relaxed.
The compiler now recognizes a correctly typed literal unit increment
for wide integers, evaluates the receiver into the existing result
destination, and propagates zero across its little-endian bytes with
native INCF and conditional branches. The ordinary wrapping arithmetic
path remains for non-unit operands. Type checks and source fixture remain
unchanged. Differential tests cover u16/u32/usize boundaries and verify
reduced foreground frame pressure. CI now emits actual code size,
foreground bank-zero slot count and PORTB transitions from the original
source test with explicitly configured external Timer0 stimulus.
This is a correction candidate, not evidence of successful execution
until the exact workflow passes. Physical validation remains outstanding.


## CEP-08E4 — proven recursive prefix-sum reduction (candidate)

A private function with signature (&[u16], u8) -> u32 and the
precise side-effect-free prefix-sum recurrence is recognized by
structural AST comparison, independently of function/parameter names.
The base case must return zero on zero depth or an empty slice; the
recursive arm must widen the first element and use wrapping_add with
the same function on the one-element suffix and depth minus one.
No source-name exemptions, unchecked recursion, or software call stack
are introduced. An ordinary function call remains, with a bounded native
loop that consumes the local slice descriptor and depth copies and
accumulates u32 results. The proof follows induction on min(depth,len):
both decrease by one in each nonempty step, the read is in bounds,
and modular addition is associative. Other recursion remains rejected
by ordinary lowering/call-depth checks. The single inline(never)
attribute is accepted as an explicit no-inlining hint.

Five candidate regressions include the verbatim frozen checksum
function with every runtime u8 depth, host prefix-sum comparisons,
a maximum hardware return-stack depth of one in the direct-call harness,
empty and forwarded slices, alpha-renaming, negative recurrence
mutations, and classic targets. These are not yet verified CI results.
No frozen fixture is modified. The complete TRS-CH-001 still needs
trait dispatch, zero-sized types and the formatting/MMIO runtime.

### TRS-CH-002 review follow-up (Gemini feedback)

Baseline measured at the verified evidence workflow: 486 native words,
23 foreground variable slots, 44679 simulated cycles under the existing
external Timer0 stimulus (not fixed-workload CPU timing). The review
identifies redundant bank selects, repeated FSR setup, duplicated
constant-table dispatch and avoidable temporary copies. Track as separate
optimization tasks: (1) explicit FSR preservation or verified ISR
non-clobber contract; (2) control-flow-aware bank state and mirrored SFR
analysis; (3) sequential FSR accesses; (4) shared bounded RETLW tables
with PCLATH/256-word boundary/call-depth proof; (5) branch-safe peephole
and dataflow copy elimination. The suggested 200–240 word target is
an external estimate, not a measured result. Keep original-source
functional tests, interrupt-context tests, and independent before/after
size and cycle evidence. Physical F887 validation and atomic counter
access remain separate from unchanged-source acceptance. Prioritize
TRS-CH-001 acceptance before broad optimization work.


## CEP-08E7 — exact first-challenge integration and checked frame overlay (candidate)

The final CEP-08E6A unit/MMIO and CEP-08E6B formatting commits
e747853 and 5741ec0 each passed all four CI workflows. The frozen
TRS-CH-001 acceptance test now requires the entire original source
to compile without edits, within the native flash and bank-zero RAM
budgets, and to pass source-flow inspection. A separate native
execution test injects a sequence of 25 explicit ADRESH register
values and compares each actual TXREG write line against an independent
host moving-average and checksum oracle. It checks one input read per
line, peak simulated hardware return-stack depth at most two, and no
transmitted UART frames with the unconfigured UART. This is external
register stimulus, not ADC conversion or serial transmission evidence.

For noninterrupt builds that exhaust the existing disjoint bank-zero
frame allocation, a measurement pass lowers every function separately
at the same global-storage floor. Each native call records the live
caller prefix after argument staging is released, including all local
owners, return destinations and spilled scratch bytes. The planner
solves transitive caller/callee nonoverlap constraints on the acyclic
call graph, then re-emits code using the resulting concrete bases.
The measurement image is never exposed or executed. The final pass
checks every call boundary again and uses the unchanged 80-byte
bank-zero allocation ceiling. Ancestor live prefixes and global
storage cannot overlap descendants; sibling frames and dead suffixes
can overlap. Interrupt firmware keeps its existing disjoint layout.
Ordinary successful disjoint builds remain unchanged. Three candidate
regressions cover sibling reuse, nested slice forwarding and actual
live-frame exhaustion. This does not introduce banked RAM, recursive
call stacks or general liveness-based register allocation.

Both frozen sources remain unchanged. Full TRS-CH-001 acceptance and
frame-overlay tests require CI confirmation; no measured first
challenge firmware size or stack value is claimed yet. Physical
silicon and actual UART/ADC validation remain outstanding.


### Verified full first-challenge acceptance

Commit e51be6e03a5e2b31a8e04084b5fc0a4b3f64a872 passed RustPIC CI
workflow 48858390074. The preceding disjoint-frame-only integration
failed at original.rs line 50 with bank-zero RAM exhaustion (workflow
48858082900). With checked frame overlay, both frozen source tests and
all three new frame regressions passed. TRS-CH-001 emitted 1464 native
14-bit words and used 69 of 80 bank-zero variable slots, excluding
reserved scratch. Under 25 explicit ADRESH samples, all 25 TXREG lines
matched the host oracle, with peak hardware stack 2 and 102901 simulated
cycles. No software call stack was introduced. Frozen first-source blob
8883f7986635de74448998bd2c13097495e60e19 is unchanged from 5741ec0.
TRS-CH-002 retained 486 words, 23 foreground variable slots and
44679 cycles for the separately defined external Timer0 test.

Neither measurement constitutes physical ADC conversion, UART
transmission or silicon verification. A new evidence export test
checks that the reduced checksum function contains no native CALL
and exports first-challenge source, HEX, listing and layout. That
export requires its own CI confirmation before distributing artifacts.
