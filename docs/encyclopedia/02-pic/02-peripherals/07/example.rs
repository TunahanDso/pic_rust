fn main() {
    // Only one column driven high at a time; other columns high impedance.
    // Rows RD4..RD7 use external pull-down resistors.
    write_reg(TRISD, 255);
    loop {
        let mut column: u8 = 1;
        while column != 16 {
            write_reg(TRISD, 255);
            write_reg(PORTD, column);
            write_reg(TRISD, !column);
            delay_ms(1);
            let rows: u8 = read_reg(PORTD) & 240;
            // Inspect rows and column with Proteus debugger / logic analyser.
            if rows != 0 { delay_ms(20); }
            write_reg(TRISD, 255);
            column = column.wrapping_add(column);
        }
    }
}
