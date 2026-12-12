use rustpic::{build,analyze_control_flow,analyze_source_flow,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    m.run(30000).unwrap();assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn scalar_statics_initialize_once_and_persist_across_calls(){
    let s="static mut COUNT:u16=65535;static OFFSET:u8=40;fn increment(){unsafe{COUNT=COUNT.wrapping_add(1);}} fn read()->u16{unsafe{COUNT}} fn main(){increment();increment();increment();let n=read();if n==2{write_reg(PORTD,OFFSET+(n as u8));}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    let globals:Vec<_>=r.bindings.iter().filter(|b|b.function=="<static>").collect();
    assert_eq!(globals.len(),2);
    assert_eq!(globals[1].bank_zero_address,globals[0].bank_zero_address+2);
    assert!(globals.iter().all(|b|b.lexical_end.is_none()));
    assert!(r.bindings.iter().filter(|b|b.function!="<static>").all(|b|b.bank_zero_address>=globals[1].bank_zero_address+1));
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn bool_u32_and_usize_statics(){
    let s="static mut READY:bool=false;static mut SUM:u32=4294967295;static IDX:usize=1;fn main(){unsafe{SUM=SUM.wrapping_add(1);READY=SUM==0;}let ready=unsafe{READY};let sum=unsafe{SUM};let a:[u8;2]=[0,42];if ready&&sum==0{write_reg(PORTD,a[IDX]);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn immutable_static_lut_has_no_ram_cost(){
    let a="static DUTY_LUT:[u8;8]=[0,15,35,70,120,180,225,255];fn main(){let i=3usize;write_reg(PORTD,DUTY_LUT[i]);loop{}}";
    let b=a.replacen("static ","const ",1);
    let x=build(a,TARGET,CLOCK_HZ).unwrap();let y=build(&b,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(x.hex,y.hex);assert_eq!(x.bank_zero_slots,y.bank_zero_slots);assert_eq!(run(a),70);
}
#[test]
fn lexical_unsafe_does_not_leak(){
    for s in [
        "static mut N:u8=1;fn main(){let n=N;}",
        "static mut N:u16=1;fn main(){let n=N;}",
        "static mut N:bool=true;fn main(){if N{}}",
        "static mut N:u8=1;fn main(){N=2;}",
        "static mut N:u8=1;fn main(){unsafe{N=2;}N=3;}",
        "static mut N:u8=1;fn f()->u8{N}fn main(){unsafe{let n=f();}}",
        "static mut N:u8=1;fn main(){unsafe{let r=&mut N;}}",
        "static N:u8=1;fn main(){unsafe{N=2;}}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn rejects_invalid_static_forms(){
    for s in [
        "static N:u16=65536;fn main(){}",
        "static N:bool=1;fn main(){}",
        "static N:u8=1+2;fn main(){}",
        "static mut A:[u8;2]=[1,2];fn main(){}",
        "static A:[u8;2]=[1,2,3];fn main(){}",
        "static N:u8=1;const N:u8=2;fn main(){}",
        "const N:u8=1;static N:u8=2;fn main(){}",
        "static N:u8=1;fn N(){} fn main(){}",
        "static N:u8=1;fn main(){let N=2u8;}",
        "static mut N:u16=0;#[interrupt(timer2)] fn isr(){}fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn static_storage_respects_frame_budget(){
    let decls=(0..80).map(|i|format!("static N{i}:u8=0;")).collect::<Vec<_>>().join("");
    assert!(build(&format!("{decls} fn main(){{loop{{}}}}"),TARGET,CLOCK_HZ).is_ok());
    assert!(build(&format!("{decls} fn main(){{let n=1u8;loop{{}}}}"),TARGET,CLOCK_HZ).unwrap_err().contains("RAM exhausted"));
}
#[test]
fn all_classic_profiles_compile_statics(){
    for d in DEVICES{
        let s="static mut N:u16=65535;fn main(){unsafe{N=N.wrapping_add(1);}if unsafe{N}==0{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
