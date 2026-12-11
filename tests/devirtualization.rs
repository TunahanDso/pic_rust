use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(100000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn borrowed_dyn_receiver_is_lowered_to_direct_call(){
    let s="trait T{fn apply(&mut self,v:u16)->u16;}struct C{x:u16}impl T for C{fn apply(&mut self,v:u16)->u16{self.x=v;self.x}}fn process(f:&mut dyn T,v:u16)->u16{f.apply(v)}fn main(){let mut c=C{x:0};let n=process(&mut c,42);if n==42&&c.x==42{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.function=="process"&&b.parameter&&b.layout==BindingLayout::DynReferenceParameter{trait_name:"T".into(),mutable:true}));
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let target=r.function_entries.iter().find(|(name,_)|name=="C::apply").unwrap().1;
    assert!(b.words<2048);assert!(b.image.contains(&(0x2000|target as u16)));
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn frozen_filter_trait_with_original_dyn_method_statement(){
    let source=include_str!("fixtures/gemini_challenge/original.rs");
    let start=source.find("trait Filter {").unwrap();
    let end=source.find("struct DummyUart;").unwrap();
    let s=format!("{} #[inline(never)] fn process(filter:&mut dyn Filter,raw:u16)->u16{{let filtered = filter.apply(raw);filtered}} fn main(){{let mut f=MovingAvg{{buf:[0;8],idx:0}};let a=process(&mut f,15);let b=process(&mut f,255);let c=process(&mut f,0);if a==1&&b==33&&c==33{{write_reg(PORTD,42);}}loop{{}}}}",&source[start..end]);
    assert_eq!(run(&s),42);
}
#[test]
fn shared_dyn_and_forwarded_mutable_reborrow(){
    let s="trait T{fn read(&self)->u8;fn set(&mut self,v:u8);}struct C{x:u8}impl T for C{fn read(&self)->u8{self.x}fn set(&mut self,v:u8){self.x=v;}}fn update(t:&mut dyn T){t.set(42);}fn wrapper(t:&mut dyn T){update(t);}fn read(t:&dyn T)->u8{t.read()}fn main(){let mut c=C{x:0};wrapper(&mut c);if read(&c)==42&&c.x==42{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn four_argument_private_dyn_abi(){
    let s="trait T{fn set(&mut self,n:u16);}struct C{x:u16}impl T for C{fn set(&mut self,n:u16){self.x=n;}}fn process(t:&mut dyn T,out:&mut u8,n:u16,depth:u8){t.set(n);*out=depth;}fn main(){let mut c=C{x:0};let mut out=0u8;process(&mut c,&mut out,65535,42);if c.x==65535&&out==42{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn reject_ambiguous_dyn_and_invalid_trait_members(){
    for s in [
        "trait T{fn f(&self);}struct A{x:u8}struct B{x:u8}impl T for A{fn f(&self){}}impl T for B{fn f(&self){}}fn call(x:&dyn T){}fn main(){}",
        "trait T{fn f(&self);}fn call(x:&dyn T){}fn main(){}",
        "trait T{fn f(&self);}struct A{x:u8}struct B{x:u8}impl T for A{fn f(&self){}}fn call(x:&dyn T){}fn main(){let b=B{x:0};call(&b);}",
        "trait T{fn f(&mut self);}struct A{x:u8}impl T for A{fn f(&mut self){}}fn call(x:&dyn T){x.f();}fn main(){}",
        "trait T{fn f(&self);}struct A{x:u8}impl T for A{fn f(&self){}}impl A{fn g(&self){}}fn call(x:&dyn T){x.g();}fn main(){}",
        "trait T{fn f(&self);}struct A{x:u8}impl T for A{fn f(&self){}}fn call(x:&dyn T){let y=x.x;}fn main(){}",
        "trait T{fn f(&self);}struct A{x:u8}impl T for A{fn f(&self){}}fn call(x:&dyn T){let y=x;}fn main(){}",
        "trait T{fn f(&mut self);}struct A{x:u8}impl T for A{fn f(&mut self){}}fn call(x:&mut dyn T,y:&mut u8){}fn main(){let mut a=A{x:0};call(&mut a,&mut a.x);}",
        "trait T{fn f(&self);}struct A{x:u8}impl T for A{fn f(&self){}}fn call(x:&dyn T+Send){}fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn classic_profiles_compile_singleton_trait_objects(){
    for d in DEVICES{
        let s="trait T{fn get(&self)->u8;}struct C{x:u8}impl T for C{fn get(&self)->u8{self.x}}fn read(x:&dyn T)->u8{x.get()}fn main(){let c=C{x:42};if read(&c)==42{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
