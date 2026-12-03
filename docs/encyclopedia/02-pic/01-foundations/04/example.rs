fn main() {
    let mut n: u8 = 3;
    while n != 0 {
        gpio_high();
        delay_ms(200);
        gpio_low();
        delay_ms(200);
        n = n.wrapping_sub(1);
    }
    loop {}
}
