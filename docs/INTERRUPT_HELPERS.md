# CEP-14C1 — Native Timer2 interrupt helper calls

Candidate compiler 4ff35ca; integration tests d2d6e2c. CI pending
at documentation time. This is a bounded extension of CEP-14B,
not a general reentrant ABI or complete CH-005 implementation.

```rust
#[interrupt(timer2)]
fn tick() { update(); }

#[interrupt_helper(timer2)]
fn update() {
    let value: u8 = 42;
    write_reg(PORTD, value);
}
```

Explicit Timer2-only helpers are private zero-argument unit functions.
Native CALL/RETURN, not textual substitution. They are emitted
after the common ISR RETFIE and before the reset entry, on page zero.
Ordinary foreground functions cannot call these helpers, and helpers
cannot call ordinary foreground functions. UART RX cannot call
Timer2 helpers. The existing Timer0 and freestanding profiles keep
their restrictions.

## Stack budget

With any helper declaration, the conservative maximum path is:
4 foreground user calls + 1 delay subroutine + 1 interrupt return
address + 2 interrupt helper calls = 8 entries. Without helpers
the established foreground budget remains 6 user calls.
Both reachable and unused helper graphs are checked for recursion
and depth; at most two helper calls can be active. No nested IRQs.
This is a static bound, not an ISR worst-case execution-time proof.

## RAM and context

Existing leaf locals 0x69..0x6f and private scratch 0x60..0x68
remain isolated from foreground. Helper frames are placed above the
high-water mark of both source bodies and above earlier helper
frames; allocation failure rejects programs instead of aliasing
live storage. This deliberately conservative allocation may reject
programs that could fit with liveness-based frame reuse. Unit calls
with no live expression scratch do not need an argument or return
ABI. The common interrupt context preserves W, STATUS and PCLATH.
No new arbitrary pointer, FSR, shared static array, HAL, loop,
delay, checked arithmetic or reentrant functionality is granted.

## Verification

Native test attempts all eight stack entries, checks nested caller
locals and return ordering and foreground resumption. Rejection
fixtures cover recursion, over-depth, cross-domain calls, unsupported
signatures, delay/loop and aggregate frame exhaustion. Do not label
these passing without actual CI results. Physical hardware validation
and real-time latency/WCET remain pending.

Next: typed helper ABI and safe shared state, then bounded GPIO/table
and UART recovery operations required for real applications.


## CEP-14C2 — Typed byte ABI

C1 integration CI 49032419841 completed successfully, including
the eight-entry native stack fixture. C2 candidate bd7f215, tests
c8f9b9b; separate CI confirmation required.

Timer2 helpers now accept zero to two u8 value parameters and
return unit or u8. One argument and a byte result use W; two
arguments use ISR-only scratch 0x60/0x61. Callee parameters are
copied into private fixed frames. Live caller expression scratch
is spilled to private caller RAM and restored around the native
CALL; the result is preserved through private temporary 0x68.
The high-water mark includes argument staging and spill storage.
The existing two-helper-depth and four-foreground-depth bounds
are unchanged. Source-level nested argument evaluation does not
itself increase active hardware CALL depth.

Explicit byte returns and byte tail expressions are supported.
References, bool/wide values, more than two arguments, cross-domain
calls, recursion, and exhausted ISR RAM remain rejected. No new
HAL access, arrays, reentrant interrupt support or real-time
deadline guarantees. Tests cover nested arguments, noncommutative
argument order, caller scratch across helper-to-helper calls,
explicit returns and signature restrictions.
