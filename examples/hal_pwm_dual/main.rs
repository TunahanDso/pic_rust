// Experimental PIC16F887, XT 4 MHz. Unloaded RC2/CCP1 and RC1/CCP2.
// 1 ms period; 25% on CCP1 and 75% on CCP2.
// The user must reserve both pins and Timer2. No live load or safety guarantee.
fn main() {
    hal_pwm_dual_prepare(4, 249, 250, 750);
    let mut connected: u8 = 0;
    while connected == 0 {
        connected = hal_pwm_dual_connect();
    }
    loop {}
}
