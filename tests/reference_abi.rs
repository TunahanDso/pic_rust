use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,PlaceType,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};

fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(20000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn mutable_reference_parameter_wraps_caller_counter(){
    let src="fn increment(value:&mut u16){*value=(*value).wrapping_add(1);} fn main(){let mut counter=65535u16;increment(&mut counter);if counter==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(src),42);
    let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.parameter&&b.layout==(BindingLayout::ReferenceParameter{mutable:true,pointee:PlaceType::U16})));
    assert!(analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn one_callee_multiple_distinct_addresses(){
    let s="fn inc(p:&mut u8){*p=(*p).wrapping_add(1);} fn main(){let mut x=40u8;let mut y=7u8;inc(&mut x);inc(&mut y);inc(&mut x);if y==8{write_reg(PORTD,x);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn shared_reference_params_can_alias_and_return_wide(){
    let s="fn sum(a:&u32,b:&u32)->u32{(*a).wrapping_add(*b)} fn main(){let n=0x80000001u32;let r=sum(&n,&n);if r==2u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn mixed_arguments_disjoint_fields_and_array_places(){
    let s="struct C{a:u16,b:u8} fn update(a:&mut u16,b:&mut u8,flag:bool){if flag{*a=256;*b=42;}} fn main(){let mut c=C{a:1,b:2};let mut arr:[u16;2]=[0;2];update(&mut c.a,&mut c.b,true);update(&mut arr[1],&mut c.b,true);if c.a==256&&arr[1]==256&&arr[0]==0{write_reg(PORTD,c.b);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn nested_calls_and_scratch_preservation(){
    let s="fn read(p:&u16)->u16{*p} fn add(p:&mut u16,v:u16)->u16{*p=(*p).wrapping_add(v);*p} fn main(){let mut a=39u16;let b=2u16;let v=1u8.wrapping_add(add(&mut a,read(&b)) as u8);write_reg(PORTD,v);loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn bool_and_usize_reference_abi(){
    let s="fn toggle(p:&mut bool){*p=!*p;} fn advance(p:&mut usize){*p=(*p+1)%8;} fn main(){let mut b=false;let mut i=7usize;toggle(&mut b);advance(&mut i);if b&&i==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn overlapping_call_loans_and_later_argument_reads_rejected(){
    for s in [
        "fn f(a:&mut u8,b:&mut u8){} fn main(){let mut x=1u8;f(&mut x,&mut x);}",
        "fn f(a:&mut u8,b:&u8){} fn main(){let mut x=1u8;f(&mut x,&x);}",
        "fn f(a:&mut u8,b:u8){} fn main(){let mut x=1u8;f(&mut x,x);}",
        "fn read(p:&u8)->u8{*p} fn f(a:&mut u8,b:u8){} fn main(){let mut x=1u8;f(&mut x,read(&x));}",
        "fn f(a:&mut u8){} fn main(){let mut x=1u8;let r=&x;f(&mut x);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"),"{s}");}
}
#[test]
fn reference_abi_rejects_invalid_forms_and_escape(){
    for s in [
        "fn f(a:&mut u8){} fn main(){let x=1u8;f(&mut x);}",
        "fn f(a:&u16){} fn main(){let x=1u8;f(&x);}",
        "fn f(a:&u8){*a=2;} fn main(){}",
        "fn f(a:&u8){} fn main(){let x=1u8;let r=&x;f(r);}",
        "fn f(a:&mut u8){} fn g(p:&mut u8){f(&mut *p);} fn main(){}",
        "fn f(p:&u8)->&u8{p} fn main(){}",
        "fn f(p:&mut u8){let q=p;} fn main(){}",
        "struct C{x:u8} fn f(p:&u8){} fn main(){let c=C{x:1};let moved=c;f(&c.x);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn all_classic_targets_compile_reference_calls(){
    for d in DEVICES{
        let src="fn inc(p:&mut u16){*p=(*p).wrapping_add(1);} fn main(){let mut n=65535u16;inc(&mut n);if n==0{gpio_high();}loop{}}";
        assert!(build(src,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
