// PIC16F887, RD4 input, RD0 LED.
fn main() {
    write_reg(PORTD, 0);
    write_reg(TRISD, 254);
    loop {
        if (read_reg(PORTD) & 16) != 0 { gpio_high(); }
        else { gpio_low(); }
    }
}
