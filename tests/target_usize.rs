use rustpic::{build,analyze_control_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(source:&str)->u8{
    let b=build(source,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(20000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn usize_length_and_ring_index(){
    let s="fn main(){let mut a:[u16;8]=[0;8];let mut idx=7usize;a[idx]=42;idx=(idx+1)%a.len();a[idx]=7;if idx==0&&a[7usize]==42&&a[0usize]==7{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(r.bindings[1].layout,BindingLayout::Usize);
}
#[test]
fn cast_to_usize_and_flash_table(){
    let s="const LUT:[u8;8]=[0,15,35,70,120,180,225,255];fn main(){let i=11u8;let j=(i&7) as usize;if LUT.len()==8{write_reg(PORTD,LUT[j]);}loop{}}";
    assert_eq!(run(s),70);
}
#[test]
fn usize_high_byte_is_never_silently_truncated(){
    for s in [
        "fn main(){write_reg(PORTD,7);let a:[u8;2]=[1,2];let i=256usize;write_reg(PORTD,a[i]);loop{}}",
        "fn main(){write_reg(PORTD,7);let mut a:[u16;2]=[1,2];let i=256usize;a[i]=99;write_reg(PORTD,99);loop{}}",
        "const LUT:[u8;2]=[1,2];fn main(){write_reg(PORTD,7);let i=256usize;write_reg(PORTD,LUT[i]);loop{}}",
    ]{assert_eq!(run(s),7);}
}
#[test]
fn usize_distinct_type_and_abi(){
    let s="fn next(i:usize)->usize{i.wrapping_add(1)} fn main(){let i=next(65535);let n=i as u16;if n==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    for s in [
        "fn main(){let n:usize=65536;}",
        "fn main(){let i=1usize;let n:u16=i;}",
        "fn main(){let i=1u16;let n:usize=i;}",
        "fn main(){let i=1usize;let n=i+1u16;}",
        "fn main(){let a:[u8;2]=[1,2];let i=1u16;let n=a[i];}",
        "fn main(){let a:[u8;2]=[1,2];let n=a[2usize];}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn checked_usize_arithmetic_and_overflow_fault(){
    assert_eq!(run("fn main(){let n=8usize;let r=n-1;if r==7{write_reg(PORTD,42);}loop{}}"),42);
    for s in [
        "fn main(){write_reg(PORTD,7);let n=65535usize;let r=n+1;write_reg(PORTD,99);loop{}}",
        "fn main(){write_reg(PORTD,7);let n=0usize;let r=n-1;write_reg(PORTD,99);loop{}}",
    ]{assert_eq!(run(s),7);}
}
#[test]
fn usize_in_record_and_array(){
    let s="struct State{idx:usize,mode:u8} fn main(){let mut s=State{idx:1,mode:42};let a:[usize;2]=[0,1];s.idx=a[s.idx];if s.idx==1{write_reg(PORTD,s.mode);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn target_usize_on_all_profiles(){
    for d in DEVICES{
        assert!(build("fn main(){let a:[u8;2]=[0,1];let i=1usize;if a[i]==1{gpio_high();}loop{}}",d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
