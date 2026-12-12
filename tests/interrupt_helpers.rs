use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};

const PROGRAM:&str=r#"
#[interrupt(timer2)]
fn tick(){
    let caller:u8=0x51;
    first();
    write_reg(PORTD,caller);
}
#[interrupt_helper(timer2)]
fn first(){
    let caller:u8=0x32;
    second();
    write_reg(PORTD,caller);
}
#[interrupt_helper(timer2)]
fn second(){
    let local:u8=0x13;
    write_reg(PORTD,local);
    return;
}
fn main(){
    write_reg(TRISD,0);
    write_reg(TRISC,0);
    write_reg(PR2,249);
    write_reg(T2CON,5);
    enable_timer2_interrupt();
    f1();
    write_reg(PORTC,0x42);
    loop{}
}
fn f1(){f2();}
fn f2(){f3();}
fn f3(){f4();}
fn f4(){delay_ms(10);}
"#;

#[test]
fn native_calls_preserve_all_frames_at_full_hardware_stack_depth(){
    let b=build(PROGRAM,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    let mut peak=0;
    let mut values=Vec::new();
    let mut last=m.latch(8);
    for _ in 0..30_000{
        m.step().unwrap();
        peak=peak.max(m.stack.len());
        let now=m.latch(8);
        if last!=now{values.push(now);last=now;}
        if m.latch(7)==0x42{break}
    }
    assert_eq!(m.latch(7),0x42,"foreground must resume");
    assert_eq!(peak,8,"4 foreground calls + delay + IRQ + 2 helpers");
    assert!(values.windows(3).any(|w|w==[0x13,0x32,0x51]));
    assert!(m.stack.is_empty());
    assert!(!m.interrupt_active());
}

#[test]
fn helper_domain_and_call_depth_rejections(){
    for s in [
        "#[interrupt_helper(timer2)]fn helper(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){a();}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){b();}#[interrupt_helper(timer2)]fn b(){c();}#[interrupt_helper(timer2)]fn c(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(){}fn main(){a();}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt(uart_rx)]fn rx(){a();}#[interrupt_helper(timer2)]fn a(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){ordinary();}fn ordinary(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){delay_ms(1);}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){loop{}}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(x:u8){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a()->u8{1}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(){}fn main(){f1();}fn f1(){f2();}fn f2(){f3();}fn f3(){f4();}fn f4(){f5();}fn f5(){}",
    ]{
        assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
}

#[test]
fn simultaneous_static_frames_must_fit_isr_ram(){
    let s=r#"
#[interrupt(timer2)]
fn tick(){let a=1u8;let b=2u8;let c=3u8;helper();write_reg(PORTD,a^b^c);}
#[interrupt_helper(timer2)]
fn helper(){let a=1u8;let b=2u8;let c=3u8;let d=4u8;let e=5u8;write_reg(PORTD,a^b^c^d^e);}
fn main(){}
"#;
    assert!(build(s,TARGET,CLOCK_HZ).is_err());
}
