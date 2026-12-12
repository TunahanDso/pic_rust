# CEP-14B — Paired Timer2 / EUSART RX leaf interrupt compiler

Candidate compiler 8a26234, integration tests b3f7b22.
PIC16F887, XT 4 MHz, page zero only. Two explicitly declared handlers:

```rust
#[interrupt(timer2)]
fn tick() { write_reg(PORTD, 0x55); }

#[interrupt(uart_rx)]
fn rx() {
    let byte: u8 = read_reg(RCREG);
    write_reg(PORTD, byte);
}

fn main() {
    write_reg(TRISD, 0);
    write_reg(TRISC, 0xc0);
    write_reg(SPBRG, 25);
    write_reg(BAUDCTL, 0);
    write_reg(TXSTA, 0x24);
    write_reg(RCSTA, 0x90);
    write_reg(PR2, 249);
    write_reg(T2CON, 5);
    enable_timer2_interrupt();
    enable_uart_rx_interrupt();
    loop {}
}
```

Single vector at 4 and one existing W/STATUS/PCLATH context frame.
Timer2 dispatch precedes UART RX, regardless of declaration order.
Each checks its PIE1 enable and PIR1 flag. Timer2 is acknowledged
before its leaf body; RCIF is hardware-owned, cleared by draining the
FIFO. Bank zero is restored on both taken and skipped paths.
Both sources share the existing isolated ISR scratch and local RAM;
their bodies execute sequentially, never nested. The foreground
enable intrinsics activate PEIE/GIE immediately, so configure all
peripherals first. UART RX intrinsic does not configure baud or CREN.

The RX leaf alone can read RCREG; writes rejected. It must consume
received data to avoid repeated interrupts; the compiler does not
prove this liveness property. No automatic overrun/framing-error
recovery yet. PORTD output is an example, not a general pin ownership
guarantee. No HAL calls, static shared arrays, arbitrary unsafe code,
ISR calls, looping ISR bodies, general multi-source mixing or
reentrancy. Existing single-source modes retained; UART-only,
Timer0+UART and freestanding+UART are deliberately rejected for now.
Timing remains an instruction-boundary model, not physical qualification.

Tests cover generated firmware, disabled-but-pending flags, correct
FIFO consumption and unsupported profiles. CI evidence is required
before marking this candidate verified. CH-005 remains incomplete.
