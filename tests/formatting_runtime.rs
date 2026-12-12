use rustpic::{build,analyze_source_flow,TARGET,CLOCK_HZ,simulator::Machine};
const SINK:&str="use core::fmt::Write; struct Sink; impl Write for Sink{fn write_str(&mut self,s:&str)->core::fmt::Result{for b in s.bytes(){unsafe{core::ptr::write_volatile(0x19 as *mut u8,b);}}Ok(())}}";
fn txreg_bytes(s:&str,count:usize)->Vec<u8>{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut out=Vec::new();
    for _ in 0..300000{
        // Record actual native MOVWF TXREG writes in bank 0, not UART frames.
        if m.program[m.pc as usize]==0x0099&&m.memory(3)&0x60==0{out.push(m.w);}
        m.step().unwrap();
        if out.len()>=count{break}
    }
    assert_eq!(out.len(),count);assert!(m.uart_tx_events().is_empty());
    out
}
#[test]
fn decimal_and_hex_match_host_at_boundaries(){
    for (a,b) in [(0u16,0u32),(1,1),(9,9),(10,10),(99,255),(100,256),(999,65535),(1000,65536),(9999,0x12345678),(10000,0xabcdef01),(65535,u32::MAX)]{
        let s=format!("{SINK} fn main(){{let mut uart=Sink;let a={a}u16;let b={b}u32;let _=writeln!(uart,\"Val: {{}}, Chk: {{:#010X}}\",a,b);loop{{}}}}");
        let expected=format!("Val: {}, Chk: {:#010X}\n",a,b);
        assert_eq!(txreg_bytes(&s,expected.len()),expected.as_bytes(),"{a}, {b}");
    }
}
#[test]
fn literal_utf8_escaped_braces_and_newline(){
    let s=format!("{SINK} fn main(){{let mut uart=Sink;let _=writeln!(uart,\"{{{{Türkçe}}}}\");loop{{}}}}");
    let expected="{Türkçe}\n";
    assert_eq!(txreg_bytes(&s,expected.len()),expected.as_bytes());
}
#[test]
fn original_sink_and_format_statement_verbatim(){
    let source=include_str!("fixtures/gemini_challenge/original.rs");
    let start=source.find("struct DummyUart;").unwrap();
    let end=source[start..].find("// 2.").unwrap()+start;
    let line=source.lines().find(|s|s.contains("let _ = writeln!")).unwrap();
    let s=format!("use core::fmt::Write; {} fn process(uart:&mut DummyUart,filtered:u16,chk:u32){{{line}}} fn main(){{let mut uart=DummyUart;process(&mut uart,255,3060);loop{{}}}}",&source[start..end]);
    let expected="Val: 255, Chk: 0x00000BF4\n";
    assert_eq!(txreg_bytes(&s,expected.len()),expected.as_bytes());
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn formatting_arguments_evaluated_once_before_output(){
    let s=format!("{SINK} fn next(x:&mut u16)->u16{{*x=(*x).wrapping_add(1);*x}} fn main(){{let mut uart=Sink;let mut x=40u16;let _=writeln!(uart,\"{{}} {{}}\",next(&mut x),next(&mut x));loop{{}}}}");
    assert_eq!(txreg_bytes(&s,6),b"41 42\n");
}
#[test]
fn reject_unproven_sinks_and_unsupported_formats(){
    for body in [
        "let uart=Sink;let _=writeln!(uart,\"hello\");",
        "let mut uart=Sink;let _=writeln!(uart,\"{}\",1u32);",
        "let mut uart=Sink;let _=writeln!(uart,\"{:#010X}\",1u16);",
        "let mut uart=Sink;let _=writeln!(uart,\"{:08x}\",1u32);",
        "let mut uart=Sink;let _=writeln!(uart,\"{}\");",
        "let mut uart=Sink;let _=writeln!(uart,\"hello\",1u16);",
    ]{let s=format!("{SINK} fn main(){{{body}}}");assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");}
    for sink in [SINK.replace("0x19","0x08"),SINK.replace("Ok(())","Err(core::fmt::Error)"),SINK.replace("s.bytes()","s.chars()")]{
        let s=format!("{sink} fn main(){{}}");assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
    assert!(build("struct Sink;fn main(){let mut uart=Sink;let _=writeln!(uart,\"hi\");}",TARGET,CLOCK_HZ).is_err());
}
