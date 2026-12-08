// Experimental PIC16F887, XT 4 MHz, AN0, VDD/VSS reference.
// Unloaded PORTD outputs; RD7 is a timeout marker.
// Inject a defined AN0 code in the simulator host API before running.
fn main() {
    hal_gpio_configure(3, 0, 0);
    loop {
        let ok: u8 = hal_adc_sample(0, 32, 64);
        if ok == 1 {
            let hi: u8 = hal_adc_result_high();
            // Top two bits of the full 10-bit sample, displayed on RD1:RD0.
            hal_gpio_write(3, hi);
        } else {
            hal_gpio_write(3, 128);
        }
        delay_ms(10);
    }
}
