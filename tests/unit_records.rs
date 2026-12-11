use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(100000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn unit_record_owns_no_ram_and_supports_receiver(){
    let s="struct Sink;impl Sink{fn emit(&mut self,x:u8){write_reg(PORTD,x);}}fn main(){let mut s=Sink;s.emit(42);loop{}}";
    assert_eq!(run(s),42);
    let a=build("struct Sink;fn main(){let s=Sink;loop{}}",TARGET,CLOCK_HZ).unwrap();
    let b=build("fn main(){loop{}}",TARGET,CLOCK_HZ).unwrap();
    assert_eq!(a.bank_zero_slots,b.bank_zero_slots);assert_eq!(a.image,b.image);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.name=="s"&&b.layout==BindingLayout::UnitRecord("Sink".into())));
}
#[test]
fn unit_record_nominal_ownership_and_reference_rules(){
    let s="struct S;trait T{fn f(&mut self,x:u8);}impl T for S{fn f(&mut self,x:u8){write_reg(PORTD,x);}}fn call(s:&mut dyn T){s.f(42);}fn main(){let mut a=S;let mut b=S;call(&mut a);call(&mut b);loop{}}";
    assert_eq!(run(s),42);
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
    for s in [
        "struct S;impl S{fn f(&mut self){}}fn main(){let a=S;a.f();}",
        "struct S;fn f(a:&mut S,b:&mut S){}fn main(){let mut a=S;f(&mut a,&mut a);}",
        "struct S;impl S{fn f(&self){}}fn main(){let a=S;let b=a;a.f();}",
        "struct S;fn main(){let s=S{};}",
        "struct S;fn main(){let S=1u8;}",
        "struct S;fn main(){let s=S;let x=s.x;}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn inferred_repeat_arrays_keep_element_width(){
    let s="fn sum(a:&[u16])->u16{a[0].wrapping_add(a[11])}fn main(){let x=21u16;let data=[x;12];let b=[7u8;2];if sum(&data)==42&&b[1]==7{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.name=="data"&&b.layout==BindingLayout::WideArray(12,2)));
    assert!(build("fn main(){let a=[1;12];}",TARGET,CLOCK_HZ).is_err());
    assert!(build("fn main(){let a=[1u16;33];}",TARGET,CLOCK_HZ).is_err());
}
#[test]
fn fully_qualified_volatile_and_widening(){
    let s="fn main(){write_reg(TRISB,0);unsafe{core::ptr::write_volatile(0x06 as *mut u8,42);}let n=unsafe{core::ptr::read_volatile(0x06 as *const u8)} as u16;if n==42{write_reg(PORTD,42);}loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(3000).unwrap();assert_eq!(m.latch(8),42);
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
    for s in [
        "fn main(){core::ptr::write_volatile(0x08 as *mut u8,42);}",
        "fn main(){unsafe{other::ptr::write_volatile(0x08 as *mut u8,42);}}",
        "fn main(){unsafe{core::ptr::write_volatile(0x08 as *const u8,42);}}",
        "fn main(){unsafe{core::ptr::write_volatile(0x03 as *mut u8,42);}}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn classic_profiles_compile_unit_record(){
    for d in DEVICES{
        let s="struct S;impl S{fn f(&self)->u8{42}}fn main(){let s=S;if s.f()==42{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}


#[test]
fn process_shape_combines_dyn_unit_sink_inferred_repeat_and_checksum(){
    // Small filter to isolate the ABI combination from the full MovingAvg
    // frame pressure. The formatting runtime is intentionally not substituted.
    let source=include_str!("fixtures/gemini_challenge/original.rs");
    let start=source.find("fn recursive_checksum(").unwrap();
    let end=source[start..].find("// 3.").unwrap()+start;
    let s=format!("{} trait Filter{{fn apply(&mut self,input:u16)->u16;}} struct F{{x:u16}} impl Filter for F{{fn apply(&mut self,input:u16)->u16{{self.x=input;self.x}}}} struct DummyUart; fn process(filter:&mut dyn Filter,uart:&mut DummyUart,raw:u16,depth:u8){{let filtered=filter.apply(raw);let data=[filtered;12];let chk=recursive_checksum(&data,depth);if chk==504{{write_reg(PORTD,42);}}}} fn main(){{let mut f=F{{x:0}};let mut uart=DummyUart;process(&mut f,&mut uart,42,15);loop{{}}}}",&source[start..end]);
    assert_eq!(run(&s),42);
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
