# GPIO I2C probe

Build `cargo run --release -- examples/jhd_soft_probe/main.rs jhd_soft_probe.hex`. MSSP disabled; open drain emulated using TRISC, PORTC latch zero. SCL clock rate depends on generated instruction overhead. RD0 high: bus stuck or START not reached; RD1 high: NACK on address/control/data; RD2 high: address accepted, text sequence underway; RD3 high: all bytes acknowledged and sent. No buttons pressed. Expected RUSTPIC if LCD protocol is compatible. Existing model does not verify GPIO I2C; Proteus testing required.
