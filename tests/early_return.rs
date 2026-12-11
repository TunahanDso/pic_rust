use rustpic::{build,analyze_source_flow,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(50000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn checked_byte_arithmetic_matches_host(){
    for (a,b) in [(0u8,0u8),(0,255),(255,0),(127,128),(42,7),(255,255)]{
        for (op,expected) in [("+",a.checked_add(b)),("-",a.checked_sub(b))]{
            let s=format!("fn main(){{write_reg(PORTD,7);let a={a}u8;let b={b}u8;let n=a{op}b;write_reg(PORTD,n);loop{{}}}}");
            assert_eq!(run(&s),expected.unwrap_or(7),"{a} {op} {b}");
        }
    }
}
#[test]
fn early_return_preserves_narrow_wide_and_bool_results(){
    let s="fn f(x:u8)->u8{if x==1{return 40;}99} fn g(x:u16)->u16{if x==65535{return x.wrapping_add(1);}99} fn h(x:bool)->bool{if x{return true;}false} fn main(){let n=f(1)+2;if g(65535)==0&&h(true){write_reg(PORTD,n);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn explicit_final_return_and_unit_return(){
    let s="fn f()->u32{return 65536u32;} fn g(p:&mut u8){*p=42;return;*p=99;} fn main(){let mut n=0u8;g(&mut n);if f()==65536{write_reg(PORTD,n);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn early_exit_inside_loop_and_source_flow(){
    let s="fn f(n:u8)->u8{while n==1{return 42;}0} fn main(){let n=f(1);write_reg(PORTD,n);loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn returning_branch_does_not_poison_remaining_owner(){
    let s="struct C{x:u8} fn f(flag:bool)->u8{let c=C{x:42};if flag{let moved=c;return moved.x;}c.x} fn main(){let n=f(false);write_reg(PORTD,n);loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn invalid_return_and_arithmetic_types(){
    for s in [
        "fn f()->u8{return;} fn main(){}",
        "fn f(){return 1;} fn main(){}",
        "fn f()->u16{return true;} fn main(){}",
        "fn f()->u8{if true{return 1;}} fn main(){}",
        "fn main(){return;}",
        "fn main(){let a=1u8;let n=a+true;}",
        "fn main(){let a=1u8;let n=a+1u16;}",
        "fn main(){let n=1+2;}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn frozen_controller_method_body_exact_with_synthetic_ticks(){
    // Extract the original impl verbatim. Only the surrounding runtime and
    // flash table declaration are adapted; the method itself is not rewritten.
    let frozen=include_str!("fixtures/gemini_challenge/controller.rs");
    let start=frozen.find("impl Controller {").unwrap();
    let end=frozen[start..].find("\n// 3.").unwrap()+start;
    let original_impl=&frozen[start..end];
    let prefix="#[derive(Copy, Clone)] enum Mode{Idle,RampUp(u8),Hold(u8)} struct Controller{mode:Mode,last_tick:u16} const DUTY_LUT:[u8;8]=[0,15,35,70,120,180,225,255];";
    let main="fn main(){let mut c=Controller{mode:Mode::Idle,last_tick:65530};let mut now=65530u16;let mut i=0u8;while i<17{now=now.wrapping_add(9);let early=c.step(now);write_reg(PORTD,early);now=now.wrapping_add(1);let out=c.step(now);write_reg(PORTD,out);i=i+1;}loop{}}";
    let s=format!("{prefix}\n{original_impl}\n{main}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut seen=Vec::new();let mut last=0;
    for _ in 0..100000{m.step().unwrap();let n=m.latch(8);if n!=last{seen.push(n);last=n;}}
    assert_eq!(seen,vec![15,35,70,120,180,225,255,225,180,120,70,35,15,0]);
}
#[test]
fn classic_targets_compile_early_return(){
    for d in DEVICES{
        let s="fn f(n:u8)->u8{if n<7{return n+1;}0} fn main(){if f(1)==2{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
