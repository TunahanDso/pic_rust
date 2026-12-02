// Experiment 4: '*' means addition, '#' executes. Other fourth-column keys invalid.
// PIC16F887, XT 4 MHz, RD0..3 columns, RD4..7 rows, LCD write address 0x70.
fn wait_ssp() {
    let mut timeout: u8 = 255;
    while (read_reg(PIR1) & 8) == 0 {
        timeout = timeout.wrapping_sub(1);
        if timeout == 0 { loop {} }
    }
    write_reg(PIR1, read_reg(PIR1) & 247);
}
fn send_byte(value: u8) {
    write_reg(SSPBUF, value);
    wait_ssp();
    if (read_reg(SSPCON2) & 64) != 0 {
        write_reg(SSPCON2, 4);
        wait_ssp();
        loop {}
    }
}
fn expander(value: u8) {
    write_reg(SSPCON2, 1);
    wait_ssp();
    send_byte(112);
    send_byte(value);
    write_reg(SSPCON2, 4);
    wait_ssp();
}
fn nibble(value: u8) {
    expander((value | 8) & 251);
    expander(value | 12);
    expander((value | 8) & 251);
}
fn command(value: u8) {
    nibble(value & 240);
    let mut lo: u8 = value & 15;
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    nibble(lo);
    delay_ms(2);
}
fn character(value: u8) {
    nibble((value & 240) | 1);
    let mut lo: u8 = value & 15;
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    lo = lo.wrapping_add(lo);
    nibble(lo | 1);
    delay_ms(1);
}
fn lcd_init() {
    write_reg(TRISD, 255);
    write_reg(TRISC, 255);
    write_reg(SSPSTAT, 128);
    write_reg(SSPADD, 9);
    write_reg(SSPCON2, 0);
    write_reg(PIR1, read_reg(PIR1) & 247);
    write_reg(SSPCON, 40);
    delay_ms(50);
    nibble(48);
    delay_ms(5);
    nibble(48);
    delay_ms(1);
    nibble(48);
    delay_ms(1);
    nibble(32);
    command(40);
    command(12);
    command(6);
    command(1);
}
fn decode(raw: u8) -> u8 {
    let mut key: u8 = 255;
    if raw == 17 { key = 49; }
    if raw == 18 { key = 50; }
    if raw == 20 { key = 51; }
    if raw == 33 { key = 52; }
    if raw == 34 { key = 53; }
    if raw == 36 { key = 54; }
    if raw == 65 { key = 55; }
    if raw == 66 { key = 56; }
    if raw == 68 { key = 57; }
    if raw == 129 { key = 42; }
    if raw == 130 { key = 48; }
    if raw == 132 { key = 35; }
    key
}
fn scan() -> u8 {
    let mut col: u8 = 1;
    let mut key: u8 = 0;
    while col != 16 {
        write_reg(TRISD, 255);
        write_reg(PORTD, col);
        write_reg(TRISD, !col);
        delay_ms(1);
        let rows: u8 = read_reg(PORTD) & 240;
        write_reg(TRISD, 255);
        if rows != 0 {
            if key == 0 { key = decode(rows | col); }
            else { key = 255; }
        }
        col = col.wrapping_add(col);
    }
    key
}
fn read_key() -> u8 {
    let mut key: u8 = 0;
    loop {
        key = scan();
        if key != 0 {
            delay_ms(20);
            let again: u8 = scan();
            if key == again { break; }
        }
    }
    loop {
        let released: u8 = scan();
        if released == 0 {
            delay_ms(20);
            let again: u8 = scan();
            if again == 0 { break; }
        }
    }
    key
}
fn times10(value: u8) -> u8 {
    let twice: u8 = value.wrapping_add(value);
    let four: u8 = twice.wrapping_add(twice);
    let eight: u8 = four.wrapping_add(four);
    eight.wrapping_add(twice)
}
fn print_number(value: u8) {
    let mut rest: u8 = value;
    let mut hundreds: u8 = 0;
    let mut tens: u8 = 0;
    while rest >= 100 { rest = rest.wrapping_sub(100); hundreds = hundreds.wrapping_add(1); }
    if hundreds != 0 { character(hundreds.wrapping_add(48)); }
    while rest >= 10 { rest = rest.wrapping_sub(10); tens = tens.wrapping_add(1); }
    if hundreds != 0 { character(tens.wrapping_add(48)); }
    else if tens != 0 { character(tens.wrapping_add(48)); }
    character(rest.wrapping_add(48));
}
fn warning(kind: u8) {
    command(1);
    if kind == 2 {
        character(77);
        character(65);
        character(88);
        character(32);
        character(50);
        character(32);
        character(68);
        character(73);
        character(71);
        character(73);
        character(84);
        character(83);
    } else {
        character(73);
        character(78);
        character(86);
        character(65);
        character(76);
        character(73);
        character(68);
        character(32);
        character(73);
        character(78);
        character(80);
        character(85);
        character(84);
    }
    delay_ms(1000);
    command(1);
}
fn main() {
    lcd_init();
    loop {
        let mut a: u8 = 0;
        let mut b: u8 = 0;
        let mut na: u8 = 0;
        let mut nb: u8 = 0;
        let mut phase: u8 = 0;
        let mut error: u8 = 0;
        loop {
            let key: u8 = read_key();
            if key == 42 {
                if phase != 0 { error = 1; break; }
                if na == 0 { error = 1; break; }
                phase = 1;
                character(key);
            } else if key == 35 {
                if phase == 0 { error = 1; break; }
                if nb == 0 { error = 1; break; }
                character(key);
                break;
            } else {
                if key < 48 { error = 1; break; }
                if key >= 58 { error = 1; break; }
                let digit: u8 = key.wrapping_sub(48);
                if phase == 0 {
                    if na >= 2 { error = 2; break; }
                    let ten: u8 = times10(a);
                    a = ten.wrapping_add(digit);
                    na = na.wrapping_add(1);
                } else {
                    if nb >= 2 { error = 2; break; }
                    let ten: u8 = times10(b);
                    b = ten.wrapping_add(digit);
                    nb = nb.wrapping_add(1);
                }
                character(key);
            }
        }
        if error != 0 { warning(error); }
        else {
            command(192);
            print_number(a.wrapping_add(b));
            delay_ms(1000);
            delay_ms(1000);
            delay_ms(1000);
            command(1);
        }
    }
}
