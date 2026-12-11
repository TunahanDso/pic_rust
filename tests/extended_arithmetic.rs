use rustpic::{build,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(source:&str)->u8{
    let b=build(source,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(50000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn multiplication_matches_host_wrapping_u16(){
    for (a,b) in [(0u16,65535u16),(1,65535),(255,257),(256,256),(65535,65535),(12345,54321)]{
        let s=format!("fn main(){{let a={a}u16;let b={b}u16;let r=a.wrapping_mul(b);if r=={}u16{{write_reg(PORTD,42);}}loop{{}}}}",a.wrapping_mul(b));
        assert_eq!(run(&s),42,"{a} * {b}");
    }
}
#[test]
fn multiplication_matches_host_wrapping_u32(){
    for (a,b) in [(0u32,u32::MAX),(1,u32::MAX),(65536,65536),(0x12345678,0x9abcdef0),(u32::MAX,u32::MAX)]{
        let s=format!("fn main(){{let a={a}u32;let b={b}u32;let r=a.wrapping_mul(b);if r=={}u32{{write_reg(PORTD,42);}}loop{{}}}}",a.wrapping_mul(b));
        assert_eq!(run(&s),42,"{a} * {b}");
    }
}
#[test]
fn division_and_remainder_match_host_u16(){
    for (a,b) in [(0u16,1u16),(1,2),(65535,1),(65535,32768),(65535,65535),(12345,257)]{
        let s=format!("fn main(){{let a={a}u16;let b={b}u16;let q=a/b;let r=a%b;if q=={}u16&&r=={}u16{{write_reg(PORTD,42);}}loop{{}}}}",a/b,a%b);
        assert_eq!(run(&s),42,"{a} / {b}");
    }
}
#[test]
fn division_and_remainder_match_host_u32(){
    for (a,b) in [(0u32,1u32),(u32::MAX,1),(u32::MAX,0x80000000),(u32::MAX,u32::MAX),(0x12345678,257),(123,256)]{
        let s=format!("fn main(){{let a={a}u32;let b={b}u32;let q=a/b;let r=a%b;if q=={}u32&&r=={}u32{{write_reg(PORTD,42);}}loop{{}}}}",a/b,a%b);
        assert_eq!(run(&s),42,"{a} / {b}");
    }
}
#[test]
fn shifts_cross_bytes_and_discard_high_bits(){
    for n in [0u32,1,7,8,15,16,24,31]{
        let a=0x89abcdefu32;
        let s=format!("fn main(){{let a={a}u32;let l=a<<{n};let r=a>>{n};if l=={}u32&&r=={}u32{{write_reg(PORTD,42);}}loop{{}}}}",a<<n,a>>n);
        assert_eq!(run(&s),42,"shift {n}");
    }
}
#[test]
fn division_by_zero_is_nonreturning(){
    for op in ["/","%"]{
        let s=format!("fn main(){{write_reg(PORTD,7);let a=256u16;let z=0u16;let q=a{op}z;write_reg(PORTD,99);loop{{}}}}");
        assert_eq!(run(&s),7);
    }
}
#[test]
fn invalid_types_and_shift_widths(){
    for s in [
        "fn main(){let a=1u16;let b=a<<16;}",
        "fn main(){let a=1u32;let b=a>>32;}",
        "fn main(){let a=1u16;let b=a/2u32;}",
        "fn main(){let a=1u16;let b=a%true;}",
        "fn main(){let a=1u16;let b=a.wrapping_mul(2u8);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn moving_average_sum_and_checksum_numeric_subproblem(){
    let s="fn main(){let sum=2040u32;let filtered=(sum/8) as u16;let depth=12u32;let checksum=(filtered as u32).wrapping_mul(depth);if filtered==255&&checksum==3060{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn all_classic_profiles_compile_extended_arithmetic(){
    for d in DEVICES{
        let s="fn main(){let a=255u16;let b=a.wrapping_mul(2);let c=b/3;if c==170{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
