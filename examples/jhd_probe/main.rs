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
fn command(value: u8) {
    write_reg(SSPCON2, 1);
    wait_ssp();
    send_byte(124);
    send_byte(128);
    send_byte(value);
    write_reg(SSPCON2, 4);
    wait_ssp();
    delay_ms(5);
}
fn character(value: u8) {
    write_reg(SSPCON2, 1);
    wait_ssp();
    send_byte(124);
    send_byte(64);
    send_byte(value);
    write_reg(SSPCON2, 4);
    wait_ssp();
    delay_ms(1);
}
fn lcd_init() {
    write_reg(TRISC, 255);
    write_reg(SSPSTAT, 128);
    write_reg(SSPADD, 9);
    write_reg(SSPCON2, 0);
    write_reg(PIR1, read_reg(PIR1) & 247);
    write_reg(SSPCON, 40);
    delay_ms(50);
    command(40);
    command(8);
    command(1);
    command(6);
    command(12);
    command(128);
}

fn stage(value: u8) {
    write_reg(TRISD, 255);
    write_reg(PORTD, value);
    write_reg(TRISD, !value);
}
fn main() {
    stage(1);
    write_reg(TRISC, 255);
    write_reg(SSPSTAT, 128);
    write_reg(SSPADD, 9);
    write_reg(SSPCON2, 0);
    write_reg(PIR1, read_reg(PIR1) & 247);
    write_reg(SSPCON, 40);
    delay_ms(100);
    write_reg(SSPCON2, 1);
    wait_ssp();
    stage(2);
    send_byte(124);
    stage(4);
    write_reg(SSPCON2, 4);
    wait_ssp();
    lcd_init();
    character(82);
    character(85);
    character(83);
    character(84);
    character(80);
    character(73);
    character(67);
    stage(8);
    loop {}
}
