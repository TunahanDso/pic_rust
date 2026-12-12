//! RustPIC native compiler library, shared by the CLI and RS Code.
#![allow(dead_code)]
mod pic16;
mod device;
mod compiler;
mod interrupt_abi;
mod hal;
pub use hal::INTRINSICS as HAL_INTRINSICS;
pub use compiler::flow::{BindingLayout,BindingInfo,EdgeKind,Edge,BasicBlock,FlowReport};
pub use compiler::place::{Projection,Place,PlaceType,AccessKind,PlaceAccess};
pub use compiler::source_flow::{SourceFlowReport,SourceFunctionFlow};
pub use compiler::dataflow::{Op as SourceOp,Block as SourceBlock,Facts as SourceFacts,ReadError as SourceReadError};
/// Experimental source-level CFG/dataflow inspection for already accepted
/// programs. Does not yet gate normal builds or implement Rust borrowing.
pub fn analyze_source_flow(source:&str,target:&str,clock_hz:u32)->Result<SourceFlowReport,String>{
    let device=*device_info(target).ok_or_else(||format!("Unsupported native target: {target}; see device catalog"))?;
    if clock_hz!=CLOCK_HZ{return Err("Only XT 4 MHz is supported by this compiler".into());}
    compiler::compile_source_flow(source,device)
}

/// Compile with the normal validation path and inspect symbolic native
/// control flow before page relocation. The reported addresses are not
/// final device PCs or a source-level lifetime proof.
pub fn analyze_control_flow(source:&str,target:&str,clock_hz:u32)->Result<FlowReport,String>{
    let device=*device_info(target).ok_or_else(||format!("Unsupported native target: {target}; see device catalog"))?;
    if clock_hz!=CLOCK_HZ{return Err("Only XT 4 MHz is supported by this compiler".into());}
    compiler::compile_flow(source,device)
}

pub mod simulator;

pub use device::{Device, DEVICES, REGISTER_NAMES, lookup as device_info};
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TARGET: &str = "pic16f887";
pub const CLOCK_HZ: u32 = device::CLOCK_HZ;

#[derive(Debug, Clone)]
pub struct Build {
    pub target: String,
    pub image: Vec<u16>,
    pub hex: String,
    pub listing: String,
    pub words: usize,
    pub page_limit: usize,
    pub flash_words: usize,
    pub bank_zero_slots:u8,
}
pub fn build(source: &str, target: &str, clock_hz: u32) -> Result<Build, String> {
    let device=*device_info(target).ok_or_else(||format!("Unsupported native target: {target}; see device catalog"))?;
    if clock_hz != CLOCK_HZ { return Err("Only XT 4 MHz is supported by this compiler".into()); }
    let (words,bank_zero_slots) = compiler::compile_image(source,device)?;
    Ok(Build { bank_zero_slots,target:device.id.into(),hex: hex_for(&words,device)?, listing:listing(&words), words: words.len(), page_limit:device.flash_words, flash_words: device.flash_words,image:words })
}

fn listing(words:&[u16])->String{
    use std::fmt::Write;
    let mut out=String::from("ADDR  WORD  MNEMONIC\n");
    for (address,&w) in words.iter().enumerate(){
        let f=w&127;let k=w&255;let d=if w&128==0{"W"}else{"F"};
        let text=match w{
            0=>"NOP".into(),8=>"RETURN".into(),9=>"RETFIE".into(),0x63=>"SLEEP".into(),0x64=>"CLRWDT".into(),0x100=>"CLRW".into(),
            _ if w&0x3f80==0x80=>format!("MOVWF 0x{f:02X}"),
            _ if w&0x3f80==0x180=>format!("CLRF 0x{f:02X}"),
            _ if w&0x3800==0x2000=>format!("CALL 0x{:04X}",w&0x7ff),
            _ if w&0x3800==0x2800=>format!("GOTO 0x{:04X}",w&0x7ff),
            _ if w&0x3000==0x1000=>format!("{} 0x{f:02X}, {}",["BCF","BSF","BTFSC","BTFSS"][((w>>10)&3)as usize],(w>>7)&7),
            _ if w&0x3c00==0x3000=>format!("MOVLW 0x{k:02X}"),
            _ if w&0x3c00==0x3400=>format!("RETLW 0x{k:02X}"),
            _ if w&0x3e00==0x3e00=>format!("ADDLW 0x{k:02X}"),
            _ if w&0x3e00==0x3c00=>format!("SUBLW 0x{k:02X}"),
            _ if w&0x3f00==0x3800=>format!("IORLW 0x{k:02X}"),
            _ if w&0x3f00==0x3900=>format!("ANDLW 0x{k:02X}"),
            _ if w&0x3f00==0x3a00=>format!("XORLW 0x{k:02X}"),
            _ if w&0x3000==0 && w>>8>=2=>format!("{} 0x{f:02X}, {d}",["","","SUBWF","DECF","IORWF","ANDWF","XORWF","ADDWF","MOVF","COMF","INCF","DECFSZ","RRF","RLF","SWAPF","INCFSZ"][(w>>8)as usize]),
            _=>format!("DW 0x{w:04X}"),
        };
        let _=writeln!(out,"{address:04X}  {w:04X}  {text}");
    }out
}

fn record(address: u16, kind: u8, data: &[u8]) -> String {
    let mut bytes = vec![data.len() as u8, (address >> 8) as u8, address as u8, kind];
    bytes.extend(data);
    let checksum = 0u8.wrapping_sub(bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    bytes.push(checksum);
    format!(":{}\n", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>())
}
fn hex(words: &[u16]) -> Result<String,String> {
    hex_for(words,Device::default())
}
fn hex_for(words:&[u16],device:Device)->Result<String,String>{
    if words.len()>device.flash_words || words.iter().any(|w| *w>0x3fff) {
        return Err("invalid PIC16 program image".into());
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut out = String::new();
    for (i, chunk) in bytes.chunks(16).enumerate() {
        out.push_str(&record((i * 16) as u16, 0, chunk));
    }
    for (addr,value) in device.config(){out.push_str(&record(addr*2,0,&value.to_le_bytes()));}
    out.push_str(&record(0, 1, &[]));
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config_and_checksum(){
        let h=hex(&[0]).unwrap();
        assert!(h.contains(":02400E00E123AC\n"));
        assert!(h.contains(":02401000FF3F70\n"));
        assert!(h.ends_with(":00000001FF\n"));
        assert!(hex(&[0x4000]).is_err());
    }
}

#[cfg(test)]
mod api_tests {
    use super::*;
    #[test] fn api() {
        let b=build("fn main(){loop{gpio_high();delay_ms(500);gpio_low();delay_ms(500);}}",TARGET,CLOCK_HZ).unwrap();
        assert!(b.words>0 && b.words<b.page_limit);
        assert!(b.hex.ends_with(":00000001FF\n"));
        assert!(build("fn main(){}", "pic18f4550", CLOCK_HZ).is_err());
        assert!(build("fn main(){}", TARGET, 8_000_000).is_err());
    }
}

#[cfg(test)]
mod profile_tests{
use super::*;
#[test]fn every_device_builds(){
 for d in DEVICES{
   let b=build("fn main(){loop{gpio_high();delay_ms(500);gpio_low();delay_ms(500);}}",d.id,CLOCK_HZ).unwrap();
   assert_eq!(b.flash_words,d.flash_words);
   assert!(b.hex.contains(if d.legacy{":02400E00713F00"}else{":02400E00E123AC"}));
   assert_eq!(b.hex.contains(":02401000FF3F70"),!d.legacy);
   assert_eq!(build("fn main(){write_reg(PORTD,1);}",d.id,CLOCK_HZ).is_ok(),d.port_d);
   assert_eq!(build("fn main(){write_reg(ANSEL,0);}",d.id,CLOCK_HZ).is_ok(),!d.legacy);
 }
}
#[test]fn legacy_config_exact(){let h=hex_for(&[0],*device_info("pic16f877a").unwrap()).unwrap();assert!(h.contains(":02400E00713F00"));assert!(!h.lines().any(|l|l.starts_with(":024010")));}
}

#[cfg(test)]mod listing_tests{use super::*;#[test]fn decodes_emitted_instructions(){let b=build("fn main(){gpio_high();delay_ms(10);}",TARGET,CLOCK_HZ).unwrap();assert!(b.listing.contains("0000  2805  GOTO 0x0005"));assert!(b.listing.contains("CALL"));assert!(b.listing.contains("RETURN"));assert!(!b.listing.contains("DW "));}}

/// Top-level function outline, with one-based lines. Empty when source cannot be parsed.
pub fn symbols(source:&str)->Vec<(String,usize)>{
    let Ok(file)=syn::parse_file(source)else{return Vec::new()};
    file.items.into_iter().filter_map(|item|match item{syn::Item::Fn(f)=>Some((f.sig.ident.to_string(),f.sig.ident.span().start().line)),_=>None}).collect()
}
#[cfg(test)]mod diagnostic_tests{use super::*;#[test]fn source_location(){let e=build("fn main(){\nlet a:u8=1;\na=2;\n}",TARGET,CLOCK_HZ).unwrap_err();assert!(e.contains("[line 3, col 1]"),"{e}");assert_eq!(symbols("\nfn main(){}\nfn helper(){}"),vec![("main".to_string(),2),("helper".to_string(),3)]);}}

#[cfg(test)]mod large_program_tests{use super::*;#[test]fn cross_page_execution(){let source=format!("fn main(){{{} let a:u8=7;if a>6{{helper();}}else{{gpio_low();}}loop{{}}}} fn helper(){{gpio_high();}}","write_reg(PORTD,0);".repeat(400));let b=build(&source,TARGET,CLOCK_HZ).unwrap();assert!(b.words>2048);let mut m=simulator::Machine::from_build(&b).unwrap();m.run(10000).unwrap();assert_eq!(m.memory(8)&1,1);assert!(m.stack.is_empty());assert!(build(&source,"pic16f882",CLOCK_HZ).is_err());}}

/// Semantic declarations for the supported subset. Parsed AST rather than raw token matching.
#[derive(Clone,Debug)]pub struct SemanticSymbol{pub name:String,pub kind:String,pub line:usize,pub signature:String}
pub fn semantic_symbols(source:&str)->Vec<SemanticSymbol>{
 use syn::spanned::Spanned;
 fn scalar_name(t:&syn::Type)->&str{match t{syn::Type::Path(p) if p.path.is_ident("bool")=>"bool",syn::Type::Path(p) if p.path.is_ident("u8")=>"u8",syn::Type::Path(p) if p.path.is_ident("u16")=>"u16",syn::Type::Path(p) if p.path.is_ident("u32")=>"u32",syn::Type::Path(p) if p.path.is_ident("usize")=>"usize",_=>"?"}}
 let Ok(file)=syn::parse_file(source)else{return vec![]};let mut out=Vec::new();
 for item in file.items{match item{
  syn::Item::Fn(f)=>{let name=f.sig.ident.to_string();let args=f.sig.inputs.iter().filter_map(|a|if let syn::FnArg::Typed(t)=a{if let syn::Pat::Ident(p)=&*t.pat{Some(format!("{}: {}",p.ident,if let syn::Type::Reference(r)=&*t.ty{format!("&{}{}",if r.mutability.is_some(){"mut "}else{""},scalar_name(&r.elem))}else{scalar_name(&t.ty).to_owned()}))}else{None}}else{None}).collect::<Vec<_>>().join(", ");let ret=match &f.sig.output{syn::ReturnType::Default=>String::new(),syn::ReturnType::Type(_,t)=>format!(" -> {}",scalar_name(t))};out.push(SemanticSymbol{name:name.clone(),kind:"function".into(),line:f.sig.ident.span().start().line,signature:format!("fn {name}({args}){ret}")});},
  syn::Item::Const(c)=>{out.push(SemanticSymbol{name:c.ident.to_string(),kind:"constant".into(),line:c.span().start().line,signature:format!("const {}: u8",c.ident)});},_=>{}
 }}out
}
#[cfg(test)]mod language_v2_tests{use super::*;#[test]fn const_continue_comparisons(){let s="const LIMIT:u8=3; fn main(){let mut n:u8=0;while n<LIMIT{n=n.wrapping_add(1);if n<=2{continue;}gpio_high();}loop{}}";let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=simulator::Machine::from_build(&b).unwrap();m.run(500).unwrap();assert_eq!(m.memory(8)&1,1);assert_eq!(m.memory(0x20),3);assert_eq!(semantic_symbols(s).len(),2);}}

#[cfg(test)]mod experiment6_tests{use super::*;#[test]fn motor_pwm_registers(){let b=build(include_str!("../examples/experiment6/main.rs"),TARGET,CLOCK_HZ).unwrap();let mut m=simulator::Machine::from_build(&b).unwrap();m.run(20000).unwrap();assert_eq!(m.latch(0x92),249);assert_eq!(m.latch(0x1d),12);assert_eq!(m.latch(0x12),6);assert_eq!(m.latch(0x1b),0);assert_eq!(m.latch(0x87),241);assert_eq!(m.latch(7),8);}}

#[cfg(test)]
mod argument_tests {
    use super::*;
    #[test]
    fn nested_multi_argument_calls_preserve_evaluation_order() {
        let code="fn sum(a:u8,b:u8)->u8{a.wrapping_add(b)} fn three(a:u8,b:u8,c:u8)->u8{a.wrapping_add(b).wrapping_add(c)} fn main(){let x:u8=three(1,sum(2,3),sum(4,sum(5,6)));write_reg(PORTD,x);loop{}}";
        let image=build(code,TARGET,CLOCK_HZ).unwrap();
        let mut m=simulator::Machine::from_build(&image).unwrap();m.run(1000).unwrap();
        assert_eq!(m.latch(8),21);
        assert!(build("fn f(a:u8,a:u8){} fn main(){}",TARGET,CLOCK_HZ).is_err());
    }
}

#[cfg(test)] mod table_tests{
 use super::*;
 #[test] fn indexed_and_literal_lookup(){
    let b=build("const MAP:[u8;3]=[8,23,45];fn main(){let i:u8=1;let a:u8=MAP[i];write_reg(PORTD,a.wrapping_add(MAP[2]));loop{}}",TARGET,CLOCK_HZ).unwrap();
    let mut m=simulator::Machine::from_build(&b).unwrap();m.run(1000).unwrap();assert_eq!(m.latch(8),68);
    assert!(build("const A:[u8;1]=[1];fn main(){let x:u8=A[1];}",TARGET,CLOCK_HZ).is_err());
 }
}

#[cfg(test)] mod aggregate_tests{
 use super::*;
 #[test] fn array_and_record_mutation(){
 let b=build("struct Pins{dir:u8,duty:u8} fn main(){let mut a:[u8;3]=[0;3];let mut p:Pins=Pins{duty:25,dir:1};let i:u8=2;a[i]=p.duty;p.duty=a[i].wrapping_add(p.dir);write_reg(PORTD,p.duty);loop{}}",TARGET,CLOCK_HZ).unwrap();
 let mut m=simulator::Machine::from_build(&b).unwrap();m.run(1000).unwrap();assert_eq!(m.latch(8),26);
 assert!(build("fn main(){let a:[u8;2]=[1,2];a[1]=3;}",TARGET,CLOCK_HZ).is_err());
 }
}

#[cfg(test)]mod cep07b_outline_tests{use super::*;#[test]fn scalar_signature_is_not_hardcoded(){let s=semantic_symbols("fn f(a:bool,b:u8)->bool{a} fn main(){}");assert_eq!(s[0].signature,"fn f(a: bool, b: u8) -> bool");}}

#[cfg(test)]
mod cep07d_flow_tests{
    use super::*;
    #[test]fn distinct_lexical_bindings_can_reuse_ram(){
        let src="fn main(){ {let x=1u8;write_reg(PORTD,x);} {let x=2u8;write_reg(PORTD,x);} loop{}}";
        let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
        assert_eq!(r.bindings.len(),2);
        let a=&r.bindings[0];let b=&r.bindings[1];
        assert_ne!(a.id,b.id);assert_eq!(a.name,b.name);
        assert_eq!(a.bank_zero_address,b.bank_zero_address);
        assert!(a.lexical_end.unwrap()<=b.storage_begin);
        assert_eq!(a.layout,BindingLayout::U8);
    }
    #[test]fn nested_shadowing_and_typed_parameter_identity(){
        let src="fn f(x:bool)->bool{{let x=2u8;write_reg(PORTD,x);}x} fn main(){let v=f(true);if v{gpio_high();}loop{}}";
        let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
        let x:Vec<_>=r.bindings.iter().filter(|b|b.function=="f"&&b.name=="x").collect();
        assert_eq!(x.len(),2);assert_ne!(x[0].id,x[1].id);
        assert!(x[0].parameter);assert_eq!(x[0].layout,BindingLayout::Bool);
        assert_eq!(x[1].layout,BindingLayout::U8);
        assert_ne!(x[0].bank_zero_address,x[1].bank_zero_address);
        assert!(x[0].lexical_end.unwrap()>=x[1].lexical_end.unwrap());
    }
    #[test]fn graph_partition_and_successor_targets(){
        let src="fn f(x:u8)->u8{x.wrapping_add(1)} fn main(){let mut x=0u8;while x<3{x=f(x);if x==2{continue;}if x==3{break;}}loop{}}";
        let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
        let b=build(src,TARGET,CLOCK_HZ).unwrap();
        assert_eq!(r.symbolic_instruction_count,b.words);
        assert_eq!(r.blocks.first().unwrap().start,0);
        assert_eq!(r.blocks.last().unwrap().end_exclusive,r.symbolic_instruction_count);
        for pair in r.blocks.windows(2){assert_eq!(pair[0].end_exclusive,pair[1].start);}
        for edge in r.blocks.iter().flat_map(|b|b.successors.iter()){
            assert!(r.blocks.iter().any(|b|b.start==edge.target));
        }
        assert!(r.blocks.iter().flat_map(|b|&b.successors).any(|e|e.kind==EdgeKind::Call));
        assert!(r.blocks.iter().any(|b|b.successors.iter().any(|e|e.target<=b.start)));
        assert!(r.function_entries.iter().any(|(name,_)|name=="f"));
    }
    #[test]fn inspection_rejects_invalid_programs_and_targets(){
        assert!(analyze_control_flow("fn main(){let a=1;}",TARGET,CLOCK_HZ).is_err());
        assert!(analyze_control_flow("fn main(){}", "pic18f4550",CLOCK_HZ).is_err());
        assert!(analyze_control_flow("fn main(){}",TARGET,8_000_000).is_err());
    }
    #[test]fn flow_inspection_all_classic_profiles(){
        for d in DEVICES{
            let r=analyze_control_flow("fn main(){let b=true;if b{gpio_high();}loop{}}",d.id,CLOCK_HZ).unwrap();
            assert_eq!(r.bindings[0].layout,BindingLayout::Bool);
            assert_eq!(r.reset_entry,0);
        }
    }
}

#[cfg(test)]
mod cep07d2_place_tests{
    use super::*;
    #[test]fn access_observations_follow_scalar_lowering(){
        let src="fn main(){let mut x=1u8;let mut go=true;x=x.wrapping_add(1);go=x==2;if go{write_reg(PORTD,x);}loop{}}";
        let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
        let x=r.bindings.iter().find(|b|b.name=="x").unwrap().id;
        let go=r.bindings.iter().find(|b|b.name=="go").unwrap().id;
        let kinds=|id|r.accesses.iter().filter(|a|a.place.binding==id).map(|a|a.kind).collect::<Vec<_>>();
        assert_eq!(kinds(x),vec![AccessKind::Initialize,AccessKind::CopyRead,AccessKind::Write,AccessKind::CopyRead,AccessKind::CopyRead]);
        assert_eq!(kinds(go),vec![AccessKind::Initialize,AccessKind::Write,AccessKind::CopyRead]);
        assert!(r.accesses.iter().filter(|a|a.place.binding==go).all(|a|a.ty==PlaceType::Bool));
        assert!(r.accesses.iter().all(|a|a.symbolic_pc<=r.symbolic_instruction_count));
    }
    #[test]fn field_and_index_projection_distinction(){
        let src="struct Pair{a:u8,b:u8} fn main(){let mut p:Pair=Pair{a:1,b:2};let mut a:[u8;2]=[3,4];let i=1u8;p.b=p.a;a[0]=a[i];write_reg(PORTD,p.b);loop{}}";
        let r=analyze_control_flow(src,TARGET,CLOCK_HZ).unwrap();
        let p=r.bindings.iter().find(|b|b.name=="p").unwrap().id;
        let a=r.bindings.iter().find(|b|b.name=="a").unwrap().id;
        let get=|id,kind,projection:&Projection|r.accesses.iter().find(|x|x.place.binding==id&&x.kind==kind&&&x.place.projection==projection).unwrap();
        let read=get(p,AccessKind::CopyRead,&Projection::Field(0));
        let write=get(p,AccessKind::Write,&Projection::Field(1));
        assert!(!read.place.may_overlap(&write.place));
        let read=get(a,AccessKind::CopyRead,&Projection::DynamicIndex);
        let write=get(a,AccessKind::Write,&Projection::ConstantIndex(0));
        assert!(read.place.may_overlap(&write.place));
        assert!(read.symbolic_pc<write.symbolic_pc);
    }
    #[test]fn observations_do_not_confuse_reused_storage(){
        let r=analyze_control_flow("fn main(){{let x=1u8;write_reg(PORTD,x);}{let x=2u8;write_reg(PORTD,x);}loop{}}",TARGET,CLOCK_HZ).unwrap();
        assert_eq!(r.bindings[0].bank_zero_address,r.bindings[1].bank_zero_address);
        let p:Vec<_>=r.accesses.iter().filter(|a|a.kind==AccessKind::CopyRead).collect();
        assert_eq!(p.len(),2);
        assert!(!p[0].place.may_overlap(&p[1].place));
    }
}

#[cfg(test)]
mod cep07d4_source_flow_tests{
    use super::*;
    #[test]fn source_short_circuit_skips_rhs(){
        let src="fn main(){let x=true;let y=false&&x;let z=true||x;if y||z{gpio_high();}loop{}}";
        let r=analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap();
        let x=r.bindings.iter().find(|b|b.name=="x").unwrap().id;
        let f=&r.functions[0];
        let rhs:Vec<_>=f.blocks.iter().enumerate().filter(|(_,b)|b.ops.contains(&SourceOp::Read(x))).collect();
        assert_eq!(rhs.len(),2);
        assert!(rhs.iter().all(|(i,_)|f.facts.initialized_in[*i].is_none()));
        assert!(f.facts.invalid_reads.is_empty());
    }
    #[test]fn scope_exit_on_break_and_continue(){
        let src="fn main(){let mut n=0u8;while n<4{let t=1u8;n=n.wrapping_add(t);if n==2{continue;}if n==3{break;}}loop{}}";
        let r=analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap();
        let t=r.bindings.iter().find(|b|b.name=="t").unwrap().id;
        let f=&r.functions[0];
        let exits=f.blocks.iter().filter(|b|b.ops.contains(&SourceOp::StorageDead(t))).count();
        assert!(exits>=3);assert!(f.facts.invalid_reads.is_empty());
    }
    #[test]fn parameters_and_loop_dataflow(){
        let src="fn f(x:u8)->u8{let mut y=x;while y<3{y=y.wrapping_add(1);}y} fn main(){let n=f(1);write_reg(PORTD,n);loop{}}";
        let r=analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap();
        let x=r.bindings.iter().find(|b|b.function=="f"&&b.name=="x").unwrap().id;
        let f=r.functions.iter().find(|f|f.function=="f").unwrap();
        assert!(f.facts.initialized_in[f.entry].as_ref().unwrap().contains(&x));
        assert!(r.functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
    }
    #[test]fn independent_functions_and_unreachable_loop_exit(){
        let src="fn f(){loop{}gpio_low();} fn main(){f();loop{}}";
        let r=analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap();
        assert_eq!(r.functions.len(),2);
        let f=r.functions.iter().find(|f|f.function=="f").unwrap();
        assert!(f.facts.initialized_in.iter().any(Option::is_none));
    }
    #[test]fn source_flow_does_not_enable_unsupported_language(){
        assert!(analyze_source_flow("fn main(){let x=1;}",TARGET,CLOCK_HZ).is_err());
        assert!(analyze_source_flow("fn main(){let x=1u8;let r=&mut x;}",TARGET,CLOCK_HZ).is_err());
    }
}
