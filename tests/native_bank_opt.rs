use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine,analyze_control_flow};
fn free(body:&str)->String{format!("#![no_std]\n#![no_main]\n#[no_mangle] pub extern \"C\" fn main()->!{{{body}}}")}
#[test]
fn freestanding_bank_and_narrow_index_keep_runtime_semantics(){
    let s=free("let table:[u8;4]=[11,22,33,42];let i=7u8;let n=table[(i&3) as usize];unsafe{core::ptr::write_volatile(0x06 as *mut u8,n);}loop{}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    m.run(5000).unwrap();assert_eq!(m.latch(6),42);
    assert!(b.image.contains(&0x3903)); // ANDLW 3
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(r.symbolic_instruction_count,b.words);
    assert!(r.accesses.iter().all(|a|a.symbolic_pc<=b.words));
}
#[test]
fn narrowing_does_not_remove_out_of_bounds_trap(){
    let s=free("let table:[u8;4]=[11,22,33,42];let i=7u8;let n=table[i as usize];unsafe{core::ptr::write_volatile(0x06 as *mut u8,n);}loop{}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();
    assert_eq!(m.latch(6),0);
}
#[test]
fn frozen_controller_compacts_below_historical_baseline(){
    let s=include_str!("fixtures/gemini_challenge/controller.rs");
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    assert!(b.words<486,"{}",b.words);
    println!("CEP-09A/B controller: {} words (historical 486); foreground slots={}",b.words,b.bank_zero_slots);
}
