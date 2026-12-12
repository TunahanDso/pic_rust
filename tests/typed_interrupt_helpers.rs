use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};

fn run(body:&str,helpers:&str)->u8{
    let source=format!("#[interrupt(timer2)]fn tick(){{{body}}}{helpers} fn main(){{write_reg(TRISD,0);write_reg(PR2,249);write_reg(T2CON,5);enable_timer2_interrupt();loop{{}}}}");
    let b=build(&source,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    m.run(5000).unwrap();
    assert!(m.stack.is_empty() || m.interrupt_active());
    m.latch(8)
}

#[test]
fn nested_arguments_preserve_live_expression_and_argument_order(){
    let helpers=r#"
#[interrupt_helper(timer2)]
fn inc(x:u8)->u8{x.wrapping_add(1)}
#[interrupt_helper(timer2)]
fn mix(a:u8,b:u8)->u8{a.wrapping_sub(b)}
"#;
    assert_eq!(run("write_reg(PORTD,0x80 ^ mix(inc(5),inc(7)));",helpers),0x7e);
}

#[test]
fn nested_native_calls_preserve_caller_expression_scratch(){
    let helpers=r#"
#[interrupt_helper(timer2)]
fn inc(x:u8)->u8{x.wrapping_add(1)}
#[interrupt_helper(timer2)]
fn mix(a:u8,b:u8)->u8{a ^ inc(b)}
"#;
    assert_eq!(run("write_reg(PORTD,mix(0x55,0x0f));",helpers),0x45);
}

#[test]
fn byte_return_explicit_and_unit_parameter(){
    let helpers=r#"
#[interrupt_helper(timer2)]
fn choose(x:u8)->u8{if x==0{return 0x99;}return x;}
#[interrupt_helper(timer2)]
fn send(x:u8){write_reg(PORTD,x);}
"#;
    assert_eq!(run("send(choose(0));",helpers),0x99);
    assert_eq!(run("send(choose(0x17));",helpers),0x17);
}

#[test]
fn typed_helper_contract_rejects_unsupported_cases(){
    for s in [
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(x:u16){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(x:bool){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(x:&u8){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(x:u8,y:u8,z:u8){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a()->u16{1}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a()->u8{}fn main(){}",
        "#[interrupt(timer2)]fn tick(){let v=a();}#[interrupt_helper(timer2)]fn a(){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){a();}#[interrupt_helper(timer2)]fn a(x:u8){}fn main(){}",
        "#[interrupt(timer2)]fn tick(){}#[interrupt_helper(timer2)]fn a(x:u8)->u8{x}fn main(){let v=a(1);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
