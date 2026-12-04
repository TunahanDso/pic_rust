fn main() {
    write_reg(PORTD, 0);
    write_reg(TRISD, 254);
    loop {
        let input: u8 = read_reg(PORTD) & 16;
        if input != 0 { write_reg(PORTD, 1); }
        else { write_reg(PORTD, 0); }
    }
}
