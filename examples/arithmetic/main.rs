fn main() {
    let a: u8 = 12;
    let b: u8 = 56;
    let result: u8 = a.wrapping_add(b);
    if result == 68 {
        gpio_high();
    } else {
        gpio_low();
    }
    loop { delay_ms(1000); }
}
