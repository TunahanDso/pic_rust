use rustpic::{build,analyze_source_flow,analyze_control_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(30000).unwrap();assert!(m.stack.is_empty());m.latch(8)
}
const PREFIX:&str="#[derive(Copy, Clone)] enum Mode {Idle,RampUp(u8),Hold(u8)}";
#[test]
fn payload_guard_and_or_pattern(){
    let s=format!("{PREFIX} fn main(){{let mode=Mode::RampUp(42);let out:u8=match mode{{Mode::Idle=>0,Mode::RampUp(i) if i<7=>1,Mode::RampUp(i)|Mode::Hold(i)=>i}};write_reg(PORTD,out);loop{{}}}}");
    assert_eq!(run(&s),42);
    let r=analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.functions[0].facts.invalid_reads.is_empty());
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert!(matches!(&r.bindings[0].layout,BindingLayout::CopyEnum(n,_) if n=="Mode"));
}
#[test]
fn enum_copy_and_nominal_mutation(){
    let s=format!("{PREFIX} fn main(){{let mut a=Mode::RampUp(42);let b=a;a=Mode::Hold(7);let out:u8=match b{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};write_reg(PORTD,out);loop{{}}}}");
    assert_eq!(run(&s),42);
}
#[test]
fn match_statement_and_guard_fallback(){
    let s=format!("{PREFIX} fn main(){{let m=Mode::Hold(42);match m{{Mode::Hold(i) if i<7=>write_reg(PORTD,1),Mode::Hold(i)=>{{write_reg(PORTD,i);}},_=>write_reg(PORTD,0)}}loop{{}}}}");
    assert_eq!(run(&s),42);
}
#[test]
fn controller_state_machine_subproblem(){
    let s=format!("{PREFIX} const LUT:[u8;8]=[0,15,35,70,120,180,225,255];fn main(){{let mut mode=Mode::Idle;let mut tick=0u8;while tick<17{{mode=match mode{{Mode::Idle=>Mode::RampUp(0),Mode::RampUp(i) if i<7=>Mode::RampUp(i.wrapping_add(1)),Mode::RampUp(_)=>Mode::Hold(7),Mode::Hold(i) if i>0=>Mode::Hold(i.wrapping_sub(1)),Mode::Hold(_)=>Mode::Idle}};let out:u8=match mode{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>LUT[(i&7) as usize]}};write_reg(PORTD,out);tick=tick.wrapping_add(1);}}loop{{}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut seen=Vec::new();let mut last=0;
    for _ in 0..30000{m.step().unwrap();let n=m.latch(8);if n!=last{seen.push(n);last=n;}}
    assert_eq!(seen,vec![15,35,70,120,180,225,255,225,180,120,70,35,15,0]);
}
#[test]
fn exhaustive_and_nominal_type_checks(){
    for suffix in [
        "fn main(){let m=Mode::Idle;let n:u8=match m{Mode::Idle=>0};}",
        "fn main(){let m=Mode::Hold(1);let n:u8=match m{Mode::Idle=>0,Mode::RampUp(_)=>1,Mode::Hold(i) if i>0=>i};}",
        "fn main(){let m=Mode::RampUp;}",
        "fn main(){let m=Mode::Idle(1);}",
        "fn main(){let m=Mode::Hold(true);}",
        "fn main(){let m=Mode::Hold(1);let n:u8=match m{Mode::Idle=>0,Mode::Hold(i)|Mode::RampUp(j)=>i};}",
        "#[derive(Copy, Clone)] enum Other{Idle} fn main(){let m:Mode=Other::Idle;}",
        "fn main(){let m=Mode::Idle;m=Mode::Hold(1);}",
    ]{let s=format!("{PREFIX} {suffix}");assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn moved_record_inside_match_is_rejected(){
    let s=format!("{PREFIX} struct C{{x:u8}} fn main(){{let c=C{{x:42}};let m=Mode::Idle;match m{{Mode::Idle=>{{let moved=c;}},_=>{{}}}}write_reg(PORTD,c.x);}}");
    assert!(build(&s,TARGET,CLOCK_HZ).unwrap_err().contains("use of moved or uninitialized binding"));
}
#[test]
fn classic_targets_compile_enum(){
    for d in DEVICES{
        let s=format!("{PREFIX} fn main(){{let m=Mode::Hold(1);let n:u8=match m{{Mode::Idle=>0,Mode::RampUp(i)|Mode::Hold(i)=>i}};if n==1{{gpio_high();}}loop{{}}}}");
        assert!(build(&s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
