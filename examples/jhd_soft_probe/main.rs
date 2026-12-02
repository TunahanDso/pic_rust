// Software I2C, open drain via TRISC. No MSSP dependency.
// RD0: bus stuck; RD1: no ACK; RD2: address ACK; RD3: text sent.
fn stage(value: u8) {
    write_reg(TRISD, 255);
    write_reg(PORTD, value);
    write_reg(TRISD, !value);
}
fn scl_high() {
    write_reg(TRISC, read_reg(TRISC) | 8);
    let mut timeout: u8 = 255;
    while (read_reg(PORTC) & 8) == 0 {
        timeout = timeout.wrapping_sub(1);
        if timeout == 0 { stage(1); loop {} }
    }
}
fn scl_low() { write_reg(TRISC, read_reg(TRISC) & 247); }
fn sda_high() { write_reg(TRISC, read_reg(TRISC) | 16); }
fn sda_low() { write_reg(TRISC, read_reg(TRISC) & 239); }
fn start() {
    sda_high();
    scl_high();
    if (read_reg(PORTC) & 16) == 0 { stage(1); loop {} }
    sda_low();
    scl_low();
}
fn stop() {
    scl_low();
    sda_low();
    scl_high();
    sda_high();
}
fn tx(value: u8) -> u8 {
    let mut b: u8 = value;
    let mut n: u8 = 8;
    while n != 0 {
        scl_low();
        if (b & 128) == 0 { sda_low(); } else { sda_high(); }
        scl_high();
        scl_low();
        b = b.wrapping_add(b);
        n = n.wrapping_sub(1);
    }
    sda_high();
    scl_high();
    let ack: u8 = read_reg(PORTC) & 16;
    scl_low();
    ack
}
fn send(value: u8) {
    let ack: u8 = tx(value);
    if ack != 0 { stop(); stage(2); loop {} }
}
fn command(value: u8) {
    start();
    send(124);
    send(128);
    send(value);
    stop();
    delay_ms(5);
}
fn character(value: u8) {
    start();
    send(124);
    send(64);
    send(value);
    stop();
    delay_ms(1);
}
fn main() {
    write_reg(SSPCON, 0);
    write_reg(TRISC, 255);
    write_reg(PORTC, 0);
    stage(1);
    delay_ms(100);
    start();
    let ack: u8 = tx(124);
    stop();
    if ack != 0 { stage(2); loop {} }
    stage(4);
    command(56);
    command(8);
    command(1);
    command(6);
    command(12);
    command(128);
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
