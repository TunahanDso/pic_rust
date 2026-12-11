use rustpic::{build,analyze_control_flow,analyze_source_flow,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn original_fn()->String{
    let source=include_str!("fixtures/gemini_challenge/original.rs");
    let start=source.find("fn recursive_checksum(").unwrap();
    let end=source[start..].find("// 3.").unwrap()+start;
    format!("#[inline(never)]\n{}", &source[start..end])
}
#[test]
fn original_recursive_checksum_matches_host_across_all_depths(){
    let values=[65535u16,1,255,256,32768,42,65535,2,3,4,5,6];
    let items=values.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
    let original=original_fn();
    // Compile once. A runtime u8 loop exercises all 256 depths on the PIC.
    // Expected prefix checks are selected independently by the host.
    let mut checks=String::new();
    for d in 0..=12usize{
        let expected: u32=values[..d].iter().map(|&v|v as u32).sum();
        if d==12{checks+=&format!("if depth>=12{{if result!={expected}u32{{write_reg(PORTD,99);loop{{}}}}}}");}
        else{checks+=&format!("if depth=={d}{{if result!={expected}u32{{write_reg(PORTD,99);loop{{}}}}}}");}
    }
    let s=format!("{original} fn main(){{let data:[u16;12]=[{items}];let mut depth=0u8;loop{{let result=recursive_checksum(&data,depth);{checks}if depth==255{{write_reg(PORTD,42);loop{{}}}}depth=depth.wrapping_add(1);}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut peak=0;
    for _ in 0..500000{m.step().unwrap();peak=peak.max(m.stack.len());if m.latch(8)!=0{break}}
    assert_eq!(m.latch(8),42);assert_eq!(peak,1);assert!(m.stack.is_empty());
    println!("recursive prefix sum: all 256 runtime depths, peak hardware stack={peak}, words={}, variable slots={}",b.words,b.bank_zero_slots);
}
#[test]
fn frozen_recurrence_supports_suffix_empty_and_forwarded_slices(){
    let s=format!("{} fn wrapper(a:&[u16],n:u8)->u32{{recursive_checksum(a,n)}} fn main(){{let a:[u16;3]=[65535,1,42];let x=wrapper(&a[1..],255);let y=wrapper(&a[3..],255);let z=wrapper(&a,0);if x==43&&y==0&&z==0{{write_reg(PORTD,42);}}loop{{}}}}",original_fn());
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(20000).unwrap();
    assert_eq!(m.latch(8),42);assert!(m.stack.is_empty());
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
    let report=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert!(report.bindings.iter().any(|b|b.function=="recursive_checksum"&&b.name=="head"));
}
#[test]
fn structural_recognizer_is_not_tied_to_challenge_names(){
    let s="fn total(a:&[u16],n:u8)->u32{if n==0||a.is_empty(){return 0;}let x=a[0] as u32;x.wrapping_add(total(&a[1..],n-1))} fn main(){let a:[u16;3]=[65535,1,42];if total(&a,15)==65578{write_reg(PORTD,42);}loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();
    assert_eq!(m.latch(8),42);
}
#[test]
fn changed_recurrences_are_not_silently_optimized(){
    let f=original_fn();
    for (a,b) in [
        ("depth - 1","depth - 2"),
        ("&data[1..]","&data[2..]"),
        ("wrapping_add","wrapping_sub"),
        ("return 0;","return 1;"),
        ("let head =","let mut head ="),
        ("let head =","write_reg(PORTD, 99); let head ="),
    ]{
        let modified=f.replace(a,b);assert_ne!(modified,f);
        let s=format!("{modified} fn main(){{}}");
        assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
    assert!(build("fn f(a:u8)->u8{f(a)} fn main(){}",TARGET,CLOCK_HZ).is_err());
}
#[test]
fn classic_targets_compile_recursion_reduction(){
    for d in DEVICES{
        let s=format!("{} fn main(){{let a:[u16;2]=[1,2];if recursive_checksum(&a,15)==3{{gpio_high();}}loop{{}}}}",original_fn());
        assert!(build(&s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
