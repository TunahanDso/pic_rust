use rustpic::{build,analyze_control_flow,TARGET,CLOCK_HZ,simulator::Machine};
const SOURCE:&str=r#"#![no_std]
#![no_main]
static LUT:[u8;8]=[1,15,35,70,120,180,225,255];
static OTHER:[u8;8]=[1,15,35,70,120,180,225,255];
#[no_mangle] pub extern "C" fn main()->!{
    let i=unsafe{core::ptr::read_volatile(0x06 as *const u8)};
    let a=LUT[i as usize];
    let b=OTHER[i as usize];
    unsafe{core::ptr::write_volatile(0x08 as *mut u8,a.wrapping_add(b));}
    loop{}
}"#;
#[test]
fn all_256_indices_preserve_bounds_and_deduplicate(){
    let b=build(SOURCE,TARGET,CLOCK_HZ).unwrap();
    let r=analyze_control_flow(SOURCE,TARGET,CLOCK_HZ).unwrap();
    let entries:Vec<_>=r.function_entries.iter().filter(|(n,_)|n.starts_with("<retlw:")).collect();
    assert_eq!(entries.len(),1);
    let pc=entries[0].1;
    assert_eq!(b.image.iter().filter(|&&w|w==(0x2000|pc as u16)).count(),2);
    assert_eq!(b.image.iter().filter(|&&w|w&0x3c00==0x3400).count(),8);
    let lut=[1u8,15,35,70,120,180,225,255];
    for i in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,i).unwrap();m.run(1000).unwrap();
        if i<8{
            assert_eq!(m.latch(8),lut[i as usize].wrapping_mul(2),"index {i}");
            assert!(m.stack.is_empty());
        }else{
            assert_eq!(m.latch(8),0,"index {i}");
            assert_eq!(m.stack.len(),1);
        }
    }
}
#[test]
fn table_call_preserves_expression_scratch(){
    let s=SOURCE.replace("let a=LUT[i as usize];\n    let b=OTHER[i as usize];","let a=42u8.wrapping_add(LUT[i as usize]);\n    let b=OTHER[i as usize];");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.input(6,1).unwrap();m.run(1000).unwrap();
    assert_eq!(m.latch(8),72);
}
#[test]
fn frozen_controller_shares_lut_and_reduces_flash(){
    let s=include_str!("fixtures/gemini_challenge/controller.rs");
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    assert!(b.words<442,"{}",b.words);
    assert_eq!(b.image.iter().filter(|&&w|w&0x3c00==0x3400).count(),8);
    println!("CEP-09C controller: {} words; foreground slots={}",b.words,b.bank_zero_slots);
}

#[test]
fn proven_masked_indices_share_table_and_preserve_values(){
    let s=SOURCE.replace("LUT[i as usize]","LUT[(i & 7) as usize]").replace("OTHER[i as usize]","OTHER[(i & 3) as usize]");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    let pc=r.function_entries.iter().find(|(n,_)|n.starts_with("<retlw:")).unwrap().1;
    assert_eq!(b.image[pc+3],0x0782);
    assert_eq!(b.image.iter().filter(|&&w|w&0x3c00==0x3400).count(),8);
    let lut=[1u8,15,35,70,120,180,225,255];
    for i in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,i).unwrap();m.run(1000).unwrap();
        assert_eq!(m.latch(8),lut[(i&7)as usize].wrapping_add(lut[(i&3)as usize]));
        assert!(m.stack.is_empty());
    }
}
#[test]
fn mixed_proven_and_unproven_sites_preserve_traps(){
    let s=SOURCE.replace("LUT[i as usize]","LUT[(i & 7) as usize]");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    let pc=r.function_entries.iter().find(|(n,_)|n.starts_with("<retlw:")).unwrap().1;
    assert_eq!(b.image[pc+7],0x0782);
    assert!(b.image.contains(&(0x2000|pc as u16)));
    assert!(b.image.contains(&(0x2000|(pc+4)as u16)));
    assert_eq!(b.image.iter().filter(|&&w|w&0x3c00==0x3400).count(),8);
    for i in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,i).unwrap();m.run(1000).unwrap();
        if i>=8{assert_eq!(m.latch(8),0);assert_eq!(m.stack.len(),1);}
        else{assert_eq!(m.latch(8),[1u8,15,35,70,120,180,225,255][i as usize].wrapping_mul(2));}
    }
}
#[test]
fn wide_indices_and_insufficient_masks_are_not_assumed_safe(){
    for expr in ["(i & 15) as usize","(i as u16) as usize"]{
        let s=SOURCE.replace("LUT[i as usize]",&format!("LUT[{expr}]"));
        let b=build(&s,TARGET,CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.input(6,15).unwrap();m.run(1000).unwrap();
        assert_eq!(m.latch(8),0);
        assert_eq!(m.stack.len(),1);
    }
}

#[test]
fn guard_proof_and_wide_high_byte_trap(){
    let s=SOURCE.replace("let a=LUT[i as usize];\n    let b=OTHER[i as usize];","let mut a:u8=0;let b:u8=0;if i<8{a=LUT[i as usize];}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    let pc=r.function_entries.iter().find(|(n,_)|n.starts_with("<retlw:")).unwrap().1;
    assert_eq!(b.image[pc+3],0x0782);
    for i in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,i).unwrap();m.run(1000).unwrap();
        assert_eq!(m.latch(8),if i<8{[1u8,15,35,70,120,180,225,255][i as usize]}else{0});
    }
    let s=SOURCE.replace("LUT[i as usize]","LUT[(i as usize)+256usize]");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();
    for i in [0,1,7,255]{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,i).unwrap();m.run(1000).unwrap();
        assert_eq!(m.latch(8),0);
        assert!(m.stack.is_empty()); // full-width trap occurs before table CALL
    }
}
