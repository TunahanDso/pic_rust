// PIC16F887, XT 4 MHz, nominal 9600 baud TX.
fn main() {
    write_reg(TRISC, 255);
    write_reg(RCSTA, 0);
    write_reg(TXSTA, 36);
    write_reg(SPBRG, 25);
    write_reg(RCSTA, 128);
    loop {
        while (read_reg(PIR1) & 16) == 0 {}
        write_reg(TXREG, 85);
        delay_ms(100);
    }
}
