# CEP-14D1 — Explicit shared byte memory
Candidate compiler fc972a5; integration fixture 16aebed. CI required.
PIC16F887 Timer2 or paired Timer2/UART RX mode.

Private static mut u8 and [u8; 1..8] with literal initializers
are allocated in foreground bank-zero global storage, before
interrupts are enabled. Ordinary mutable static accesses, including
unsafe direct accesses, are rejected in this mode.

- atomic_read_u8 / atomic_write_u8: one shared byte load/store,
  in foreground or ISR. Existing Timer0 policy retained.
- atomic_exchange_u8(NAME,new): foreground only; evaluates new
  before masking GIE, captures old byte and writes new byte,
  restores prior GIE, returns old byte. Does not make evaluation
  of new or a surrounding expression part of the critical section.
- shared_read_or_zero(NAME,index): returns selected byte or zero
  for any invalid u8 index.
- shared_write_if_valid(NAME,index,value): evaluates index then
  value once, writes selected byte or no-op on invalid index.

Array dispatch uses bounded direct file-register accesses and
branches, not FSR/INDF, so no new interrupt context registers are
needed. Only the actual byte load/store is atomic, not compound
operations or multiple accesses. Code size and latency scale with
array length. Zero is not a distinct error indicator.
The caller must enforce ownership, publication order and ring
full/empty policy; a one-byte ready mailbox may coalesce events.
The UART fixture sends one frame at a time, not a lossless FIFO
claim. General critical-section blocks, atomic multi-byte
snapshots in Timer2 mode, UART recovery and physical deadline
validation remain pending. Existing Timer0 wide snapshot unchanged.
