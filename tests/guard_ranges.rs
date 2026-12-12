use rustpic::{build,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn verify(source:&str,oracle:impl Fn(u8)->u8){
    let b=build(source,TARGET,CLOCK_HZ).unwrap();
    for x in 0..=255u8{
        let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();
        m.run(1000).unwrap();
        assert_eq!(m.latch(8),oracle(x),"input {x}: {source}");
    }
}
#[test]fn guarded_add_and_sub_all_bytes(){
    verify("fn main(){let x=read_reg(PORTB);if x<250{write_reg(PORTD,x+6);}else{write_reg(PORTD,x-6);}loop{}}",|x|if x<250{x+6}else{x-6});
    verify("fn main(){let x=read_reg(PORTB);if 5<x&&x<=250{write_reg(PORTD,x-5);}else{write_reg(PORTD,42);}loop{}}",|x|if x>5&&x<=250{x-5}else{42});
    verify("fn main(){let x=read_reg(PORTB);if !(x==255){write_reg(PORTD,x+1);}else{write_reg(PORTD,42);}loop{}}",|x|if x!=255{x+1}else{42});
}
#[test]fn unsafe_or_unproven_operations_still_trap(){
    verify("fn main(){let mut x=read_reg(PORTB);if x<250{x=255;write_reg(PORTD,x+1);}else{write_reg(PORTD,42);}loop{}}",|x|if x<250{0}else{42});
    verify("fn main(){let x=read_reg(PORTB);if x<250||x==255{write_reg(PORTD,x+1);}else{write_reg(PORTD,42);}loop{}}",|x|if x==255{0}else if x<250{x+1}else{42});
    verify("fn main(){let x=read_reg(PORTB);if x<250{let x=255u8;write_reg(PORTD,x+1);}else{write_reg(PORTD,42);}loop{}}",|x|if x<250{0}else{42});
    verify("fn main(){let x=read_reg(PORTB);if x<250{write_reg(PORTD,1);}write_reg(PORTD,x+1);loop{}}",|x|if x==255{0}else{x+1});
}
#[test]fn independent_match_guard_proofs(){
    verify("#[derive(Copy,Clone)]enum E{A(u8),B}fn main(){let x=read_reg(PORTB);let e=E::A(x);let v:u8=match e{E::A(n) if n<255=>n+1,E::A(_)=>42,E::B=>0};write_reg(PORTD,v);loop{}}",|x|if x<255{x+1}else{42});
}
#[test]fn generic_profile_guard_reduces_checked_code(){
    let guarded="fn f(x:u8)->u8{if x<255{return x+1;}42}fn main(){let x=f(read_reg(PORTB));gpio_high();loop{}}";
    let wrapping=guarded.replace("x+1","x.wrapping_add(1)");
    for d in DEVICES{
        let a=build(guarded,d.id,CLOCK_HZ).unwrap();
        let b=build(&wrapping,d.id,CLOCK_HZ).unwrap();
        assert_eq!(a.image,b.image,"{}",d.id);
    }
}
