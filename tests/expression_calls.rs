use rustpic::{build,simulator::Machine,DEVICES,CLOCK_HZ,TARGET};
fn execute(source:&str,target:&str)->u8{
    let b=build(source,target,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    m.run(30_000).unwrap();
    assert!(m.stack.is_empty());
    m.latch(6)
}
#[test]
fn nested_calls_across_all_profiles(){
    let s="fn add(a:u8,b:u8)->u8{a.wrapping_add(b)}
    fn inc(a:u8)->u8{a.wrapping_add(1)}
    fn main(){let x:u8=100u8.wrapping_sub(add(inc(4),20u8.wrapping_add(inc(1))));
    write_reg(PORTB,x);loop{}}";
    for d in DEVICES{assert_eq!(execute(s,d.id),73,"{}",d.id);}
}
#[test]
fn nested_live_scratch_in_callee_and_condition(){
    let s="fn g(x:u8)->u8{x.wrapping_add(2)}
    fn f(x:u8)->u8{x.wrapping_sub(g(3))}
    fn main(){if 10u8.wrapping_add(f(9))==14u8{write_reg(PORTB,77);}else{write_reg(PORTB,0);}loop{}}";
    assert_eq!(execute(s,TARGET),77);
}
#[test]
fn evaluation_order_and_zero_arg_result(){
    let s="fn first()->u8{write_reg(PORTB,9);4}
    fn second()->u8{let a:u8=read_reg(PORTB);a.wrapping_add(1)}
    fn main(){write_reg(TRISB,0);let x:u8=first().wrapping_sub(second());write_reg(PORTB,x);loop{}}";
    assert_eq!(execute(s,TARGET),250);
}
#[test]
fn recursion_and_spill_exhaustion_rejected(){
    assert!(build("fn f(a:u8)->u8{1u8.wrapping_add(f(a))}fn main(){let x:u8=f(1);}",TARGET,CLOCK_HZ).unwrap_err().contains("recursive"));
    let source="fn f()->u8{2}fn main(){let a:[u8;64]=[0;64];let b:[u8;16]=[0;16];let x:u8=1u8.wrapping_add(f());}";
    assert!(build(source,TARGET,CLOCK_HZ).unwrap_err().contains("RAM exhausted"));
}
#[test]
fn paged_nested_call(){
    let source=format!("fn main(){{{}let x:u8=10u8.wrapping_add(helper(5));write_reg(PORTB,x);loop{{}}}}fn helper(a:u8)->u8{{a.wrapping_add(2)}}","write_reg(PORTB,0);".repeat(400));
    let b=build(&source,TARGET,CLOCK_HZ).unwrap();assert!(b.words>2048);
    assert_eq!(execute(&source,TARGET),17);
}
