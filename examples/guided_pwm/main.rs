// PIC16F887, XT 4 MHz, CCP1 on RC2, unloaded output.
fn main() {
    write_reg(TRISC, 255);
    write_reg(CCP1CON, 0);
    write_reg(T2CON, 0);
    write_reg(PR2, 249);
    write_reg(TMR2, 0);
    write_reg(CCPR1L, 125);
    write_reg(CCP1CON, 12);
    write_reg(T2CON, 6);
    delay_ms(5);
    write_reg(TRISC, 251);
    loop {}
}
