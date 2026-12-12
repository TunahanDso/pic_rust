use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};

const HANDLERS:&str=r#"
#[interrupt(uart_rx)]
fn rx(){let b:u8=read_reg(RCREG);write_reg(PORTD,b);}
#[interrupt(timer2)]
fn tick(){write_reg(PORTD,0x55);}
"#;
const SETUP:&str=r#"
write_reg(TRISD,0);
write_reg(TRISC,0xc0);
write_reg(SPBRG,25);
write_reg(BAUDCTL,0);
write_reg(TXSTA,0x24);
write_reg(RCSTA,0x90);
write_reg(PR2,249);
"#;

fn machine(enable:&str)->Machine{
    let s=format!("{HANDLERS} fn main(){{{SETUP}{enable}loop{{}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    m.run(200).unwrap();
    m
}

#[test]
fn compiler_dispatches_timer2_and_uart_rx_in_same_firmware(){
    let mut m=machine("write_reg(T2CON,5);enable_timer2_interrupt();enable_uart_rx_interrupt();");
    m.run(1000).unwrap();
    assert_eq!(m.latch(8),0x55);
    m.uart_receive(0xa6,false).unwrap();
    let mut observed=false;
    for _ in 0..4000{
        m.step().unwrap();
        if m.latch(8)==0xa6{observed=true;break}
    }
    assert!(observed);
    assert_eq!(m.uart_rx_len(),0);
    m.run(1000).unwrap();
    assert_eq!(m.latch(8),0x55);
    assert_eq!(m.memory(11)&0xc0,0xc0);
}

#[test]
fn pending_disabled_uart_source_is_not_consumed_by_timer2(){
    let mut m=machine("write_reg(T2CON,5);enable_timer2_interrupt();");
    m.uart_receive(0xa6,false).unwrap();
    m.run(4000).unwrap();
    assert_eq!(m.latch(8),0x55);
    assert_eq!(m.uart_rx_len(),1);
    assert_ne!(m.memory(0x0c)&0x20,0);
}

#[test]
fn pending_disabled_timer_source_is_not_acknowledged_by_uart(){
    let mut m=machine("write_reg(T2CON,5);enable_uart_rx_interrupt();");
    m.run(1000).unwrap();
    assert_ne!(m.memory(0x0c)&2,0);
    m.uart_receive(0xa6,false).unwrap();
    m.run(2000).unwrap();
    assert_eq!(m.latch(8),0xa6);
    assert_eq!(m.uart_rx_len(),0);
    assert_ne!(m.memory(0x0c)&2,0);
    assert!(m.stack.is_empty());
}

#[test]
fn unsupported_combinations_are_rejected(){
    for s in [
        "#[interrupt(uart_rx)]fn rx(){}fn main(){}",
        "#[interrupt(timer0)]fn tick(){}#[interrupt(uart_rx)]fn rx(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt(uart_rx)]fn rx(){}#[interrupt(uart_rx)]fn rx2(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt(uart_rx)]fn rx(){write_reg(RCREG,0);}fn main(){}",
        "#[interrupt(timer2)]fn tick(){let b=read_reg(RCREG);}#[interrupt(uart_rx)]fn rx(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt(uart_rx)]fn rx(){}fn main(){let b=read_reg(RCREG);}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt(uart_rx)]fn rx(){helper();}fn helper(){}fn main(){}",
        "fn main(){enable_uart_rx_interrupt();}",
    ]{
        assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
}
