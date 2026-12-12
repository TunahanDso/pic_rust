use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine};
#[test]
fn literal_comparison_all_byte_inputs(){
    for k in [0u8,1,7,127,128,254,255]{
        for op in ["==","!=","<","<=",">",">="]{
            let source=format!("fn main(){{let x=read_reg(PORTB);if x{op}{k}{{write_reg(PORTD,17);}}else{{write_reg(PORTD,29);}}loop{{}}}}");
            let b=build(&source,TARGET,CLOCK_HZ).unwrap();
            for x in 0..=255u8{
                let truth=match op{"=="=>x==k,"!="=>x!=k,"<"=>x<k,"<="=>x<=k,">"=>x>k,_=>x>=k};
                let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();m.run(300).unwrap();
                assert_eq!(m.latch(8),if truth{17}else{29},"{x} {op} {k}");
            }
        }
    }
}
#[test]
fn immediate_arithmetic_preserves_wrapping_and_overflow_traps(){
    for k in [0u8,1,7,128,255]{
        for op in ["add","sub","checked"]{
            let expr=match op{"add"=>format!("x.wrapping_add({k})"),"sub"=>format!("x.wrapping_sub({k})"),_=>format!("x+{k}")};
            let source=format!("fn main(){{let x=read_reg(PORTB);write_reg(PORTD,{expr});write_reg(PORTC,42);loop{{}}}}");
            let b=build(&source,TARGET,CLOCK_HZ).unwrap();
            assert!(b.image.contains(&(0x3e00|u16::from(if op=="sub"{0u8.wrapping_sub(k)}else{k}))));
            for x in 0..=255u8{
                let result=match op{"add"=>Some(x.wrapping_add(k)),"sub"=>Some(x.wrapping_sub(k)),_=>x.checked_add(k)};
                let mut m=Machine::from_build(&b).unwrap();m.input(6,x).unwrap();m.run(300).unwrap();
                assert_eq!(m.latch(8),result.unwrap_or(0));
                assert_eq!(m.latch(7),if result.is_some(){42}else{0},"{x} {op} {k}");
            }
        }
    }
}
