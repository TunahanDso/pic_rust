use rustpic::{build,analyze_source_flow,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(100000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn widening_reduction_matches_host(){
    for a in [[0u16;8],[65535;8],[0,1,255,256,32768,65535,7,42],[65535,1,0,0,0,0,0,0]]{
        let items=a.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
        let expected=a.iter().map(|&x|x as u32).sum::<u32>();
        let s=format!("fn main(){{let a:[u16;8]=[{items}];let sum:u32=a.iter().map(|&x|x as u32).sum();if sum=={expected}u32{{write_reg(PORTD,42);}}loop{{}}}}");
        assert_eq!(run(&s),42,"{a:?}");
    }
}
#[test]
fn byte_and_usize_widening(){
    let s="fn main(){let a:[u8;3]=[255,255,1];let b:[usize;2]=[65535,1];let x=a.iter().map(|&v|v as u32).sum();let y:u32=b.iter().map(|&v|v as u32).sum();if x==511&&y==65536{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn original_moving_average_method_body_verbatim(){
    let original=include_str!("fixtures/gemini_challenge/original.rs");
    let start=original.find("impl Filter for MovingAvg {").unwrap();
    // Locate the next item independently of CRLF/LF checkout settings.
    let end=original[start..].find("struct DummyUart;").unwrap()+start;
    // Only the enclosing trait impl header is changed. The method is verbatim.
    let body=original[start..end].replacen("impl Filter for MovingAvg","impl MovingAvg",1);
    let prefix="struct MovingAvg{buf:[u16;8],idx:usize}";
    let main="fn main(){let mut f=MovingAvg{buf:[0;8],idx:0};let a=f.apply(15);let b=f.apply(255);let c=f.apply(0);if a==1&&b==33&&c==33{write_reg(PORTD,42);}loop{}}";
    let s=format!("{prefix}\n{body}\n{main}");
    assert_eq!(run(&s),42);
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn shared_receiver_reduction_does_not_mutate_array(){
    let s="struct A{buf:[u16;2]} impl A{fn total(&self)->u32{self.buf.iter().map(|&x|x as u32).sum()}} fn main(){let a=A{buf:[65535,1]};let n=a.total();if n==65536&&a.buf[0]==65535&&a.buf[1]==1{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn rejects_unsupported_closures_and_unproven_overflow(){
    for s in [
        "fn main(){let a:[u16;2]=[1,2];let sum:u32=a.iter().map(|&x|x as u16).sum();}",
        "fn main(){let a:[u16;2]=[1,2];let y=1u32;let sum:u32=a.iter().map(|&x|y).sum();}",
        "fn main(){let a:[u16;2]=[1,2];let sum:u32=a.iter().map(|x|x as u32).sum();}",
        "fn main(){let a:[u32;2]=[4294967295,1];let sum:u32=a.iter().map(|&x|x as u32).sum();}",
        "fn main(){let a:[u16;2]=[1,2];let sum:u16=a.iter().map(|&x|x as u32).sum();}",
        "struct C{a:[u16;2]} fn main(){let c=C{a:[1,2]};let moved=c;let sum:u32=c.a.iter().map(|&x|x as u32).sum();}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn classic_profiles_compile_fused_reduction(){
    for d in DEVICES{
        let s="fn main(){let a:[u16;2]=[1,2];let sum:u32=a.iter().map(|&x|x as u32).sum();if sum==3{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
