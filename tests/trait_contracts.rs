use rustpic::{build,analyze_source_flow,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(100000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn trait_contract_resolves_distinct_nominal_implementations(){
    let s="trait Filter{fn apply(&mut self,input:u16)->u16;} struct A{x:u16} struct B{x:u16} impl Filter for A{fn apply(&mut self,v:u16)->u16{self.x=v;self.x}} impl Filter for B{fn apply(&mut self,v:u16)->u16{self.x=v.wrapping_add(1);self.x}} fn main(){let mut a=A{x:0};let mut b=B{x:0};let x=a.apply(42);let y=b.apply(42);if x==42&&y==43&&a.x==42&&b.x==43{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn frozen_moving_average_trait_and_impl_verbatim(){
    let source=include_str!("fixtures/gemini_challenge/original.rs");
    let start=source.find("trait Filter {").unwrap();
    let end=source.find("struct DummyUart;").unwrap();
    let s=format!("{} fn main(){{let mut f=MovingAvg{{buf:[0;8],idx:0}};let a=f.apply(15);let b=f.apply(255);let c=f.apply(0);if a==1&&b==33&&c==33{{write_reg(PORTD,42);}}loop{{}}}}",&source[start..end]);
    assert_eq!(run(&s),42);
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn forward_declarations_and_scalar_contracts(){
    let s="impl Read for C{fn ready(&self)->bool{self.ok} fn set(&mut self,v:u32){self.x=v;} fn read(&self)->u32{self.x}} struct C{x:u32,ok:bool} trait Read{fn ready(&self)->bool;fn set(&mut self,n:u32);fn read(&self)->u32;} fn main(){let mut c=C{x:0,ok:true};c.set(4294967295);if c.ready()&&c.read()==4294967295u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn rejects_incomplete_or_incompatible_implementations(){
    for s in [
        "trait T{fn f(&self)->u8;} struct C{x:u8} impl T for C{fn f(&mut self)->u8{0}}fn main(){}",
        "trait T{fn f(&self)->u8;} struct C{x:u8} impl T for C{fn f(&self)->u16{0}}fn main(){}",
        "trait T{fn f(&self,x:u8);} struct C{x:u8} impl T for C{fn f(&self,x:u16){}}fn main(){}",
        "trait T{fn f(&self);fn g(&self);} struct C{x:u8} impl T for C{fn f(&self){}}fn main(){}",
        "trait T{fn f(&self);} struct C{x:u8} impl T for C{fn f(&self){}fn g(&self){}}fn main(){}",
        "struct C{x:u8} impl Missing for C{fn f(&self){}}fn main(){}",
        "trait T{fn f(&self);} struct C{x:u8} impl T for C{fn f(&self){}}impl T for C{fn f(&self){}}fn main(){}",
        "trait T{fn f(&self);} struct C{x:u8} impl T for C{fn f(&self){}}impl C{fn f(&self){}}fn main(){}",
        "trait T{fn f(&self){}}fn main(){}",
        "trait T{type Item;}fn main(){}",
        "trait T{fn f(&self);} fn f(x:&dyn T){}fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn trait_receiver_uses_existing_borrow_rules(){
    let s="trait T{fn f(&mut self);}struct C{x:u8}impl T for C{fn f(&mut self){self.x=1;}}fn main(){let mut c=C{x:0};let r=&c.x;c.f();}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"));
    let s="trait T{fn f(&self)->u8;}struct C{x:u8}impl T for C{fn f(&self)->u8{self.x}}fn main(){let c=C{x:0};let moved=c;let n=c.f();}";
    assert!(build(s,TARGET,CLOCK_HZ).is_err());
}
#[test]
fn all_classic_profiles_compile_trait_methods(){
    for d in DEVICES{
        let s="trait T{fn f(&self)->u8;}struct C{x:u8}impl T for C{fn f(&self)->u8{self.x}}fn main(){let c=C{x:42};if c.f()==42{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
