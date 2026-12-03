fn increment(value: u8) -> u8 {
    value.wrapping_add(1)
}
fn main() {
    let answer: u8 = increment(67);
    if answer == 68 { gpio_high(); }
    loop {}
}
