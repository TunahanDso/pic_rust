// Experimental PIC16F887, XT 4 MHz, unloaded RD0 and RC0 GPIO outputs.
// Timer2: PR2=249, prescale=1, postscale=1 (nominal 250 us period).
// RD0 latches high after the first Timer2 interrupt; foreground continues.
// No external load, real timing or silicon qualification claimed.
#[interrupt(timer2)]
fn on_timer2() {
    let x: u8 = 1;
    write_reg(PORTD, x);
}

fn add(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

fn main() {
    write_reg(TRISD, 254);
    write_reg(TRISC, 254);
    write_reg(PORTD, 0);
    write_reg(PR2, 249);
    write_reg(T2CON, 4);
    enable_timer2_interrupt();
    let x: u8 = 10u8.wrapping_add(add(1, 2));
    if x == 13 {
        write_reg(PORTC, 1);
    }
    loop {}
}
