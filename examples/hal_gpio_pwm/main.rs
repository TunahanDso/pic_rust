// Experimental F887: PORTD high nibble inputs, low nibble outputs.
// Unloaded outputs; use external defined logic levels on input pins.
// PORTC reserved by dual PWM.
fn main() {
    hal_gpio_configure(3, 240, 0);
    hal_pwm_dual_prepare(4, 249, 250, 750);
    while hal_pwm_dual_connect() == 0 {}
    loop {
        let sampled: u8 = hal_gpio_read(3);
        if (sampled & 128) == 128 {
            hal_gpio_write(3, 1);
        } else {
            hal_gpio_write(3, 0);
        }
    }
}
