use rustpic::{build,analyze_source_flow,TARGET,CLOCK_HZ,simulator::Machine};
fn machine(s:&str)->Machine{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(30000).unwrap();
    assert!(m.stack.is_empty());m
}
#[test]
fn bank_one_trisb_and_bank_zero_portb(){
    let s="use core::ptr::{read_volatile,write_volatile};const TRISB:*mut u8=0x86 as *mut u8;const PORTB:*mut u8=0x06 as *mut u8;fn main(){unsafe{write_volatile(TRISB,0);write_volatile(PORTB,42);}let t=unsafe{read_volatile(TRISB)};if t==0{write_reg(PORTD,42);}loop{}}";
    let m=machine(s);assert_eq!(m.latch(0x86),0);assert_eq!(m.latch(6),42);assert_eq!(m.latch(8),42);
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn static_u16_and_u32_volatile_round_trip(){
    let s="use core::ptr::{read_volatile,write_volatile};static mut TICK_COUNT:u16=65535;static mut SUM:u32=4294967295;fn main(){unsafe{write_volatile(&mut TICK_COUNT as *mut u16,256);write_volatile(&mut SUM as *mut u32,65536);}let now=unsafe{read_volatile(&TICK_COUNT as *const u16)};let sum=unsafe{read_volatile(&SUM as *const u32)};if now==256&&sum==65536{write_reg(PORTD,42);}loop{}}";
    assert_eq!(machine(s).latch(8),42);
}
#[test]
fn literal_sfr_cast_and_byte_widening(){
    let s="use core::ptr::{read_volatile,write_volatile};fn main(){unsafe{write_volatile(0x86 as *mut u8,0);write_volatile(0x06 as *mut u8,42);}let n=unsafe{read_volatile(0x06 as *const u8)} as u16;if n==42{write_reg(PORTD,42);}loop{}}";
    assert_eq!(machine(s).latch(8),42);
}
#[test]
fn separate_imports_and_bank_three_write(){
    let s="use core::ptr::read_volatile;use core::ptr::write_volatile;const A:*mut u8=0x188 as *mut u8;fn main(){unsafe{write_volatile(A,0);}let n=unsafe{read_volatile(A)};if n==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(machine(s).latch(8),42);
}
#[test]
fn reject_untyped_or_escaping_pointers_and_missing_unsafe(){
    for s in [
        "use core::ptr::read_volatile;const P:*const u8=6 as *const u8;fn main(){let n=read_volatile(P);}",
        "const P:*const u8=6 as *const u8;fn main(){let n=unsafe{read_volatile(P)};}",
        "use core::ptr::write_volatile;const P:*const u8=6 as *const u8;fn main(){unsafe{write_volatile(P,1);}}",
        "const P:*mut u8=0x20 as *mut u8;fn main(){}",
        "const P:*mut u16=6 as *mut u16;fn main(){}",
        "const P:*const u8=6 as *mut u8;fn main(){}",
        "use core::ptr::write_volatile;fn main(){unsafe{write_volatile(3 as *mut u8,0);}}",
        "use core::ptr::read_volatile;static N:u8=0;fn main(){let n=unsafe{read_volatile(&N as *const u16)};}",
        "use core::ptr::read_volatile;fn main(){let x=1u8;let n=unsafe{read_volatile(&x as *const u8)};}",
        "const P:*const u8=6 as *const u8;fn main(){let p=P;}",
        "use core::ptr::*;fn main(){}",
        "use core::ptr::read_volatile;fn read_volatile(){}fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn numeric_mmio_limited_to_f887(){
    let s="const P:*mut u8=6 as *mut u8;fn main(){}";
    assert!(build(s,"pic16f877a",CLOCK_HZ).is_err());
}
#[test]
fn volatile_access_does_not_enable_interrupt_runtime_implicitly(){
    let s="use core::ptr::read_volatile;const P:*const u8=6 as *const u8;fn main(){let n=unsafe{read_volatile(P)};loop{}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(b.image[4],0x2804);
}
