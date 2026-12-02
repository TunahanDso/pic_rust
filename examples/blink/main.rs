fn main() {
    loop {
        gpio_high();
        delay_ms(500);
        gpio_low();
        delay_ms(500);
    }
}
