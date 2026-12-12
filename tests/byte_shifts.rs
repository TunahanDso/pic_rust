use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine};
#[test]
fn literal_byte_shifts_exhaustive(){
    for n in 0..8{
        for op in ["<<",">>"]{
            let s=format!("fn main(){{let x=read_reg(PORTB);let y=x{op}{n};write_reg(PORTD,y);loop{{}}}}");
            let b=build(&s,TARGET,CLOCK_HZ).unwrap();
            for x in 0..=255u8{
                let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();m.run(300).unwrap();
                assert_eq!(m.latch(8),if op=="<<"{x<<n}else{x>>n},"{x} {op} {n}");
            }
        }
    }
}
#[test]
fn nested_shifts_preserve_outer_expression(){
    let b=build("fn main(){let x=read_reg(PORTB);write_reg(PORTD,x.wrapping_add(x>>4));loop{}}",TARGET,CLOCK_HZ).unwrap();
    for x in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();m.run(300).unwrap();
        assert_eq!(m.latch(8),x.wrapping_add(x>>4));
    }
}
#[test]
fn invalid_shift_counts_and_types_are_rejected(){
    for s in ["fn main(){let x:u8=1;let y=x<<8;}","fn main(){let x:u8=1;let n:u8=2;let y=x>>n;}","fn main(){let x=true;let y=x>>1;}"]{
        assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
}
#[test]
fn right_shift_proves_sixteen_entry_table_bounds(){
    let s=r#"#![no_std]
#![no_main]
static TABLE:[u8;16]=[10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25];
#[no_mangle] pub extern "C" fn main()->!{
 let x=unsafe{core::ptr::read_volatile(0x06 as *const u8)};
 let y=TABLE[(x>>4) as usize];
 unsafe{core::ptr::write_volatile(0x08 as *mut u8,y);}
 loop{}
}"#;
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let r=rustpic::analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    let pc=r.function_entries.iter().find(|(n,_)|n.starts_with("<retlw:")).unwrap().1;
    assert_eq!(b.image[pc+3],0x0782);
    for x in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();m.run(300).unwrap();
        assert_eq!(m.latch(8),10+(x>>4));
    }
}
