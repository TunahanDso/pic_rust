use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
const PREFIX:&str="#[derive(Copy, Clone)] enum Mode{Idle,RampUp(u8),Hold(u8)} struct Controller{mode:Mode,last_tick:u16}";
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(50000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn record_reference_updates_original_fields(){
    let s=format!("{PREFIX} fn update(c:&mut Controller,now:u16){{c.last_tick=now;c.mode=Mode::Hold(42);}} fn main(){{let mut c=Controller{{mode:Mode::Idle,last_tick:0}};update(&mut c,65535);let n:u8=match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if c.last_tick==65535{{write_reg(PORTD,n);}}loop{{}}}}");
    assert_eq!(run(&s),42);
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.parameter&&b.layout==(BindingLayout::RecordReferenceParameter{record:"Controller".into(),mutable:true})));
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn same_function_updates_two_distinct_records(){
    let s="struct C{x:u8,n:u32,ok:bool} fn update(c:&mut C){c.x=c.x.wrapping_add(1);c.n=c.n.wrapping_add(1);c.ok=true;} fn main(){let mut a=C{x:40,n:4294967295,ok:false};let mut b=C{x:7,n:10,ok:false};update(&mut a);update(&mut b);update(&mut a);if a.n==1&&b.n==11&&a.ok&&b.ok&&b.x==8{write_reg(PORTD,a.x);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn shared_record_reference_and_wide_return(){
    let s="struct C{n:u32} fn sum(a:&C,b:&C)->u32{a.n.wrapping_add(b.n)} fn main(){let a=C{n:2147483649};let n=sum(&a,&a);if n==2{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn controller_step_via_mutable_record_parameter(){
    let s=format!("{PREFIX} const LUT:[u8;8]=[0,15,35,70,120,180,225,255];fn step(c:&mut Controller,now:u16)->u8{{if now.wrapping_sub(c.last_tick)>=10{{c.last_tick=now;c.mode=match c.mode{{Mode::Idle=>Mode::RampUp(0),Mode::RampUp(i) if i<7=>Mode::RampUp(i.wrapping_add(1)),Mode::RampUp(_)=>Mode::Hold(7),Mode::Hold(i) if i>0=>Mode::Hold(i.wrapping_sub(1)),Mode::Hold(_)=>Mode::Idle}};}}match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>LUT[(i&7) as usize]}}}} fn main(){{let mut c=Controller{{mode:Mode::Idle,last_tick:65530}};let mut now=65530u16;let mut i=0u8;while i<17{{now=now.wrapping_add(10);let out=step(&mut c,now);write_reg(PORTD,out);i=i.wrapping_add(1);}}loop{{}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut seen=Vec::new();let mut last=0;
    for _ in 0..50000{m.step().unwrap();let n=m.latch(8);if n!=last{seen.push(n);last=n;}}
    assert_eq!(seen,vec![15,35,70,120,180,225,255,225,180,120,70,35,15,0]);
}
#[test]
fn record_reference_alias_conflicts(){
    for s in [
        "struct C{x:u8} fn f(a:&mut C,b:&mut C){} fn main(){let mut c=C{x:1};f(&mut c,&mut c);}",
        "struct C{x:u8} fn f(a:&mut C,b:&u8){} fn main(){let mut c=C{x:1};f(&mut c,&c.x);}",
        "struct C{x:u8} fn f(a:&C,b:&mut u8){} fn main(){let mut c=C{x:1};f(&c,&mut c.x);}",
        "struct C{x:u8} fn f(a:&mut C,b:u8){} fn main(){let mut c=C{x:1};f(&mut c,c.x);}",
        "struct C{x:u8} fn f(a:&mut C){} fn main(){let mut c=C{x:1};let r=&c.x;f(&mut c);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"),"{s}");}
}
#[test]
fn record_reference_rejections(){
    for s in [
        "struct C{x:u8} fn f(c:&C){c.x=2;} fn main(){}",
        "struct C{x:u8} fn f(c:&mut C){} fn main(){let c=C{x:1};f(&mut c);}",
        "struct C{x:u8} struct D{x:u8} fn f(c:&C){} fn main(){let d=D{x:1};f(&d);}",
        "fn f(c:&Missing){} fn main(){}",
        "struct C{x:u8} fn f(c:&mut C){let r=&mut c.x;} fn main(){}",
        "struct C{x:u8} fn f(c:&C){let r=c;} fn main(){}",
        "struct C{x:u8} fn f(c:&C){} fn main(){let c=C{x:1};let moved=c;f(&c);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn all_classic_targets_compile_record_refs(){
    for d in DEVICES{
        let s="struct C{x:u16} fn inc(c:&mut C){c.x=c.x.wrapping_add(1);} fn main(){let mut c=C{x:65535};inc(&mut c);if c.x==0{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
