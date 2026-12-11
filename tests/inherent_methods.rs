use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(50000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn inherent_receiver_updates_and_reads_same_record(){
    let s="struct C{x:u16} impl C{fn increment(&mut self){self.x=self.x.wrapping_add(1);} fn value(&self)->u16{self.x}} fn main(){let mut c=C{x:65535};c.increment();if c.value()==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.function_entries.iter().any(|(n,_)|n=="C::increment"));
    assert!(r.bindings.iter().any(|b|b.function=="C::increment"&&b.name=="self"&&b.parameter&&b.layout==(BindingLayout::RecordReferenceParameter{record:"C".into(),mutable:true})));
    let f=analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(f.functions.iter().any(|f|f.function=="C::increment"));
    assert!(f.functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn nominal_method_resolution_and_forward_impl(){
    let s="impl A{fn read(&self)->u8{self.x}} struct A{x:u8} struct B{x:u8} impl B{fn read(&self)->u8{self.x.wrapping_add(1)}} fn main(){let a=A{x:20};let b=B{x:21};let n=a.read().wrapping_add(b.read());write_reg(PORTD,n);loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn bool_wide_and_unit_method_calls(){
    let s="struct C{x:u32,ok:bool} impl C{fn change(&mut self,n:u32){self.x=n;self.ok=true;} fn ready(&self)->bool{self.ok} fn value(&self)->u32{self.x}} fn main(){let mut c=C{x:0,ok:false};c.change(4294967295);let n=c.value();let ready=c.ready();if ready&&c.ready()&&n==4294967295u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn receiver_mutation_and_shared_alias_rules(){
    for s in [
        "struct C{x:u8} impl C{fn f(&mut self){self.x=1;}} fn main(){let c=C{x:0};c.f();}",
        "struct C{x:u8} impl C{fn f(&self){self.x=1;}} fn main(){}",
        "struct C{x:u8} impl C{fn f(&mut self){self.x=1;}} fn main(){let mut c=C{x:0};let r=&c.x;c.f();}",
        "struct C{x:u8} impl C{fn f(&self)->u8{self.x}} fn main(){let mut c=C{x:0};let r=&mut c.x;let n=c.f();}",
        "struct C{x:u8} impl C{fn f(&mut self,n:u8){self.x=n;}} fn main(){let mut c=C{x:0};c.f(c.x);}",
        "struct C{x:u8} impl C{fn f(&self)->u8{self.x}} fn main(){let c=C{x:0};let moved=c;let n=c.f();}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn invalid_methods_are_rejected(){
    for s in [
        "struct C{x:u8} impl C{fn f(self){}} fn main(){}",
        "struct C{x:u8} impl C{fn f(){}} fn main(){}",
        "struct C{x:u8} impl C{fn f(&self){}} impl C{fn f(&self){}} fn main(){}",
        "struct C{x:u8} impl C{fn f(&self){}} fn main(){let c=C{x:0};c.missing();}",
        "impl Missing{fn f(&self){}} fn main(){}",
        "struct C{x:u8} impl C{fn f(&self){self.f();}} fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn controller_method_state_sequence_wraps(){
    let s="#[derive(Copy, Clone)] enum Mode{Idle,RampUp(u8),Hold(u8)} struct Controller{mode:Mode,last_tick:u16} const LUT:[u8;8]=[0,15,35,70,120,180,225,255];impl Controller{fn step(&mut self,now:u16)->u8{if now.wrapping_sub(self.last_tick)>=10{self.last_tick=now;self.mode=match self.mode{Mode::Idle=>Mode::RampUp(0),Mode::RampUp(i) if i<7=>Mode::RampUp(i.wrapping_add(1)),Mode::RampUp(_)=>Mode::Hold(7),Mode::Hold(i) if i>0=>Mode::Hold(i.wrapping_sub(1)),Mode::Hold(_)=>Mode::Idle};}match self.mode{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>LUT[(i&7) as usize]}}} fn main(){let mut ctrl=Controller{mode:Mode::Idle,last_tick:65530};let mut now=65530u16;let mut i=0u8;while i<17{now=now.wrapping_add(10);let out=ctrl.step(now);write_reg(PORTD,out);i=i.wrapping_add(1);}loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut seen=Vec::new();let mut last=0;
    for _ in 0..50000{m.step().unwrap();let n=m.latch(8);if n!=last{seen.push(n);last=n;}}
    assert_eq!(seen,vec![15,35,70,120,180,225,255,225,180,120,70,35,15,0]);
}
#[test]
fn classic_devices_compile_methods(){
    for d in DEVICES{
        let s="struct C{x:u8} impl C{fn read(&self)->u8{self.x}} fn main(){let c=C{x:1};if c.read()==1{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
