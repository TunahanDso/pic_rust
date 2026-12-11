use rustpic::{build,analyze_control_flow,TARGET,CLOCK_HZ,simulator::Machine};
#[test]
fn sibling_frames_reuse_ram_without_corrupting_caller(){
    let s="fn a(x:u8)->u8{let data:[u8;40]=[20;40];data[39].wrapping_add(x)}fn b(x:u8)->u8{let data:[u8;40]=[21;40];data[39].wrapping_add(x)}fn main(){let keep:[u8;16]=[1;16];let x=a(1);let y=b(0);if x==21&&y==21&&keep[15]==1{write_reg(PORTD,42);}loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();assert!(b.bank_zero_slots<=64);
    let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();assert_eq!(m.latch(8),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    let a=r.bindings.iter().find(|b|b.function=="a"&&b.name=="data").unwrap();
    let b=r.bindings.iter().find(|b|b.function=="b"&&b.name=="data").unwrap();
    assert!((i16::from(a.bank_zero_address)-i16::from(b.bank_zero_address)).abs()<40);
}
#[test]
fn nested_overlay_preserves_live_ancestor_slice_and_scratch(){
    let s="fn read(a:&[u16])->u16{let local:[u8;24]=[1;24];a[0].wrapping_add(a[1]).wrapping_add(local[23] as u16)}fn wrap(a:&[u16])->u16{let local:[u8;12]=[2;12];read(a).wrapping_add(local[11] as u16)}fn other()->u8{let local:[u8;40]=[42;40];local[39]}fn main(){let data:[u16;2]=[15,24];let v=wrap(&data);if v==42&&other()==42&&data[0]==15&&data[1]==24{write_reg(PORTD,42);}loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    m.run(20000).unwrap();assert_eq!(m.latch(8),42);
}
#[test]
fn truly_live_frame_overflow_still_rejected(){
    let s="fn f()->u8{let local:[u8;40]=[1;40];local[39]}fn main(){let a:[u8;64]=[1;64];let b=f();if a[63]==b{write_reg(PORTD,42);}loop{}}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("bank-zero variable RAM exhausted"));
}
