# RustPIC Core Engineering Program — TRS-CEP-001

Baseline reviewed: beta.2.3, commit 33b57f3cda72153826d8c2a6e97ac19615e66fd9, native RustPIC 0.2.0-beta.2. External review was written around alpha.23. This document records architectural gaps, not an assertion that proposed work is implemented. Priority takes precedence over adding new UI/engine integrations while critical core gaps remain. Keep existing staged acceptance and hardware interlocks.

## Findings / tespitler

| ID | Review finding | Baseline status / evidence |
|---|---|---|
| C01 | ISR/interrupt | Missing; startup vector traps at 4, RETFIE encoder alone is not ISR support |
| C02 | Recursion/reentrancy | Static disjoint frames; seven-call guard reserves delay level; no dynamic ABI |
| C03 | Types/semantics | u8, byte arrays/tables/records, literal conditions; no full Rust ownership, traits, generics, enums, u16 |
| C04 | Expressions | Live common scratch prohibits user calls in baseline; nested argument calls already work |
| C05 | Optimizer | Direct AST lowering and paged relocation, no typed optimizing IR |
| C06 | RAM | 80 bank-zero slots, 13 common scratch bytes, delay counters; no general bank allocator |
| C07 | Clock/config | XT 4 MHz only; fixed config per profile |
| C08 | HAL | Selected raw SFR mappings and examples; no general validated driver layer |
| C09 | Simulator | Instruction execution, GPIO, stack, limited F887 Timer2/CCP2 RC1 PWM; no general timers/ADC/UART/MSSP/ISR/watchdog/electrical model |
| C10 | Evidence | Nine-profile structural/repeatability CI, independent limited Python model, Bench Studio records; no qualified silicon campaign |
| C11 | Debugger | Address-level breakpoints/trace/registers; source-PC mapping not established |
| C12 | Toolchain | PICkit/IPECMD interlocks and mocked tests; physical user flow not qualified |
| C13 | Modules | Flat namespace; no general crate/use/module semantics |
| C14 | UX/docs | Better navigation/fix/feedback/archives, Windows/Linux CI; old architecture and simulator docs drifted; macOS not established |
| C15 | Targets/ecosystem | Nine classic profiles; AVR adapter distinct, enhanced PIC16/PIC18 not native backends; demand and independent contributors not established |
| C16 | Robustness | Static call-depth guard and bounds traps; watchdog/brown-out/reentrancy not modeled or qualified |

## Ordered program / geliştirme sırası

Milestones are labels, not promised version numbers. Each stage produces tests, limits, documentation, and exact commit evidence. Separate parallelizable tasks from acceptance dependencies.

| Stage | Engineering work | Required acceptance |
|---|---|---|
| CEP-01 | Calling convention: expression spills, frame ABI documentation, depth/RAM accounting | Nine targets, order-sensitive execution, nested conditions/calls, page boundary, negative recursion/exhaustion, independent differential follow-up |
| CEP-02 | Independent compiler oracle: typed test corpus, instruction traces, property tests, code-size/cycle comparisons | Golden vectors, independent evaluator, generated fixed-seed cases; no shared lowering as oracle |
| CEP-03 | ISR design and explicit restricted ABI | Fixed vector dispatch, W/STATUS/PCLATH context save/restore, bank state, reserved common RAM, no unsupported nesting/recursion, stack budget main+ISR+delay; independent interrupt injection before exposing syntax |
| CEP-04 | Timer2/CCP1/CCP2, Timer0/1, interrupt flags and deterministic event scheduling | Device-specific reference fixtures, prescale/postscale, edge/cycle/flag tests, both CCP channels; no analog claim |
| CEP-05 | Reusable checked HAL for Timer/PWM/ADC/UART | Register masks, mode/clock constraints, polling timeout, pin conflicts, explicit unsupported features; physical bench captures separately |
| CEP-06 | ADC/UART/MSSP event models + ISR integration | ADC explicit virtual inputs, conversion delay/flags, UART framing/buffer/overrun, I2C ACK/NACK/timeout, documented fidelity; no idealized success default |
| CEP-07 | Typed HIR/MIR and diagnostic taxonomy | Preserve existing firmware behavior and golden corpus; span/type checks; explicit u8 wrapping semantics; original restricted frontend remains |
| CEP-08 | u16 then i8/bool and enum/state machine subset | Carry/borrow, comparison, casts, two-byte layout, state transitions, invalid states; distinguish subset from full Rust |
| CEP-09 | Bank-aware allocation and optimizations | Reserved SFR/common/ISR exclusions, bank switches, liveness and measured flash/cycles; volatile reads/writes never folded/reordered; differential evidence |
| CEP-10 | Source debug map, source stepping and watch | Final relocated PC to source span, ambiguous/missing mapping explicit, symbol scopes, breakpoints across pages |
| CEP-11 | Clock/config profiles and modular compilation | Datasheet-derived choices, timing profiles, scoped namespace and deterministic symbol resolution; no unsupported oscillator claims |
| CEP-12 | Silicon campaign + supported target matrix | F887 first, then F877A; exact firmware digest, configuration, tool/device/measurement, three repeats, independent verify; clean GUI/rollback/user acceptance |
| CEP-13 | Enhanced PIC16/PIC18 backend exploration and toolchain interoperability | Distinct ISA/ABI, encoder vectors, external toolchain evidence, rights review; no automatic target promotion |

ISR design note: do not simply jump from vector to a normal helper. Need dedicated context bytes disjoint from scratch/argument/delay storage, preserve interrupted live state, handle PCLATH and bank selection without losing original W/STATUS, and prove bounded hardware return stack. A single interrupt vector on the existing classic PIC16 profiles does not imply priority support. No interrupt enable register convenience API before defined behavior. Prioritize restricted non-reentrant ISR with explicit source and bounded handlers. No broad recursive stack support until a distinct ABI and evidence justify it.

Bench is a parallel external gate; firmware/fixture development may proceed, but no fabricated measurements. User can use existing Bench Studio. Test scope must distinguish native compiler, model, independent oracle, external simulator and silicon. Do not infer peripheral timing from compile success.

## First implementation: beta.2.4 candidate / CEP-01

Before a user call inside an expression, spill each active common byte (0x73..0x7F) into caller-owned static slots. Reset scratch depth while arguments evaluate, preserving left-to-right evaluation and nested arguments. After return save W in 0x72, restore common bytes, restore W, release temporary allocation. Nonrecursive frames remain disjoint; common scratch and hardware stack remain bounded. Calls with zero live bytes retain existing instruction sequence. This is not a general stack ABI, optimizer or ISR implementation. More RAM and words can be needed; compilation rejects exhausted RAM. Five model-execution/regression definitions are included, CI pending. Next: independently validate generated call semantics and design interrupt context ABI; do not promote untested code to RC.

## Documentation discipline

Language/architecture/simulator docs are current capability contracts; master roadmap is planned capability. Update both changelogs with every implementation. No automatic commercial publication. Prioritize defect fixes before milestone promotion. No payment or license decision made here.

## CEP-02 implementation: beta.2.5 candidate

Independent Python instruction decoder consumes validated HEX, not Rust IR/simulator. Fixed seed 0x545253, 12 generated and three fixed common cases per target plus one paged case for each of eight larger flash profiles (143 total planned executions). Golden decoder tests use explicit words. Observed PORTC write sequence checks expression order, wrap and nested calls; stack depth/balance and terminal loop checked. CI pending. This is limited digital execution evidence, not complete instruction coverage, hardware timing or peripheral verification. CEP-03 interrupt context remains the next design stage.

## CEP-03A implementation: beta.2.6 candidate

F887 leaf ISR context sequence and explicit simulator interrupt injection, isolated from compiler output. 0x7D..0x7F reserved only in fixtures; compiler still uses all 13 expression scratch bytes and trap vector. Native and independent golden-word context tests cover 512 combinations each, stack guard and masked/nested injection. No auto peripheral dispatch/latency or language syntax. Next gate: ISR-aware allocation (reduce scratch or move it), distinct ISR frame and static combined stack budget, vector relocation, flag arbitration, independent generated firmware tests. See [interrupt ABI](interrupt-abi.md). Candidate CI pending.

## CEP-03B implementation: beta.2.7 candidate

Compiler allocation and scratch addressing now use a centralized policy. Normal public mode unchanged. Internal F887 foreground mode reserves 0x60–0x6F for leaf work, 0x7D–0x7F for context, limits user calls to six (one delay and one interrupt slot reserved). Isolated leaf lowering uses private 0x60–0x68 scratch/temporary and 0x69–0x6F locals, rejects calls, delay, loops, aggregates/indexes. Six regression definitions. Beta.2.6 all four CI passed. No vector linkage or ISR syntax yet. CEP-03C must connect these policies with explicit constrained handler source, relocation and source flag arbitration, and test generated firmware across interruption boundaries. See interrupt-abi.md.

## CEP-03C implementation: beta.2.8 candidate

Opt-in native F887 Timer2 leaf handler, reset relocation within page zero, real vector context sequences, automatic flag clear, explicit enable intrinsic and limited instruction-boundary Timer2 simulator dispatch. Normal mode retains trap vector. Three Rust regression definitions and independent generated HEX 64-boundary audit (including a call). Restricted to 2048 words and PORTD ISR access; no other sources, latency, nested ISR, shared memory or silicon qualification. Next: confirm exact candidate CI, measure/verify Timer2 behavior and broaden CEP-04 peripheral models. See interrupt-abi.md.

## CEP-04A — beta.2.9 candidate

F887 single-output CCP1/RC2 added beside CCP2/RC1 with independent duty buffering and shared Timer2. Four regression definitions including 64 prescale/postscale combinations. No enhanced bridge/steering/shutdown or physical timing claims. Next: independent timing oracle and Timer0/Timer1 models. Previous beta.2.8 four CI workflows green; new candidate pending.

## CEP-04B — beta.2.10 candidate

Independent closed-form Python oracle compares actual simulator observations from hand-encoded NOP fixtures across 48 configurations. Checks completeness, counter, sticky flag, fractional duty, output and cycle count. CI evidence pending; no runtime change or physical qualification. Next: Timer0/Timer1 models.

### CEP-04B CI repair

The initial observation test failed with Invalid program image: the longest 9216-cycle fixture exceeded 8192 words. The adapter now reuses a 256-word NOP window by repositioning only the public test PC at the window boundary. This is a peripheral steady-state test, not a firmware control-flow test. Full sample matrix and image-size guard retained. Repair CI pending; CEP-04C deferred.

## CEP-04C1 — beta.2.11 candidate

F887 internal-clock Timer1 advances by executed instruction cycles, with 1/2/4/8 prescaler, 16-bit wrap and sticky PIR1.TMR1IF. Counter writes clear prescaler; instruction effects precede cycle accounting as in existing Timer2 model. External clock and gate modes freeze this limited model; oscillator, exact write timing, automatic Timer1 interrupt dispatch and physical validation excluded. Three regression definitions cover overflow/prescale, reset/unsupported modes and instruction/write behavior. Timer0 is deferred to CEP-04C2. Beta.2.10 repair all four CI green; new CI pending.


## CEP-04C2 — Timer0 (beta.2.12 candidate)

PIC16F887 internal instruction-clock Timer0 only: OPTION_REG reset 0xff, bank 0/2 TMR0 and bank 1/3 OPTION_REG aliases, prescale 2–256 or bypass, sticky T0IF, two cycles inhibited after counter write (plus write cycle in boundary model). OPTION_REG writes reset modeled prescaler phase. External T0CKI, WDT, interrupt dispatch and silicon timing excluded. Four regression definitions; exact candidate CI pending. Beta.2.11 all four CI passed.

## CEP-04D — beta.2.13 candidate

Independent Python formulas audit Timer0 and Timer1 observed instruction-boundary counter/flag/cycle samples across nine Timer0 and four Timer1 internal-clock configurations. Hand-encoded setup and NOP streams, no private state mutation. CI produces timer-evidence.json. Reconciled main's separate alpha.23 guided ICSP changes with current programmer without dropping firmware-only and electrical checks. Beta.2.12 all four CI green; integrated exact commit validation pending. No external clock or Timer0/1 automatic ISR dispatch, physical qualification or formal release.

## CEP-05A — beta.2.14 candidate

F887 checked polling Timer HAL with 11 compiler intrinsics and a shared IDE signature catalog. Compile-time literal prescaler/preload/postscaler/PR2 checks, explicit flag reads/clears and Timer1/2 stop, bank restore. Other profiles, ISR firmware and handler use intentionally rejected; raw register API remains. Six regression definitions plus polling example. Beta.2.13 main and development all four CI green; new candidate pending. Next: checked PWM setup/duty and pin ownership constraints; then ADC/UART with explicit bounded timeouts and model evidence. No general ownership, physical qualification or automatic release.

## CEP-05B — beta.2.15 candidate

Checked F887 dual PWM HAL (prepare/connect/stop), shared Timer2 and independent CCP1/CCP2 literal duties. Prepare disconnects RC1/RC2, configures single-output mode and starts Timer2 postscale 1; connect checks sticky TMR2IF and returns 0/1; stop disconnects before disabling. Five regression definitions including 48 generated firmware/model configurations. Raw SFR ownership is a caller precondition, not enforced. No live duty, ISR or physical qualification. Beta.2.14 four CI green; new candidate pending. Next: GPIO resource constraints and ADC model/polling HAL with bounded timeout.

## CEP-05C — beta.2.16 candidate

F887 GPIO whole-port configure/read/write for C/D; runtime byte-expression write, no PORT bit read-modify-write. Static HAL-family claims reject Timer2/PWM and PORTC/PWM conflicts throughout lowered functions. Conservative, no release/reacquire, raw SFR or electrical analysis. Six regressions and combined PWM/GPIO example. Previous beta.2.15 RustPIC and AVR CI green at inspection; desktop CI running. New candidate pending. Next: ADC model and bounded polling HAL, then UART. No physical qualification.

## CEP-06A — beta.2.17 candidate (ADC model prerequisite for CEP-05D)

Limited F887 ADC instruction-boundary model with explicit AN0–AN3 quantized stimuli, two supported clocks, GO/ADIF and result alignment. Five regression definitions including 112 combinations and generated raw SFR abort/retry. Unsupported or missing stimulus stalls rather than faking a result. No acquisition/electrical model or ADC IRQ dispatch. Next CEP-05D: checked ADC HAL with bounded polling, explicit success/timeout and IDE stimulus UI; then UART. Beta.2.16 compiler/AVR/Linux CI passed; Windows running at inspection. Candidate pending.

## CEP-05D — beta.2.18 candidate

F887 bounded native ADC polling: sample returns 0/1, guarded low/high result bytes, explicit acquisition delay, bounded counter and relocatable branches. Failure disables ADC and clears ADIF, so HAL result reads do not return previous raw data. Setup uses VDD/VSS reference, disables comparators and ADIE. Six regression definitions including 56 conversion cases and retry/paged paths. Beta.2.17 four CI green; new candidate pending. Next: independent ADC observation oracle and IDE stimulus controls, then UART. No silicon acquisition guarantee or general u16.

## CEP-06A2 — beta.2.19 candidate

ADC Studio tab in the native F887 simulator: explicit optional AN0–AN3 stimulus, register inspection and flag-derived states, no physical I/O. Independent Python observation oracle compares 128 raw-instruction configurations and 7,552 samples with closed-form boundary expectations. CI evidence artifact. Two inspector logic tests and one observation adapter. Beta.2.18 RustPIC and AVR CI passed; desktop running at inspection. New candidate pending. Next: UART asynchronous TX model and bounded HAL; no electrical or manual GUI acceptance.

## CEP-06B1 — beta.2.20 candidate

F887 UART asynchronous TX-only 8N1 model with four BRG combinations, separate holding queue/active frame, TXIF/TRMT boundary flags, virtual line, 1024 completed-frame history and diagnostics. Six regression definitions including seven baud configurations and generated polling firmware. Beta.2.19 RustPIC/AVR CI green; desktop running at inspection. New candidate pending. Next: independent UART timing oracle, bounded native TX HAL and resource claims, then RX FIFO/framing/overrun. No electrical/PORTC mux, flag latency, UART ISR or physical qualification.

## CEP-05E/06B2 — beta.2.21 candidate

F887 polling UART TX HAL with configure/send/flush/stop, six baud rates and bounded poll limits, dynamic byte and separate queue admission vs drain result. UART claims PORTC, conflicts with PWM and GPIO C; raw SFR outside checker. Independent Python observation audit eight BRG configurations and 14,240 planned samples. Five HAL tests and one observation adapter. Beta.2.20 compiler/AVR green, desktop in progress at inspection. Candidate pending. Next: RX FIFO and framing/overrun, then UART terminal. No physical qualification.

## CEP-06B3 — beta.2.22 candidate

F887 continuous asynchronous RX boundary model with host-scheduled explicit byte/FERR, shared BRG timing independent of TXEN, two-entry FIFO and overrun lockout. CPU RCREG reads pop; debugger observations do not. CREN clears overrun with unread FIFO retained in model; SPEN resets receiver. Five regression definitions, generated polling and raw opcode fixtures. Beta.2.21 all four CI green; candidate pending. Next: bounded RX HAL with distinct timeout/framing/overrun status and explicit recovery, independent RX observation oracle, then terminal. No pin sampling or silicon qualification.

## CEP-05F/06B4 — beta.2.23 candidate

Native bounded RX enable/receive/recover, mutable u8 destination with separate status and explicit framing discard/overrun recovery. Independent four-mode FIFO observation oracle and echo example. Beta.2.22 all four CI green; new candidate pending. Next UART Terminal Studio and pin-granular claims, then MSSP. No physical qualification or actual serial transport.

## CEP-06B5 — beta.2.24 candidate

Native simulator UART Terminal Studio: explicit single-byte RX injection, ASCII/HEX parsing, optional FERR, mode and pending/overrun gate, non-consuming FIFO/register inspection, completed TX history and copy. Three IDE logic regressions; no OS serial or automatic batch scheduling. Compiler unchanged. Beta.2.23 main compiler/AVR and development Linux CI green at inspection, remaining desktop results pending. Next: pin-granular claims (preserve whole-port GPIO conflict) and MSSP SPI model. Candidate CI/manual GUI/physical acceptance pending.

## Architecture stabilization (ASP-01, beta.2.25)

Second external review identified large-file and scope risks from metadata. Actual source inspection confirmed dense main.rs and monolithic methods, but four short handbook files are intentional links to existing canonical content. [Architecture stabilization](architecture-stabilization.md) adds incremental seams and a 5.x scope lock alongside CEP. First desktop mechanical extraction into workspace/dialogs/tools/suite/settings/runtime modules. Compiler and public HAL unchanged. Next: separate suite simulator/programmer/optional integrations with control-flow regression guards; decompose programmer transport/diagnostics without weakening interlocks; split compiler parsing/semantic/lowering responsibilities before introducing typed IR. Existing syntax uses syn, so no bespoke lexer rewrite is required. CI pending for new candidate.


## CEP-07A — typed bool slice (development branch)

This starts CEP-07 without promoting or replacing the existing released
compiler. Boolean local layout and a typed boolean HIR are connected
directly to the native backend. Short circuit branches preserve
left-to-right evaluation and prevent runtime side effects in skipped
operands; invalid skipped operands are still rejected during compilation.
Explicit bool values are canonical 0/1 and do not implicitly convert to u8.
Five regression test definitions, including native simulator execution
and all nine classic target compilation, are added. Existing literal/u8
condition lowering is preserved. Exact-commit CI and hardware evidence
remain pending; no complete typed IR, ownership or full Rust claim.

Next acceptance gates: run full existing corpus and new tests on the
exact commit, compare legacy HEX outputs against baseline, independently
check truth tables and observable side effects, then extend typed IR to
byte operands and function signatures. Design explicit reference and
place representations, CFG and move/loan analysis before exposing
borrowed references. Keep device resource analysis and HAL ownership
distinct from language memory safety. Do not advertise a Rust feature
until its negative tests and native execution evidence are present.

## CEP-07B — typed scalar function ABI (development branch)

Extends the initial typed bool expression slice to typed function signatures, argument checking, typed return values and bool-returning call nodes. Existing u8 ABI and static disjoint frames remain; mixed scalar calls reuse the existing scratch spill protocol. New positive/negative tests cover nested calls, short-circuit side effects, invalid skipped operands, type mismatches, recursion, nine target profiles and semantic outline. No general typed MIR, ownership or inference yet. CEP-07A commit 876c19d79a317dd4bd5a1d4c8d6a36eb8c25a04d passed RustPIC CI and AVR build; desktop and newer exact-commit checks must be verified separately. Next: unify scalar expression typing and add bounded inference before CFG/place/loan analysis.

## CEP-07C — bounded scalar type inference (development branch)

Introduces a non-emitting initializer-local scalar evidence pass in `src/compiler/inference.rs`, connected to native local declaration lowering. Supports known u8/bool expressions and rejects unanchored integer fallback rather than silently treating Rust i32 as u8. Existing explicitly typed lowering remains unchanged. Five new test definitions include explicit/inferred HEX equivalence across PORTD profiles, native simulator behavior, negative cases and nine-profile compilation. This is not whole-function constraint solving or general typed MIR. Next: typed places and CFG with stable binding identity, then dataflow analysis; avoid exposing references before ownership/loan rules are validated. Exact-commit CI and physical acceptance pending.


## CEP-07D1 — binding identities and symbolic native flow (candidate)

Adds an inspection API, `rustpic::analyze_control_flow(source, target, clock_hz)`,
using the same compiler validation and encoding path as normal builds. The
binding catalog records distinct deterministic IDs per compilation, lexical
scope end, source location, owning function, parameter/mutability status,
typed layout and bank-zero storage address. Reused storage does not imply
identical source binding identity. A symbolic instruction CFG partitions
pre-relocation instructions into blocks and records skip, jump, call,
continuation and fallthrough edges. ISR entry is recorded separately; direct
PCL/possible indirect PCL writes terminate the known static edges.

This is NOT source-level MIR or a sound lifetime/ownership analysis. Symbolic
instruction indices are not relocated device PCs. Lexical storage endpoints
are not path-sensitive liveness, calls use an abstract continuation, dynamic
targets and asynchronous interrupt edges are not resolved, and sleep/wake
timing is not modeled. Raw register operations remain outside memory safety
guarantees. Ordinary code generation is unchanged by design. Seven new test
definitions exercise graph shape, dynamic exit, reused storage, lexical
shadowing, parameter types, invalid input and nine device profiles; exact
commit CI is required.

Next CEP-07D2: independent source-level typed places and explicit statement
operations; then structured source CFG, scope-exit edges, short-circuit
expression paths, forward initialization/move dataflow and backward
liveness. Only then enable restricted references with conflict checks.


## CEP-07D2/D3 foundation — typed places and fixed-point dataflow (candidate)

The native lowering inspection report now includes source-place access observations:
initialization, scalar copy reads, writes and the explicit UART RX destination write.
Places use the unique binding ID and a whole/field/constant-index/dynamic-index
projection, with the selected scalar or aggregate type category and source location.
Conservative overlap distinguishes separate bindings and separate constant fields or
indices; dynamic indices may overlap. Observations are ordered by code lowering and
use symbolic pre-relocation instruction boundaries. A dynamic indexed access is an
observation of the dispatch operation, not proof that its bounds check succeeded.
Initialization observations occur after initialization lowering, not at a unique
runtime event. Raw register aliases, external effects and interrupt concurrency
are not modeled by this source-place catalog.

A separate whole-binding source dataflow kernel accepts an explicit graph of
Read/Initialize/Move/StorageDead operations. Forward definite initialization uses
intersection at reachable joins, and backward liveness uses union across
successors. A fixed-point iteration handles loops; invalid reads and moves are
reported only after convergence. Unreachable blocks are excluded. This kernel is
tested on constructed graphs, NOT connected to source compilation or native
instruction edges. It is not a borrow checker and does not yet model partial
moves, loans, dereferences, or Rust NLL. Source CFG with path-specific scope
exits and typed operations is required before integration. No language safety
claim is made from native access observations alone.

Eight new test definitions cover place overlap, scalar/aggregate access events,
storage reuse, branch joins, reinitialization, loop fixed points, dead storage
and invalid CFG edges. Exact commit CI is pending. Next: build structured source
CFG with stable IDs, explicit operand evaluation and scope exit edges; integrate
the fixed-point solver with that representation before enabling moves/references.


## CEP-07D4 — source CFG and dataflow inspection (candidate)

The new `rustpic::analyze_source_flow` API first validates native compilation,
then builds a separate per-function structured source CFG over catalog binding
IDs. It models conditional and short-circuit paths, while/loop edges,
break/continue scope exits, initialized parameters, local reads/initialization,
and conservative whole-binding effects for projected writes. The fixed-point
solver returns definite initialization, liveness and invalid reads. Call
effects are intraprocedural; raw register aliases, recursion, partial moves,
loans, unwinding and interrupts are not analyzed. No normal-build acceptance
gate or ownership feature has been enabled. Five new API test definitions
cover short circuit reachability, loop exits, parameter facts, unreachable
blocks and unsupported language rejection. Exact-commit CI required.

## TRS-CH-001 — frozen external challenge

See [Gemini challenge](gemini-challenge.md). The original no_std source is
retained under tests/fixtures; a host behavioral oracle and explicit unsupported
baseline add three test definitions. The challenge is not yet compiled or run
on PIC. Feature gates include multi-byte arithmetic, arrays, references,
trait dispatch, bounded recursion, target runtime and specialized formatting.
Do not substitute a manually rewritten source for original-language acceptance.

CEP-07C exact commit 3df885783ae12bc1850b3abd43a49e08e0ae9b51 passed all
four CI workflows. Later candidates require separate exact-commit checks.
Next: verify source CFG facts against reference cases, introduce non-Copy
record moves and Copy array/scalar behavior in a restricted source subset,
with negative tests and native execution evidence before enabling references.


## CEP-OWN-01 — local whole-record move gate (candidate)

Nominal byte-record type identity, native aggregate transfer, array Copy,
inferred record literal and direct binding initialization, typed Move access
observations, and mandatory conservative source dataflow for record-move
programs are connected to normal compilation. Rejects invalid whole-record
uses in the restricted control-flow subset; no general borrowing, partial
moves, aggregate reinitialization or Copy derives. Five ownership test
definitions and two TRS-CH-002 test definitions added. Both frozen Gemini
benchmarks remain active; neither is currently compilable. See language
and challenge docs. CEP-07D1 exact commit passed all four CI workflows;
later commits require exact CI confirmation. Next: inspect CI failures,
add typed multi-byte scalar/layout ABI and separately design restricted
reference loans and safe reinitialization. Do not release before acceptance.


## CEP-08A1 — native local wide integer engine (candidate)

Added wide local layouts and native little-endian u16/u32 lowering with
wrapping addition/subtraction, carry/borrow propagation, six unsigned
relations, bitwise operators, zero extension/truncation and safe temporary
allocation. Integrated into local inference, assignment, bool comparison,
binding inspection and source CFG cast observations. Seven test definitions
include host differential boundary vectors, native simulator execution and
the TRS-CH-002 tick wrap subproblem. General wide function signatures,
wide aggregate layouts, multiply/divide/shifts and global bank allocator
remain separate gates. Do not claim full Rust numeric coverage.
CEP-07D2/D3, CEP-07D4 and CEP-OWN-01 exact candidate commits passed all four
CI workflows. New wide candidate requires its own exact commit CI.
Next: inspect wide tests, extend typed wide function ABI and aggregate
layouts, then implement checked references and enum/match support.


## CEP-08A2 — multi-byte function ABI (candidate)

Private functions with up to three immutable scalar parameters now accept
u8, bool, u16 and u32, and can return these scalar types by tail expression.
The original zero/single-byte call convention is retained: a single argument
and narrow return use W. Multiple argument bytes (including a single wide
argument) occupy consecutive common scratch slots, in little-endian order;
wide returns occupy the first two/four slots. The caller evaluates arguments
left-to-right in its statically allocated private frame and spills live scratch
before evaluation. Wide return bytes are captured in caller storage before
restoring scratch. The callee copies incoming arguments into its own frame.
Argument bytes must fit the selected scratch budget (13 normal, 10 interrupt
foreground); total bank-zero slots and call depth remain enforced. No recursion,
aggregate ABI, reference ABI, general bank allocator or wide ISR locals yet.

Eight regression test definitions cover wide returns, mixed parameters,
nested calls, scratch preservation, wraparound, type rejection, device profiles
and outline metadata. CEP-08A1 compiler, AVR and Linux CI succeeded at
c2b6f1194dc10ca1b48cda926608ce0f5b96bca7; exact CEP-08A2 CI is required.
Neither frozen Gemini benchmark is accepted by this change alone.


## CEP-08A3 — typed multi-byte aggregates (candidate)

Private nominal records can contain scalar u8, bool, u16 and u32 fields.
The packed bank-zero layout uses the declaration order, byte offsets and
little-endian wide values, with no padding promised across foreign ABIs.
Record payloads are limited to 64 bytes and remain subject to actual frame
budget checks. Field expressions preserve their scalar type; field writes
require a mutable record and evaluate the RHS before overwriting storage.
Non-Copy whole-record moves retain mandatory source dataflow checks, including
mixed-width records. The inspection API distinguishes scalar records from
legacy byte-only records and uses field ordinals, not byte offsets, as place
projection identities.

Explicit local [u16; N] and [u32; N] layouts support literal and repeat
initialization, whole-array Copy, constant indexing, and the existing checked
u8 dynamic-index extension. Repeat evaluation occurs once. A dynamic out-of-
bounds index halts; no unvalidated indirect RAM access is emitted. These are
not general Rust usize indexing or slices; standard Rust array indexing
requires usize, whereas the legacy compiler permits a u8 index. The aggregate
payload limit is 64 bytes and all temporaries must fit the statically checked
bank-zero budget. Nested aggregates, general arrays of bool, wide statics,
references, aggregate function ABI and cross-bank allocation remain separate
features. The code is not a general Rust layout ABI.

Eight test definitions cover mixed scalar fields, carry/wrap within fields,
wide array Copy, dynamic and static bounds, repeat evaluation, nominal move
rules and all nine classic device profiles. CEP-08A2 compiler and AVR checks
succeeded at 140412e6977569161f59701846d4ff2853cd3722; this new candidate
requires separate CI. Neither frozen Gemini source has been accepted.
Next: extended integer operations and an explicit target usize/index model,
then references, enum payloads and match. Preserve both challenge fixtures.


## CEP-08A4 — extended native wide arithmetic (candidate)

The candidate adds u16/u32 wrapping_mul, unsigned division and remainder
operators, and logical left/right shifts with literal counts (unsuffixed or
u8 literal, strictly below the operand width). Multiplication uses bounded
shift/add; division uses restoring binary division with the extended
remainder carry accounted for. Each arithmetic loop has exactly 16 or 32
iterations; instruction cycles can still vary with operand values. Dynamic
division by zero enters the existing nonreturning fault loop, rather than
returning an invented value. This is a freestanding fault policy, not a
general Rust panic runtime. No signed arithmetic, dynamic shifts, plain
multiply operator, general checked arithmetic, or u8 multiply/divide yet.
All native temporaries are statically budgeted in bank zero.

Nine new test definitions compare native simulation against host integer
arithmetic, boundary vectors and the TRS-CH-001 numeric subproblem
2040 / 8 = 255; 255 * 12 = 3060. These do not demonstrate the complete
moving average or original benchmark. No hardware execution is claimed.

CEP-08A3 initial CI failed: compiler log reported a missing match-arm
comma in inference.rs (corrected in commit 09b0430168837eb1f71256eb7cf1a3b739c7e617);
Linux job failed during toolchain setup. The corrected aggregate code and
new arithmetic package require fresh successful CI. Both frozen Gemini
fixtures remain unchanged. Next gates: verify exact commit tests, implement
target usize/index rules and checked references, then enum/match and ISR.


## CEP-08A5 — target usize and checked indexing (candidate)

Classic PIC16 target usize is defined as a distinct unsigned 16-bit type
(two little-endian bytes), not an alias of u16. It participates in local
storage, fields, arrays, function arguments/results, explicit integer
casts, wrapping arithmetic, comparisons, bitwise operations, division
and remainder. Plain usize addition/subtraction use checked overflow
with the existing nonreturning fault policy. Local arrays and constant
byte tables support len() returning usize. Array/table indices accept
unsuffixed or usize integer literals and runtime usize expressions.
The full runtime index is checked before narrowing to the existing
byte-dispatch backend; nonzero high byte enters the fault loop, and
the ordinary element-count check still applies. Legacy u8 indexing
remains an explicit compatibility extension, not standard Rust.
Other wide integer indices require an explicit usize cast. No pointer
ABI, isize, slices, nested aggregates, general method resolution or
global layout compatibility claim yet.

Seven test definitions cover ring index arithmetic, array length,
LUT indexing, high-byte alias prevention, type identity and ABI,
checked overflow, record/array fields and all nine classic profiles.
The target usize width is an engineering choice for this toolchain,
not a Rust-standard PIC target specification. The two Gemini sources
remain frozen and unsupported as complete programs. CEP-08A2 exact
commit passed all four CI workflows, and corrected CEP-08A3 compiler
and AVR workflows passed. CEP-08A4 and CEP-08A5 require exact-commit
verification. Next: restricted checked references and source loan
analysis; nested aggregates and slices remain explicit acceptance gates.


## CEP-OWN-02A — lexical static scalar references (candidate)

A simple immutable local binding can initialize a shared or mutable loan
using &place or &mut place, optionally with an exact scalar reference
type annotation. Supported places are existing initialized local scalars,
flat scalar record fields, and constant indices of local scalar arrays.
Borrowed scalar types are u8, bool, u16, u32 and target usize. A mutable
loan requires a mutable owner. Reference values are statically resolved:
the binding catalog records the target place, pointee type and mutability,
and the reference address identifies the referent rather than allocating
a separate pointer byte. Dereference reads and mutable dereference writes
emit native access at the resolved address. The normal compiler rejects
direct overlapping reads during mutable loans, direct overlapping writes
or moves during either loan, and overlapping new loans when one is mutable.
Disjoint flat fields/constant array indices may be mutably borrowed together;
dynamic projected accesses conservatively overlap constant indices.

Loans remain live until lexical scope exit, including unused loans. This is
a conservative subset, not Rust NLL or a complete borrow checker. No copied,
moved, reassigned or escaping reference values, reborrows, dynamic reference
indices, explicit lifetimes, reference parameters/results, aggregate
referents, raw pointers or references in ISR leaves. Raw SFR operations and
external effects are not covered by this source-level alias contract.
Source CFG inspection handles borrowing and dereference; the existing
mandatory record move analysis rejects borrowing fields of moved records.
Access observations distinguish borrow and dereference operations.

Nine regression test definitions cover shared and exclusive loans,
mixed-width pointees, scope release, separate fields/indices, conflict
diagnostics, moved owners, zero-pointer-RAM/identical-HEX comparisons and
all nine device profiles. Exact commit CI is required. No silicon claim.
CEP-08A4 compiler and AVR CI passed; target usize and this candidate
require independent verification. Neither frozen Gemini source is accepted
yet. Next: validate exact CI, design reference ABI and explicit call loans,
then expand aggregate referents and enum/match.


## CEP-OWN-02B — bounded scalar reference parameter ABI (candidate)

Private functions accept immutable bindings of type &T or &mut T for
T = u8, bool, u16, u32, usize, alongside existing scalar arguments.
Call sites must use explicit &place or &mut place with exactly matching
pointee type and mutability. The compiler resolves an existing local
scalar, flat scalar record field, or constant array element to a
bank-zero GPR address. Arguments evaluate left to right; temporary
call loans remain active across subsequent argument evaluation, including
nested calls, then end at the call boundary. Overlap checks prohibit
conflicting simultaneous loans and direct overlapping accesses. The
existing source ownership check rejects borrowing from moved records.
Shared loans may alias. Mutable loans to disjoint fields/constant indices
may coexist. No user-controlled numeric pointer is accepted by this ABI.

The reference parameter occupies one address byte in the static callee
frame. It uses the existing W/common-scratch convention. Dereference
loads/stores reload FSR with the address plus byte offset and clear
STATUS.IRP, then access INDF. FSR is not live across calls or RHS
evaluation; wide writes stage the RHS before storing. Static local
references retain the no-pointer-storage lowering. The simulator now
models INDF via FSR/IRP, including self-address reads as zero and ignored
writes. The inspection report marks parameter referents as abstract
rather than falsely assigning a concrete source owner to a callee.

This is a restricted bank-zero ABI, not general Rust pointer layout,
NLL or complete interprocedural borrow analysis. No forwarding existing
references, reborrowing, aggregate reference parameters, explicit lifetimes,
reference returns, escaping values, raw-pointer casts, or cross-bank
allocation. Call depth and static frame budgets still apply; raw
register and concurrent effects remain outside the source alias guarantee.
Nine reference ABI test definitions and two simulator addressing tests
are included. Exact-commit CI and silicon verification remain separate.
The original two Gemini programs remain unchanged and unsupported.
Next: verify the queued candidates before promotion, then expand aggregate
references and impl/method lowering or enum/match with explicit tests.


## CEP-08B1 — Copy enum and match lowering (candidate)

Private non-generic enums with exactly #[derive(Copy, Clone)] support
1..255 unit or single-u8 tuple variants, with implicit declaration-order
tags. The compiler uses one tag byte and, when needed, one payload byte.
The layout is internal, not a Rust foreign ABI guarantee. Enum locals
support constructor inference, explicit type annotation, same-type Copy,
and mutable assignment; the RHS is staged before overwriting the owner.
Match operates on a local enum snapshot, supports unit and tuple patterns,
wildcards, same-binding or-patterns and boolean guards in source order.
Unguarded patterns must cover all variants; guarded arms do not count
towards exhaustiveness. Invalid runtime tags trap. Arms can produce unit
statements, context-typed u8 results, or an enum value in enum initialization
and assignment. Pattern payload bindings have their own lexical scopes,
and conservative source CFG edges model guard failure and arm exit.
No non-Copy enum, explicit discriminant, match type inference, general
pattern matching, other payload types, enum fields in records, enum
parameter/return ABI, early return or impl support yet.

Seven test definitions cover enum state and Copy, nominal mismatch,
guard/or-pattern behavior, exhaustiveness, ownership across arms, nine
classic profiles, and the TRS-CH-002 ramp/hold transition sequence via
native simulator expectations. The latter is an adapted state-machine
subproblem, not the complete frozen controller benchmark or a Timer0
interrupt test. Both original challenges remain unchanged. Earlier
reference candidates remain subject to queued CI; do not claim verification
until the exact workflows succeed. Next: validate CI, extend enum-valued
record fields and aggregate reference parameters before method lowering.


## CEP-08B2 — enum-valued record fields (candidate)

Record fields may now be a supported scalar or a previously collected
nominal Copy enum. Enum declarations are collected before record layouts,
independent of source order. Mixed records use packed declaration-order
offsets with each enum's one/two byte representation; the 64-byte
aggregate limit and actual bank-zero budget continue to apply.
A Controller { mode: Mode, last_tick: u16 } with three variants
Idle/RampUp(u8)/Hold(u8) occupies four data bytes, excluding temporaries.

Enum-valued fields support constructor initialization, typed or inferred
field Copy into a local, nominal assignment, and direct match scrutinees.
Assignment stages its RHS before writing the field; match snapshots the
scrutinee once. Scalar projection APIs reject enum fields rather than
misreading their tags as u8. Enum field accesses observe the same source
field ordinal used by borrow checking. Whole records remain non-Copy:
existing mandatory source-flow move checking now includes EnumRecord.
Inspection exposes recursive field metadata while preserving the previous
ByteRecord/ScalarRecord representations for existing programs.

Eight regression test definitions cover forward declarations, typed
layout metadata, copy and assignment, snapshot behavior, move rejection,
disjoint scalar loans, nominal/immutable errors, all classic profiles,
and a combined controller tick-wrap and full ramp/hold transition test.
The combined test uses a local Controller and synthetic ticks, not ISR
or the frozen original. Aggregate reference parameters, impl methods,
early returns, general u8 checked +/- operators, nested aggregates,
raw pointers and Timer0 interrupt runtime remain separate work.
CEP-OWN-02A, CEP-OWN-02B and CEP-08B1 exact prior commits passed all
four CI workflows. This candidate requires its own CI. Neither frozen
Gemini acceptance program has been compiled or executed in full.


## CEP-OWN-03A — record reference parameter ABI (candidate)

Private functions accept &Record and &mut Record parameters for supported
nominal records, alongside scalar arguments. Call sites require an explicit
borrow of a named local record owner with exact nominal type and mutability.
The compiler passes one bank-zero address byte, not a record copy. The
callee resolves field type and byte offset from the nominal declaration;
scalar and Copy enum field reads and writes use FSR/INDF for the referenced
storage. Wide and enum writes stage the RHS before indirect stores.
Shared record references cannot write fields. Call loans cover the whole
owner and conflict with overlapping field loans, reads and writes as
appropriate. Existing scalar reference calls and static references retain
their previous lowering. Unknown record parameter types are rejected even
if the function is never called. The inspection API distinguishes abstract
record reference parameters from ordinary owned record layouts.

Seven regression test definitions cover multiple owners, scalar/enum field
updates, shared alias reads, nominal type and mutation errors, overlapping
call loans, source move checks, all classic profiles and a controller step
function called through &mut Controller with synthetic ticks and wraparound.
The latter is an adapted algorithm test, not the original controller.
No local whole-record references, forwarding/reborrowing record references,
reference returns, whole-referent moves, aggregate value ABI, nested records
or arrays inside records, inherent impl methods or early return yet.
The reference is limited to bank-zero addresses; raw SFR effects and ISR
concurrency are outside this alias model. CEP-08B2 passed all four CI
workflows at 1eb53e6a18333c302175a1d9a910cb62783ab30b. The current candidate
requires separate CI and neither frozen Gemini benchmark is accepted.
Next: validate this ABI, add inherent methods and receiver resolution with
source CFG integration, then early returns and hardware runtime.


## CEP-08C1 — inherent record methods (candidate)

Private non-generic inherent impl blocks on declared records support
methods with &self or &mut self receivers and up to two additional
parameters under the existing three-argument ABI limit. Methods may
return supported scalars or unit. Receiver methods are lowered to
internal functions with nominal Record::method keys, preserving source
spans and original self binding identity. The compiler resolves calls
on named local record owners, implicitly borrows the receiver, and
uses the same checked reference argument ABI and native field accesses
as explicit &Record / &mut Record calls. Method declarations are
collected before body lowering, independent of source order. Source
CFG inspection includes method bodies and receiver parameter bindings.
Existing scalar wrapping methods and array len remain separate.

The receiver borrow is conservatively active during subsequent argument
evaluation: Rust's two-phase borrow behavior is not implemented.
No method calls through existing reference parameters, receiver
reborrowing, by-value self, associated functions, UFCS, Self aliases,
explicit lifetimes, trait impls, generic impls or early returns yet.
Unknown records/methods, duplicate method definitions and incompatible
receiver mutability are rejected. Static RAM and hardware call-depth
budgets remain enforced.

Seven test definitions cover receiver writes, nominal resolution,
forward impl order, unit/bool/wide returns, source inspection,
alias/move rejection, all classic devices and the adapted controller
state sequence through ctrl.step(now). These remain candidate tests
until exact-commit CI passes. CEP-OWN-03A passed all four CI workflows
at dea418bfee8de22dc183e803a8a1e6517e3cf293. Neither frozen original
Gemini acceptance source is supported in full. Next: early return and
checked byte arithmetic, then static/global storage and Timer0/volatile
runtime integration.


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


## CEP-08D1 — scalar global storage and lexical unsafe (candidate)

Private static scalar declarations support u8, bool, u16, u32 and
target usize with literal initializers. Each receives a permanent
bank-zero allocation before foreground frames. Startup emits initialization
once per reset, not once per function invocation. Mutable statics require
a lexical unsafe block for reads and writes. Unsafe statement blocks
and single-tail-expression scalar unsafe blocks are supported; the unsafe
context is restored at block exit and is not inherited by a called function.
Immutable scalar statics cannot be written. Source inspection identifies
global bindings separately, initially initialized across function entries
and not killed on function exit. The compiler rejects local shadowing
of scalar statics, duplicate global value names and borrowing their storage.

Immutable literal static u8 tables reuse the existing constant-table
lowering, with no table payload in RAM. This subset does not implement
address identity of static arrays or a RETLW table placement guarantee.
Scalar statics are currently restricted to non-interrupt firmware;
the Timer2 memory partition is unchanged. Raw pointers, volatile access,
interrupt-shared globals, static reference creation, arbitrary constant
evaluation and mutable static arrays are not yet supported. Unsafe does
not disable type, borrow or memory-budget checks.

Seven regression definitions cover reset initialization and persistence,
mixed scalar types, static-table equivalence, lexical unsafe isolation,
invalid declarations, RAM exhaustion, source metadata and device profiles.
The candidate is not accepted until exact-commit CI passes. Both frozen
Gemini programs remain untouched. Next: establish explicit shared-memory
and interrupt initialization rules, then add restricted volatile MMIO
and Timer0 runtime with separate tests for torn reads and atomic access.


## CEP-08D2A — restricted volatile MMIO and static addresses (candidate)

Explicit private core::ptr imports of read_volatile/write_volatile are
recognized. Numeric pointer constants and direct numeric casts are restricted
to known PIC16F887 byte SFR addresses (including STATUS and INTCON);
the pointer type and mutability must match. A volatile access emits actual
bank selection and native file register operations; writes to STATUS are
rejected because they would violate the bank invariants. These are explicit
unsafe hardware accesses, not automatic peripheral configuration.

Direct address casts of matching scalar statics are recognized only as
non-escaping operands of volatile calls. They support integer pointees
and native little-endian reads/writes, including u16 and u32. Static
reference address syntax is resolved at compile time; no general Rust
raw pointer values, pointer arithmetic, arbitrary RAM addresses, aliases
of pointer constants, pointer return or local storage are supported.
All accesses require an explicit unsafe block and matching imports;
immutable pointers cannot be used for writes.

This candidate is limited to non-interrupt firmware. Volatile does not
imply atomicity, and interrupt-shared storage is not enabled by this patch.
Seven regression definitions cover banked SFR operations, wide static
round trips, direct casts, import validation and invalid pointer forms.
The original two Gemini fixtures remain unchanged. CEP-08C1 passed
all four CI checks; CEP-08C2 RustPIC/Linux/Windows passed, including
the verbatim original controller method regression. CEP-08D1 and
CEP-08D2A require their own CI confirmation. Next: interrupt-shared
storage with explicit initialization, Timer0 vector handling, context
preservation and atomic snapshot policy; no claim of complete challenge
execution or physical silicon verification yet.


## CEP-08D2B — opt-in Timer0 runtime and atomic shared counter (candidate)

PIC16F887 now has a separate candidate #[interrupt(timer0)] leaf mode.
It is mutually exclusive with Timer2. The vector at 0x0004 saves W,
STATUS and PCLATH using the existing interrupt ABI, tests and clears T0IF,
executes the leaf body, and restores context with RETFIE. The existing
foreground/leaf disjoint RAM and hardware return-stack budgets remain.
The reset path initializes scalar statics before foreground execution;
the ISR observes the same static storage addresses. Timer0 shared mutable
statics are restricted to u16, with writes and direct reads confined to
unsafe blocks in the handler. Foreground must use the explicit compiler
intrinsic atomic_read_u16(NAME). It saves the previous GIE state in a
private temporary, masks interrupts, reads both bytes, and restores GIE
only if it was originally enabled. It is not a general Rust atomic API.
Immutable statics remain readable. Volatile calls in interrupt firmware
are still rejected, not silently made atomic.

enable_timer0_interrupt() selects the internal instruction clock, assigns
the prescaler to WDT (Timer0 counts without prescaling), clears TMR0/T0IF,
enables T0IE/GIE and disables other interrupt sources via INTCON. The
handler uses the same restricted leaf budget and cannot call functions
or use source loops; the compiler reserves Timer0 control register writes
in foreground. No external clock, configurable prescaler, interrupt
nesting, multi-source dispatch or complete hardware concurrency model.
Timer0 simulation now arbitrates T0IE/T0IF/GIE at instruction boundaries,
without modelling entry latency; pending flags can coalesce if service
is delayed. This is not a guaranteed lossless elapsed-time clock.

Six regression definitions cover actual simulated overflow, 16-bit wrap,
startup initialization, GIE preservation, low-byte rollover, source metadata,
exclusive handlers and rejection of non-atomic foreground accesses.
These are candidate tests pending exact-commit CI. CEP-08D1 passed all four
workflows; CEP-08D2A compiler/AVR/Linux passed. Both frozen Gemini fixtures
remain unchanged. Next: verify these tests, support explicit freestanding
entry attributes and interrupt-safe restricted volatile MMIO, then evaluate
original-source versus corrected hardware runtime separately. No full
challenge or silicon execution claimed.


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


## CEP-08E1 — integer array fields (candidate)

Packed nominal records may contain fixed arrays of u8, u16, u32 or target
usize. The existing 64-byte aggregate ceiling and target frame budget
remain enforced. Literal/repeat initialization and Copy from an exact
matching local array are supported. Direct owned fields and borrowed
record parameter fields support indexed scalar reads/writes and len().
The receiver's nominal field layout determines the offset; the index is
evaluated once, with the existing usize high-byte guard and checked
dispatch. Indirect accesses use existing FSR/INDF record operations.
A field access is conservatively recorded at the entire array field
projection, not at a distinct nested element place. Shared receivers
cannot mutate. Whole record moves still require the source-flow check.
No nested arrays, bool arrays, general array-field assignment, borrowing
array elements inside records, slices or iterator lowering yet.

Seven candidate tests include ring update and wrap for the exact
MovingAvg field types, multiple owners, mixed width layout, dynamic
bounds, move and borrow checks, and classic target profiles. The two
ring update statements are identical to the frozen first challenge,
inside an inherent method harness; the full Filter trait and original
apply body are not yet supported. MovingAvg payload is 18 bytes
(16 array bytes plus a 2-byte usize), excluding frame temporaries.
The final CEP-08D3A commit a84d420 passed all four CI workflows,
including unchanged TRS-CH-002 native simulation with external Timer0
configuration. TRS-CH-001 remains pending. Next: iterator reduction
and verified RAM-efficient lowering, followed by restricted slice ABI
and trait dispatch. No frozen challenge source changed.


## CEP-08E2 — fused widening iterator reduction (candidate)

Recognizes fixed integer arrays and record array fields with the precise
pure iter().map(|&x| x as u32).sum() expression, including alpha-renamed
closure bindings. No iterator or closure heap/object is allocated.
The compiler validates the closure shape, source element type and
result width, then emits native loads and a bounded unrolled u32 sum
using one reusable four-byte element temporary and a carry temporary.
u8/u16/target usize elements are supported; the sum cannot overflow u32
because of the bounded array length and element range. u32 elements,
capturing closures, arbitrary map bodies, iterator storage and generic
Iterator trait implementations remain unsupported. Source flow observes
the array owner, so a moved record is not silently readable.
Six candidate tests cover host differential sums, shared receivers,
invalid expressions, all classic profiles and the frozen original
MovingAvg apply method body verbatim in an inherent-impl harness.
The enclosing trait declaration is not yet supported.

TRS-CH-002 remains verified at a84d420: 486 native instruction words,
23 foreground bank-zero variable bytes, and 44679 simulated cycles
for the external Timer0 stimulus sequence. The evidence test now
exports the exact source, HEX, decoded instruction listing and source
layout with ISR and Controller::step addresses. These new artifacts
require their own CI run. The next acceptance stage for TRS-CH-001
requires slices, trait dispatch and a proven recursive reduction.
A software stack is not inherently required for the specific checksum:
a side-effect-free bounded recurrence with wrapping addition can be
equivalently evaluated as an accumulator loop if the source structure,
termination and aliasing conditions are verified. No general recursion
support or full first-challenge execution is claimed.


## CEP-08E3 — shared u16 slice ABI (candidate)

Private functions may accept shared &[u16] parameters. A descriptor
occupies two bank-zero bytes: the compiler-produced base address and
element count (at most 32 elements because the backing arrays remain
bounded to 64 bytes). Callers can borrow a named local u16 array, a
constant open-ended suffix (including an empty suffix), or forward an
existing shared slice parameter. Call-site loans conservatively cover
the entire backing array. The callee can read indexed elements, len()
as target usize, and is_empty() as bool. The dynamic index is checked
against the actual descriptor length before FSR/INDF loads. No mutable
slices, escaping references, local slice bindings, dynamically sized
allocation, slice returns, or subslicing an existing slice yet. Bounds
failure enters the existing nonreturning fault loop. This is a private
target ABI, not Rust's general slice ABI.

Seven regression definitions cover distinct owners, empty/suffix slices,
forwarding, bounds checks, alias conflicts, restrictions and classic
profiles. The Windows iterator regression failure in workflow
48841753724 came from locating the frozen method using LF-only text;
the test now locates the next item independently of line endings.
The fixture and original method body are unchanged. Controller evidence
workflow 48841753744 passed with 486 instruction words, 23 foreground
variable slots and 44679 simulated cycles. The new slice candidate must
pass its own CI. Next: verified recursive checksum reduction using the
slice descriptor and bounded iteration, without a recursive hardware
call chain. Neither full TRS-CH-001 acceptance nor physical silicon
verification is claimed.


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


## CEP-08E5A — local trait contracts and concrete dispatch (candidate)

Private non-generic local traits may declare required methods with elided
&self / &mut self, up to two scalar arguments and scalar or unit results.
Implementations must target declared nominal records and match every
required method's receiver, parameter types and return type. Incomplete,
extra, duplicate and incompatible implementations are rejected. The
existing record receiver ABI handles calls on a concrete owner; multiple
record types may implement the same trait. Ambiguous method names on a
single record are conservatively rejected rather than using full Rust
method-resolution rules. Trait defaults, supertraits, generics,
associated items, UFCS and trait objects remain unsupported.

Six candidate regression definitions include the verbatim Filter trait,
MovingAvg record and trait implementation from TRS-CH-001 in a concrete
receiver harness, independent implementations, forward declarations,
signature mismatch and existing borrow/move checks. This is not yet
dynamic dispatch. Next: validate unique concrete implementor sets and
lower restricted borrowed dyn parameters with a proven devirtualization
contract; multiple implementations must not silently select one target.
Windows CRLF test correction passed all four workflows at 62cb8c9.
Shared Slice ABI RustPIC CI passed at b5061ea. Recursive reduction
and trait candidate require exact-commit CI results. Both frozen source
files remain unchanged.


## CEP-08E5B — singleton borrowed dyn devirtualization (candidate)

Private &dyn Trait / &mut dyn Trait parameters are supported only for
a declared local trait with exactly one validated nominal implementor
in the complete module. The descriptor is one bank-zero pointer byte.
Explicit borrows of the concrete owner and nonescaping reborrows of
matching dyn parameters are checked for nominal identity, mutability
and overlap. Method lookup is confined to the declared trait contract;
a concrete-only method or direct field access through dyn is rejected.
The compiler emits a direct CALL to the validated implementation,
with the same receiver pointer ABI. No vtable or dynamic runtime
selection is created. Zero or multiple implementors, trait-object
storage/returns, additional bounds and general dynamic dispatch are
unsupported. Four private function parameters are now admitted when
one is a dyn reference, subject to the unchanged scratch-byte budget.

Six candidate regressions cover direct native CALL encoding, the
verbatim frozen Filter trait and impl with its original dyn method-call
statement, shared/mutable forwarding, four-argument calls, ambiguity,
mutability and alias checks, and classic targets. The complete original
process function is not yet supported: zero-sized unit structs,
core::fmt::Write and formatting still remain.

Verified baseline: CEP-08E3 shared slices passed all four workflows
at b5061ea. CEP-08E4 recursive reduction passed all four workflows
at cfe5571, including the direct-call original checksum regression
with all 256 runtime u8 depths and maximum simulated hardware return
stack depth one. This is a structural reduction, not arbitrary
recursive call support. CEP-08E5A and CEP-08E5B need their own
exact-commit CI confirmation. Both frozen fixtures remain unchanged.


## CEP-08E6A — unit records and freestanding MMIO prerequisites (candidate)

Private unit structs (struct Sink;) have nominal ownership identity
but occupy zero object bytes. The existing private record reference
ABI passes a one-byte non-dereferenced sentinel for unit receivers.
Borrow and move checks continue to use source binding identities.
No raw pointer/address identity, unit struct fields or tuple structs
are introduced. Inferred fixed repeat arrays are admitted when the
element type is already known as a supported integer and the existing
64-byte layout limit is respected. Unconstrained integer fallback is
still rejected. Exact core::ptr::{read_volatile,write_volatile} call
paths now work without imports, preserving unsafe, supported address,
pointer mutability and interrupt restrictions. Other qualified paths
remain unsupported.

Six candidate tests cover zero object storage, nominal identity and
ownership, inferred [filtered;12]-style repeats, qualified MMIO with
independent GPIO output assertion, classic profiles, and a combined
four-argument process harness with the original checksum and a small
filter. The full MovingAvg + formatting process is not yet supported
or measured; frame pressure may require additional work. Both
CEP-08E5A (4305ec1) and CEP-08E5B (f1552d9) passed all four CI
workflows. No frozen source is changed. Next: validate the exact
core::fmt::Write sink contract, lower supported literal formatting
and byte iteration, and separately verify TXREG writes versus actual
configured UART transmission. No physical hardware claim.


## CEP-08E6B — specialized literal formatting and Write sink (candidate)

The exact core::fmt::Write import and a structurally verified unit
record implementation of write_str are admitted. The implementation
must iterate the supplied string's bytes in order, write each byte
to TXREG (0x19) with the qualified volatile intrinsic and return
Ok(()). Alpha-renamed string/byte/record identifiers are accepted;
arbitrary Write bodies, direct write_str calls, string values and
general Result/Iterator support are not implemented. The proof permits
eliminating the sink call and emitting the same volatile byte writes.
The source implementation is not replaced by an unvalidated stub.

let _ = writeln!(sink, literal, ...) accepts UTF-8 literal fragments,
escaped braces, decimal {} for established u16 and {:#010X} for
established u32 (lowercase 0x prefix plus eight uppercase digits).
Up to four scalar arguments are evaluated once, in order, before
output. The receiver must be a mutable owner or mutable record
reference with the validated sink contract. Decimal lowering uses
bounded repeated subtraction of powers of ten; hex lowering extracts
nibbles; newline is LF. No dynamic formatting, heap allocation or
general core::fmt implementation. The sink result is discarded only
in this explicitly supported wildcard statement form.

Five candidate regressions cover host-format differential boundaries,
UTF-8/escaped braces, verbatim original Write/writeln fragments,
argument evaluation and negative cases. They observe actual MOVWF
TXREG instructions with the UART disabled, not transmitted frames.
The source does not configure or pace UART writes, so no complete
serial transmission is promised. Unit-record/MMIO candidate
e747853 passed RustPIC CI and AVR, remaining checks ongoing at
the time of this entry. The complete frozen TRS-CH-001 source
still requires end-to-end acceptance and frame-budget validation.
Neither fixture is changed. Physical silicon verification remains
outstanding.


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
