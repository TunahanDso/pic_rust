// F887 XT 4 MHz, UART echo using bounded polling. PORTD error marker.
fn main() {
    hal_gpio_configure(3, 0, 0);
    hal_uart_configure(9600);
    let enabled: u8 = hal_uart_rx_enable();
    let mut data: u8 = 0;
    if enabled == 1 {
        loop {
            let status: u8 = hal_uart_receive(data, 255);
            if status == 1 {
                let sent: u8 = hal_uart_send(data, 255);
                hal_gpio_write(3, sent);
            } else if status == 3 {
                let recovered: u8 = hal_uart_rx_recover();
                hal_gpio_write(3, 128 | recovered);
            } else if status == 2 {
                hal_gpio_write(3, 64);
            }
        }
    }
    loop {}
}
