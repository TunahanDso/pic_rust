// MKT3811 Experiment 6 - PIC16F887, XT 4 MHz.
// RA0 increase, RA1 decrease, RA2 direction; active-high buttons.
// RC1/CCP2 -> L293D EN1; RC2 -> IN1; RC3 -> IN2.
// PWM: 250 Hz, 0..100%, 10% per press.
fn pressed(mask: u8) -> u8 {
    let mut hit: u8 = 0;
    if (read_reg(PORTA) & mask) != 0 {
        delay_ms(20);
        if (read_reg(PORTA) & mask) != 0 {
            hit = 1;
            while (read_reg(PORTA) & mask) != 0 {}
            delay_ms(20);
        }
    }
    hit
}

fn main() {
    write_reg(ANSEL, 0);
    write_reg(ANSELH, 0);
    write_reg(ADCON0, 0);
    write_reg(TRISA, 255);

    // Initial direction: CCW. RC1 input until PWM is initialized.
    write_reg(CCP2CON, 0);
    write_reg(T2CON, 0);
    write_reg(PORTC, 8);
    write_reg(TRISC, 243);

    // Timer2: PR2=249, prescaler=16; CCP2 mode=PWM.
    write_reg(PR2, 249);
    write_reg(TMR2, 0);
    write_reg(CCPR2L, 0);
    write_reg(CCP2CON, 12);
    write_reg(T2CON, 6);
    delay_ms(5);
    write_reg(TRISC, 241);

    let mut pwm: u8 = 0;
    let mut direction_count: u8 = 0;

    loop {
        let inc: u8 = pressed(1);
        if inc == 1 {
            if pwm < 250 {
                pwm = pwm.wrapping_add(25);
                write_reg(CCPR2L, pwm);
            }
        }

        let dec: u8 = pressed(2);
        if dec == 1 {
            if pwm > 0 {
                pwm = pwm.wrapping_sub(25);
                write_reg(CCPR2L, pwm);
            }
        }

        let change: u8 = pressed(4);
        if change == 1 {
            // Disable PWM before reversing the H-bridge.
            write_reg(CCPR2L, 0);
            delay_ms(100);

            direction_count = direction_count.wrapping_add(1);

            // For unsigned integers, n & 1 is equivalent to n % 2.
            if (direction_count & 1) == 1 {
                write_reg(PORTC, 4);
            } else {
                write_reg(PORTC, 8);
            }

            write_reg(CCPR2L, pwm);
        }
    }
}
