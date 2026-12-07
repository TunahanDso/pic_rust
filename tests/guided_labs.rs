use rustpic::{build,CLOCK_HZ};
#[test]
fn guided_lab_sources_compile() {
    for (name,src) in [
        ("GL01",include_str!("../examples/blink/main.rs")),
        ("GL02",include_str!("../examples/guided_button/main.rs")),
        ("GL03",include_str!("../examples/keypad_scan/main.rs")),
        ("GL04",include_str!("../examples/lcd/main.rs")),
        ("GL05",include_str!("../examples/guided_pwm/main.rs")),
        ("GL06",include_str!("../examples/guided_uart/main.rs")),
    ] {
        let b=build(src,"pic16f887",CLOCK_HZ).unwrap_or_else(|e|panic!("{name}: {e}"));
        assert!(b.words>0 && b.words<=b.flash_words);
        assert!(b.hex.ends_with(":00000001FF\n"));
    }
}
