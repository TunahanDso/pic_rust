use rustpic::{build,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};

fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    m.run(6000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn carry_borrow_and_wrap_u16(){
    for (a,b) in [(0u16,1u16),(255,1),(256,1),(65535,1),(65535,65535),(0x12ff,0xed01),(0x100,0xff)]{
        let src=format!("fn main(){{let a={a}u16;let b={b}u16;let x=a.wrapping_add(b);let y=a.wrapping_sub(b);if x=={}u16&&y=={}u16{{write_reg(PORTD,42);}}loop{{}}}}",a.wrapping_add(b),a.wrapping_sub(b));
        assert_eq!(run(&src),42,"{a}, {b}");
    }
}
#[test]
fn carry_borrow_and_wrap_u32(){
    for (a,b) in [(0u32,1u32),(0xffff,1),(0x00ffffff,1),(u32::MAX,1),(0x12345678,0xfedcba98),(u32::MAX,u32::MAX)]{
        let src=format!("fn main(){{let a={a}u32;let b={b}u32;let x=a.wrapping_add(b);let y=a.wrapping_sub(b);if x=={}u32&&y=={}u32{{write_reg(PORTD,42);}}loop{{}}}}",a.wrapping_add(b),a.wrapping_sub(b));
        assert_eq!(run(&src),42,"{a}, {b}");
    }
}
#[test]
fn unsigned_comparison_all_relations(){
    for (a,b) in [(0u32,0u32),(255,256),(256,255),(0x80000000,0x7fffffff),(u32::MAX,0),(0, u32::MAX)]{
        for (op,expected) in [("==",a==b),("!=",a!=b),("<",a<b),("<=",a<=b),(">",a>b),(">=",a>=b)]{
            let src=format!("fn main(){{let a={a}u32;let b={b}u32;let ok=a {op} b;if ok{{write_reg(PORTD,1);}}else{{write_reg(PORTD,2);}}loop{{}}}}");
            assert_eq!(run(&src),if expected{1}else{2},"{a} {op} {b}");
        }
    }
}
#[test]
fn casts_bitwise_and_self_assignment(){
    let src="fn main(){let x=255u8;let mut a=x as u16;a=a.wrapping_add(1);let b=a as u32;let c=!b;let d=(c&0xffffu32)^0x00ffu32;let e=d as u16;let f=e as u8;if a==256u16&&b==256u32&&c==0xfffffeffu32&&e==0xfe00u16{write_reg(PORTD,f.wrapping_add(42));}loop{}}";
    assert_eq!(run(src),42);
}
#[test]
fn controller_tick_wrap_matches_host(){
    let src="fn main(){let last=65530u16;let mut now=3u16;let elapsed=now.wrapping_sub(last);if elapsed<10{now=4u16;}if now.wrapping_sub(last)>=10{write_reg(PORTD,70);}loop{}}";
    assert_eq!(run(src),70);
}
#[test]
fn wide_types_and_rejections(){
    let report=analyze_source_flow("fn main(){let a=1u16;let b=a as u32;loop{}}",TARGET,CLOCK_HZ).unwrap();
    assert_eq!(report.bindings[0].layout,BindingLayout::U16);
    assert_eq!(report.bindings[1].layout,BindingLayout::U32);
    for s in [
        "fn main(){let a:u16=65536;}",
        "fn main(){let a:u32=4294967296;}",
        "fn main(){let a:u16=1u32;}",
        "fn main(){let a=1u16;let b=1u32;let c=a.wrapping_add(b);}",
        "fn main(){let a=1u16;let b:u8=a;}",
        "fn main(){let a=1u16;a=2;}",
        "fn main(){let a=1u16;let b=a==true;}",
        "fn main(){let a=1u16;let b=a+1;}",
        "fn f(a:u16){} fn main(){f(true);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn all_classic_targets_compile_wide(){
    for d in DEVICES{
        let s="fn main(){let a=65535u16;let b=a.wrapping_add(1);if b==0{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}


#[test]
fn wide_parameter_and_return_boundaries(){
    let src="fn add(a:u16,b:u16)->u16{a.wrapping_add(b)} fn main(){let v=add(65535,2);if v==1{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(src),42);
    let src="fn sub(a:u32,b:u32)->u32{a.wrapping_sub(b)} fn main(){let v=sub(0,1);if v==4294967295u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(src),42);
}
#[test]
fn mixed_arguments_and_wide_nested_calls(){
    let src="fn identity(a:u32)->u32{a} fn choose(flag:bool,a:u16,b:u32)->u32{let mut r=b;if flag{r=a as u32;}r} fn main(){let n=choose(true,257,identity(0x12345678u32));if n==257{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(src),42);
}
#[test]
fn wide_return_preserves_live_narrow_expression_scratch(){
    let src="fn wide(a:u16)->u16{a.wrapping_add(1)} fn main(){let v=40u8.wrapping_add(wide(257) as u8);write_reg(PORTD,v);loop{}}";
    assert_eq!(run(src),42);
}
#[test]
fn wide_call_return_used_in_comparison_and_bool_return(){
    let src="fn inc(a:u16)->u16{a.wrapping_add(1)} fn elapsed(a:u16,b:u16)->bool{a.wrapping_sub(b)>=10} fn main(){let ready=elapsed(inc(3),65530);if ready{write_reg(PORTD,70);}loop{}}";
    assert_eq!(run(src),70);
}
#[test]
fn three_wide_arguments_and_zero_argument_return(){
    let src="fn seed()->u32{0x12345678u32} fn select(a:u32,b:u32,c:u32)->u32{let mut n=a;if b==2{n=c;}n} fn main(){let v=select(1,2,seed());if v==0x12345678u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(src),42);
}
#[test]
fn wide_abi_rejects_mismatches_and_recursion(){
    for src in [
        "fn f(a:u16)->u16{a} fn main(){let n=f(1u32);}",
        "fn f()->u32{1u16} fn main(){}",
        "fn f()->u32{1} fn main(){let n:u16=f();}",
        "fn f(a:u16)->u16{f(a)} fn main(){}",
        "fn main()->u16{1}",
        "fn f(a:u16)->u16{a} fn main(){f(1);}",
    ]{assert!(build(src,TARGET,CLOCK_HZ).is_err(),"{src}");}
}
#[test]
fn wide_function_abi_all_classic_targets(){
    for d in DEVICES{
        let s="fn f(a:u16)->u16{a.wrapping_add(1)} fn main(){let b=f(65535);if b==0{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
#[test]
fn wide_function_signatures_in_outline(){
    let symbols=rustpic::semantic_symbols("fn f(a:u16,b:u32)->u32{b} fn main(){}");
    assert_eq!(symbols[0].signature,"fn f(a: u16, b: u32) -> u32");
}
