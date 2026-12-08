// PIC16F887, XT 4 MHz. Unloaded RD0 output, no interrupts.
fn main() {
    write_reg(TRISD, 254);
    write_reg(PORTD, 0);
    // 250 * 4 * 10 instruction cycles = nominal 10 ms.
    hal_timer2_configure(4, 10, 249);
    loop {
        if hal_timer2_elapsed() == 1 {
            hal_timer2_clear();
            write_reg(PORTD, read_reg(PORTD) ^ 1);
        }
    }
}
