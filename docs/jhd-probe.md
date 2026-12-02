# JHD diagnostic

Build `cargo run --release -- examples/jhd_probe/main.rs jhd_probe.hex`. Do not press keys. One column is driven high at a time. RD0 high: before I2C START completion; RD1 high: START completed, waiting for address ACK; RD2 high: address ACK received, STOP/init/text in progress; RD3 high: all operations completed. Expected LCD text RUSTPIC. Errors halt at the last stage. The probe uses alternate documented command control byte 0x80 and function set 0x28; main calculator is unchanged. Verify in Proteus; compilation alone does not validate the device model.
