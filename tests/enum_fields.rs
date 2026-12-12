use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
const PREFIX:&str="struct Controller{mode:Mode,last_tick:u16} #[derive(Copy, Clone)] enum Mode{Idle,RampUp(u8),Hold(u8)}";
fn run(src:&str)->u8{
    let b=build(src,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(30000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn controller_layout_and_nominal_field_copy(){
    let s=format!("{PREFIX} fn main(){{let mut c=Controller{{last_tick:65535,mode:Mode::RampUp(42)}};let mode=c.mode;c.mode=Mode::Idle;c.last_tick=c.last_tick.wrapping_add(1);let n:u8=match mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if c.last_tick==0{{write_reg(PORTD,n);}}loop{{}}}}");
    assert_eq!(run(&s),42);
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    let variants=vec![("Idle".into(),false),("RampUp".into(),true),("Hold".into(),true)];
    assert_eq!(r.bindings[0].layout,BindingLayout::EnumRecord("Controller".into(),vec![("mode".into(),BindingLayout::CopyEnum("Mode".into(),variants)),("last_tick".into(),BindingLayout::U16)]));
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions[0].facts.invalid_reads.is_empty());
}
#[test]
fn enum_field_assignment_and_match_scrutinee(){
    let s=format!("{PREFIX} fn main(){{let mut c=Controller{{mode:Mode::RampUp(41),last_tick:1234}};c.mode=match c.mode{{Mode::RampUp(i)=>Mode::Hold(i.wrapping_add(1)),Mode::Hold(i)=>Mode::Hold(i),Mode::Idle=>Mode::Idle}};let n:u8=match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if c.last_tick==1234{{write_reg(PORTD,n);}}loop{{}}}}");
    assert_eq!(run(&s),42);
}
#[test]
fn match_snapshot_survives_assignment_to_record_field(){
    let s=format!("{PREFIX} fn main(){{let mut c=Controller{{mode:Mode::Hold(42),last_tick:0}};match c.mode{{Mode::Idle=>write_reg(PORTD,0),Mode::RampUp(i)|Mode::Hold(i)=>{{c.mode=Mode::Idle;write_reg(PORTD,i);}}}}loop{{}}}}");
    assert_eq!(run(&s),42);
}
#[test]
fn mixed_record_moves_remain_non_copy(){
    let s=format!("{PREFIX} fn main(){{let c=Controller{{mode:Mode::Hold(42),last_tick:0}};let moved=c;let n:u8=match moved.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};write_reg(PORTD,n);loop{{}}}}");
    assert_eq!(run(&s),42);
    let s=format!("{PREFIX} fn main(){{let c=Controller{{mode:Mode::Idle,last_tick:0}};let moved=c;let n=c.mode;}}");
    assert!(build(&s,TARGET,CLOCK_HZ).unwrap_err().contains("use of moved or uninitialized binding"));
}
#[test]
fn field_updates_respect_disjoint_scalar_loans(){
    let s=format!("{PREFIX} fn main(){{let mut c=Controller{{mode:Mode::Idle,last_tick:41}};{{let r=&mut c.last_tick;c.mode=Mode::Hold(42);*r=42;}}let n:u8=match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if c.last_tick==42{{write_reg(PORTD,n);}}loop{{}}}}");
    assert_eq!(run(&s),42);
}
#[test]
fn enum_fields_reject_nominal_mismatch_and_immutable_writes(){
    for suffix in [
        "fn main(){let c=Controller{mode:42,last_tick:0};}",
        "fn main(){let c=Controller{mode:Mode::Idle,last_tick:0};c.mode=Mode::Hold(1);}",
        "#[derive(Copy, Clone)] enum Other{Idle} fn main(){let c=Controller{mode:Other::Idle,last_tick:0};}",
        "fn main(){let mut c=Controller{mode:Mode::Idle,last_tick:0};c.mode=1;}",
        "fn main(){let c=Controller{mode:Mode::Idle,last_tick:0};let n:u8=c.mode;}",
    ]{
        let s=format!("{PREFIX} {suffix}");assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
}
#[test]
fn controller_tick_and_full_state_sequence(){
    let s=format!("{PREFIX} const LUT:[u8;8]=[0,15,35,70,120,180,225,255];fn main(){{let mut c=Controller{{mode:Mode::Idle,last_tick:65530}};let mut now=65530u16;let mut i=0u8;while i<17{{now=now.wrapping_add(10);if now.wrapping_sub(c.last_tick)>=10{{c.last_tick=now;c.mode=match c.mode{{Mode::Idle=>Mode::RampUp(0),Mode::RampUp(i) if i<7=>Mode::RampUp(i.wrapping_add(1)),Mode::RampUp(_)=>Mode::Hold(7),Mode::Hold(i) if i>0=>Mode::Hold(i.wrapping_sub(1)),Mode::Hold(_)=>Mode::Idle}};}}let out:u8=match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>LUT[(i&7) as usize]}};write_reg(PORTD,out);i=i.wrapping_add(1);}}loop{{}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut seen=Vec::new();let mut last=0;
    for _ in 0..50000{m.step().unwrap();let n=m.latch(8);if n!=last{seen.push(n);last=n;}}
    assert_eq!(seen,vec![15,35,70,120,180,225,255,225,180,120,70,35,15,0]);
}
#[test]
fn enum_fields_compile_on_all_classic_profiles(){
    for d in DEVICES{
        let s=format!("{PREFIX} fn main(){{let c=Controller{{mode:Mode::Hold(1),last_tick:0}};let n:u8=match c.mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if n==1{{gpio_high();}}loop{{}}}}");
        assert!(build(&s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
