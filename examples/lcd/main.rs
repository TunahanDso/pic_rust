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
fn main() {
    lcd_init();
    character(82);
    character(85);
    character(83);
    character(84);
    character(80);
    character(73);
    character(67);
    loop {}
}
