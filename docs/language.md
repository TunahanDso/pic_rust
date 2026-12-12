# Supported subset

Module-level functions: one main() and optional nonrecursive helpers with zero to three immutable u8 parameters and unit or u8 tail-expression result. Explicit initialized u8 locals; mutable assignment; lexical scopes; wrapping_add/sub; bitwise & | ^ !; == != < >= and literal boolean conditions; if/else; loop, while, break. Integer literals 0..255 except delay_ms literal 1..1000. Intrinsics gpio_high/low, read_reg, write_reg. SFR names are compiler intrinsics. No rustc semantics, references, general types, ownership, general concurrency, general Rust functions or arbitrary argument types. Restricted F887 Timer2 interrupt syntax is documented below. User calls in supported byte expressions preserve live common scratch in caller-owned bank-zero slots; nonrecursive static frames, RAM and call-depth limits still apply. 80 bank-zero RAM slots shared across function frames, 13 common scratch bytes, 2 delay counters. Large programs use paged flash. Raw registers require correct electrical configuration. See functions.md.

The current compiler accepts up to three immutable u8 parameters. Calls with multiple arguments evaluate left to right into caller-owned temporaries. Recursive calls remain unsupported.

Literal constant byte tables support 1–64 elements, for example `const MAP: [u8; 3] = [1, 4, 7];`. Read with `MAP[index]`. Constant out-of-range indices fail compilation. A dynamic bounds violation stops firmware in a self-loop. Lookup uses a comparison chain, so flash cost grows with table size.

Local fixed-size byte arrays support list and repeat initialization, indexing and mutable element assignment. A named struct may contain byte fields. Struct literals initialize those fields and mutable locals allow field assignment. Each byte occupies one bank-zero frame slot.

## Experimental Timer2 interrupt subset (PIC16F887 only)

`#[interrupt(timer2)] fn handler() { ... }` opts into the restricted leaf ISR mode; `enable_timer2_interrupt()` is foreground-only and explicitly enables Timer2 after configuration. One handler, unit/no arguments, seven local bytes, eight scratch bytes, PORTD only, no loops/calls/delay/aggregates/indexing; foreground max 64 variable bytes, six user calls plus delay and interrupt. Page-zero firmware max 2048 words. No other interrupts, nesting or physical qualification. See [ABI](interrupt-abi.md#cep-03c-native-timer2-candidate) and example.

## Checked F887 timer HAL

See [timer HAL](timer-hal.md): 11 compiler intrinsics for internal-clock Timer0/1/2 configuration, polling, flag clearing and Timer1/2 stop. Literal configuration only, non-interrupt firmware only, no ownership or general u16 type. Raw SFR API unchanged.

CEP-05B adds three checked F887 dual PWM intrinsics; see [PWM HAL](pwm-hal.md). Literal duty codes may exceed 255 (up to 1023), not general u16 values. Polling non-interrupt mode only.

CEP-05C: GPIO HAL (PORTC=2, PORTD=3) configure/read/write; write supports an ordinary byte expression. Static HAL-family resource conflicts rejected across all functions. See [GPIO HAL](gpio-hal.md). Raw SFR writes remain outside the checker.

CEP-05D adds native F887 ADC polling: hal_adc_sample(channel, clock_div, polls) -> u8 status; hal_adc_result_low/high() -> u8 guarded right-aligned result bytes. See [ADC HAL](adc-hal.md). No general u16 variable support, only two byte reads.

CEP-05E adds F887 polling TX HAL: `hal_uart_configure(baud)`, `hal_uart_send(value, polls) -> u8`, `hal_uart_flush(polls) -> u8`, `hal_uart_stop()`. See [UART HAL](uart-hal.md).

CEP-05F: `hal_uart_rx_enable() -> u8`, `hal_uart_receive(destination, polls) -> u8` and `hal_uart_rx_recover() -> u8`. Destination must be an existing mutable scalar u8; this special intrinsic writes it directly, not general references. See [UART RX HAL](uart-rx-hal.md).


## CEP-07A — typed boolean candidate

This development branch introduces a distinct `bool` scalar in the native
compiler, represented by a canonical byte (0 or 1) in the existing static
frame. Explicitly typed local bindings, assignment to mutable bindings,
boolean conditions, `!`, short-circuit `&&` / `||`, boolean equality and
inequality, and existing u8 comparisons as boolean values are supported
by the candidate. The frontend builds a typed boolean expression tree
and consumes it in native code generation. Existing direct literal and
u8 comparison condition lowering is retained.

```rust
fn main() {
    let mut enabled: bool = true;
    let mut count: u8 = 0;
    while enabled {
        count = count.wrapping_add(1);
        enabled = count < 3;
    }
    if !enabled && count == 3 {
        write_reg(PORTD, count);
    }
    loop {}
}
```

No implicit bool/u8 conversion. Both sides of a short-circuit expression
must compile, even if the right operand will never execute. Evaluation
is left to right. Bool storage is distinct from byte storage, including
the raw register and UART APIs. This initial slice is not a general
typed HIR/MIR: no inferred locals, bool parameters/returns/aggregates,
bool bitwise operators, ordered bool comparisons, bool ISR locals,
references, ownership, borrow checker or lifetime support. No claim of
full Rust compatibility. Five test definitions cover simulator output,
short circuit side effects, nested equality, negative cases and all nine
classic profiles. Tests have not been executed in the authoring
environment; exact-commit CI and silicon acceptance remain separate.

## CEP-07B — typed scalar call ABI (candidate)

Functions now accept zero to three immutable parameters individually typed `u8` or `bool`, with unit (implicit), `u8`, or `bool` tail-expression results. Both scalar types occupy one static byte; bool values remain canonical 0/1. Calls check parameter and result types, including in short-circuit operands, and preserve left-to-right evaluation and existing scratch spills. Boolean-returning calls are usable in conditions and boolean expressions. The semantic outline displays the actual supported scalar signature.

```rust
fn greater(a: u8, b: u8) -> bool { a > b }
fn choose(flag: bool, x: u8, y: u8) -> u8 {
    let mut result: u8 = y;
    if flag { result = x; }
    result
}
fn main() {
    let value: u8 = choose(greater(5, 2), 42, 99);
    write_reg(PORTD, value);
    loop {}
}
```

This supersedes CEP-07A's restriction on bool function parameters/results. No general inference, references, ownership, bool aggregates, bool ISR locals or general MIR yet. Existing ABI call-depth and RAM limits apply. Five new compiler regression test definitions and one outline test are included; exact-commit CI and physical acceptance remain separate.


## CEP-07C — bounded initializer-local scalar inference (candidate)

An initialized simple local may omit its type annotation when its initializer
establishes a supported scalar type. Inference uses explicit u8 suffixes,
known scalar bindings and constants, typed function results, byte field/index
access, supported byte-returning intrinsics, boolean literals, and supported
operators. Integer literals without a suffix can adopt a known u8 operand
type in an inferred binary expression, but cannot establish a type alone.
The same scalar storage and native lowering as explicit declarations are used.

```rust
fn main() {
    let mut count = 10u8;
    let enabled = true;
    let mut go = enabled && count < 12;
    while go {
        count = count.wrapping_add(1);
        go = count < 12;
    }
    if !go { write_reg(PORTD, count); }
    loop {}
}
```

This is not whole-function Rust inference: no later-use constraints, general
integer fallback to i32, uninitialized declarations, wildcard type annotation,
aggregate inference or general type variables. For example, `let n = 10;`
and `let b = 1 < 2;` are rejected in inferred initializers; use a supported
annotation or explicit u8 operand. Previously accepted explicitly typed
programs retain their existing contextual byte rules. The inference pass
does not emit instructions or allocate target memory. Existing lowering
checks intrinsic arguments, function signatures, mutability and resources.

Five regression test definitions cover simulator behavior, inferred call and
aggregate-member results, explicit/inferred HEX equivalence, negative type
cases and the nine classic device profiles. Exact-commit CI is required.


## CEP-OWN-01 — local whole-record ownership (candidate)

Private named records of u8 fields support inferred literal initialization
and direct whole-binding moves into a new local. Nominal record names
must match; records are non-Copy. Byte arrays with equal length support
whole-binding Copy. Scalars retain Copy behavior. An aggregate transfer
emits native byte loads/stores to the destination frame; there is no heap,
reference or runtime ownership flag. A mandatory source CFG definite-
initialization check runs for programs containing record moves and
rejects reachable use-after-move, double moves and reads/writes of fields
of a moved record. The ownership graph considers both literal condition
branches conservatively. Diagnostic location is the binding declaration
plus source block/operation, not yet the precise use site.

Supported: direct local initializers, lexical nested scopes, existing
conditionals and loops. Unsupported: aggregate reassignment/reinitialization,
partial moves, destructuring, Copy derive for records, references, escaping
values, general Drop, borrow checking, and full Rust dead-code or lifetime
semantics. This restricted check is not a proof of whole-language memory
safety, especially for raw register access or interrupt effects. Five new
ownership test definitions include native simulator expectations and
negative compiler cases; exact-commit CI and silicon remain pending.


## CEP-08A1 — local multi-byte unsigned integers (candidate)

Native local `u16` and `u32` values use two or four consecutive little-endian
bank-zero bytes. Explicit local declarations, suffix-anchored initializers,
local copies, mutable assignment, wrapping_add/wrapping_sub, bitwise AND/OR/XOR
and NOT, unsigned comparisons and explicit casts among u8/u16/u32 are supported
by the candidate. Casts from u8 require an established byte type; narrowing
keeps low bytes and widening zero-extends. Intermediate expressions allocate
statically budgeted temporaries; carry/borrow is propagated using native ALU flags.
No general + or - operator, signed type, multiplication/division, shifts,
wide function ABI, wide fields/arrays, wide statics or ISR wide locals yet.
Previously accepted narrow programs retain their lowering. Wide local types
participate in binding/access inspection and source dataflow.

Seven regression test definitions use host wrapping arithmetic/comparison
results and native simulation, including the second challenge's tick wrap
subproblem. Exact-commit CI and silicon validation remain separate. This is
not acceptance of either complete Gemini program.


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
