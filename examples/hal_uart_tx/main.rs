// PIC16F887, XT 4 MHz, virtual TX only. 8N1 nominal 9600 baud.
fn main() {
    hal_gpio_configure(3, 0, 0);
    hal_uart_configure(9600);
    let a: u8 = hal_uart_send(79, 255);
    let b: u8 = hal_uart_send(75, 255);
    let mut done: u8 = 0;
    // A single flush has a bounded poll budget; retry explicitly if needed.
    while done == 0 {
        done = hal_uart_flush(255);
    }
    if (a & b) == 1 {
        hal_gpio_write(3, 1);
    }
    hal_uart_stop();
    loop {}
}
