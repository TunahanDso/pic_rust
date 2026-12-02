//! Small compiler-aware language service. No cloud or arbitrary code execution.
use std::collections::BTreeSet;
use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Snippet {pub name:String,pub prefix:String,pub body:String,pub description:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Extension {pub schema_version:u32,pub id:String,pub name:String,pub version:String,pub snippets:Vec<Snippet>}
impl Extension {
 pub fn validate(&self)->Result<(),String>{
  if self.schema_version!=1 || !crate::project::valid_name(&self.id) || !crate::project::version_valid(&self.version) || self.name.is_empty() || self.name.len()>120 || self.snippets.len()>100 {return Err("Invalid extension metadata or schema".into());}
  let mut prefixes=BTreeSet::new();
  for s in &self.snippets {
   if s.name.is_empty() || s.name.len()>120 || s.prefix.is_empty() || s.prefix.len()>64 || !s.prefix.chars().all(|c|c.is_ascii_alphanumeric()||c=='_') || s.body.len()>16000 || s.description.len()>2000 || !prefixes.insert(&s.prefix) {return Err("Invalid snippet or duplicate prefix".into());}
  } Ok(())
 }
}
pub fn builtin()->Vec<Extension>{
 vec![Extension{schema_version:1,id:"tunix-core".into(),name:"Tunix RustPIC snippets".into(),version:"1.0.0".into(),snippets:[
 ("main","fn main() {\n    loop {}\n}","Entry point"),
 ("blink","loop {\n    gpio_high();\n    delay_ms(500);\n    gpio_low();\n    delay_ms(500);\n}","GPIO blink loop"),
 ("letmut","let mut value: u8 = 0;","Mutable byte"),
 ("if","if value == 0 {\n    gpio_high();\n} else {\n    gpio_low();\n}","Conditional"),
 ("while","while value != 0 {\n    value = value.wrapping_sub(1);\n}","Count down"),
 ("regwrite","write_reg(PORTB, 0);","Register write"),
 ("regread","let value: u8 = read_reg(PORTB);","Register read"),
 ].into_iter().map(|(prefix,body,desc)|Snippet{name:prefix.into(),prefix:prefix.into(),body:body.into(),description:desc.into()}).collect()}]
}
pub fn byte_at(s:&str,char_pos:usize)->usize{s.char_indices().nth(char_pos).map(|(i,_)|i).unwrap_or(s.len())}
pub fn prefix(s:&str,char_pos:usize)->(usize,usize,&str){
 let end=byte_at(s,char_pos);
 let start=s[..end].char_indices().rev().find(|(_,c)|!c.is_ascii_alphanumeric()&&*c!='_').map(|(i,c)|i+c.len_utf8()).unwrap_or(0);
 (start,end,&s[start..end])
}
#[derive(Clone,Debug)]
pub struct Proposal{pub label:String,pub body:String,pub description:String}
pub fn suggestions(source:&str,position:usize,target:&str,extensions:&[Extension],disabled:&[String],all:bool)->Vec<Proposal>{
 let (_,end,p)=prefix(source,position);
 // Don't offer auto-completion inside a line comment.
 if !all && (p.is_empty() || source[..end].rsplit('\n').next().unwrap_or("").contains("//")){return vec![];}
 let mut candidates=Vec::new();
 for (name,desc) in [("fn","function"),("let","local binding"),("mut","mutable"),("u8","8-bit unsigned"),("if","condition"),("else","alternative"),("while","loop condition"),("loop","infinite loop"),("break","exit loop"),("continue","next iteration"),("const","literal u8 constant"),("gpio_high","target GPIO high"),("gpio_low","target GPIO low"),("delay_ms","1..1000 ms literal"),("read_reg","read SFR"),("write_reg","write SFR"),("wrapping_add","modulo 256"),("wrapping_sub","modulo 256"),("true","condition"),("false","condition")] {
  candidates.push(Proposal{label:name.into(),body:name.into(),description:desc.into()});
 }
 if let Some(d)=rustpic::device_info(target){for &n in rustpic::REGISTER_NAMES {if let Some(a)=d.register(n){candidates.push(Proposal{label:n.into(),body:n.into(),description:format!("SFR 0x{a:03X}")});}}}
 for s in rustpic::semantic_symbols(source){candidates.push(Proposal{label:s.name.clone(),body:s.name,description:s.signature});}
 // Incomplete source falls back to lexical hints, not a scope-aware type checker.
 let mut words=source.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_');
 while let Some(w)=words.next(){if w=="fn"||w=="let"{let mut name=words.find(|s|!s.is_empty()).unwrap_or("");if name=="mut"{name=words.find(|s|!s.is_empty()).unwrap_or("");}if !name.is_empty(){candidates.push(Proposal{label:name.into(),body:name.into(),description:"source symbol".into()});}}}
 for e in extensions{if disabled.contains(&e.id){continue;}for s in &e.snippets{candidates.push(Proposal{label:s.prefix.clone(),body:s.body.clone(),description:format!("{} · {}",e.name,s.description)});}}
 let mut seen=BTreeSet::new();
 candidates.retain(|x|x.label.starts_with(p)&&(all||x.body!=p)&&seen.insert((x.label.clone(),x.body.clone())));
 candidates.sort_by(|a,b|a.label.cmp(&b.label));candidates.truncate(12);candidates
}
pub fn replace_prefix(source:&mut String,pos:usize,body:&str)->usize{
 let (a,b,_)=prefix(source,pos);let new_pos=source[..a].chars().count()+body.chars().count();
 source.replace_range(a..b,body);new_pos
}
#[derive(Clone,Debug)]
pub struct Check{pub message:String,pub ok:bool,pub words:usize}
pub fn check(source:&str,target:&str)->Check{
 if source.len()>1_000_000{return Check{message:"Source exceeds 1 MB".into(),ok:false,words:0};}
 match rustpic::build(source,target,rustpic::CLOCK_HZ){
  Ok(b)=>Check{message:format!("{} / {} words",b.words,b.page_limit),ok:true,words:b.words},
  Err(e)=>Check{message:e,ok:false,words:0},
 }
}
// Fixes are conservative full-token edits and must pass the compiler before offered.
pub fn quick_fix(source:&str,target:&str)->Option<(String,String)>{
 let diagnostic=check(source,target);if diagnostic.ok{return None;}
 if diagnostic.message.contains("missing fn main") && source.trim().is_empty(){let x="fn main() {\n    loop {}\n}\n".to_owned();return Some(("Create main / main oluştur".into(),x));}
 if diagnostic.message.contains("assignment to immutable variable"){
  let bytes=source.as_bytes();
  for (i,_) in source.match_indices("let "){
   if i>0&&(bytes[i-1].is_ascii_alphanumeric()||bytes[i-1]==b'_'){continue;}
   if source[i+4..].starts_with("mut "){continue;}
   let mut candidate=source.to_owned();candidate.insert_str(i+4,"mut ");
   if check(&candidate,target).ok{return Some(("Make binding mutable / let mut ekle".into(),candidate));}
  }
 }
 None
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn unicode_cursor(){let mut s="// türkçe\nread_re".to_owned();let n=s.chars().count();let at=replace_prefix(&mut s,n,"read_reg");assert!(s.ends_with("read_reg"));assert_eq!(at,s.chars().count());}
 #[test]fn target_aware(){let a=suggestions("PORT",4,"pic16f882",&[],&[],false);assert!(a.iter().any(|x|x.label=="PORTB"));assert!(!a.iter().any(|x|x.label=="PORTD"));}
 #[test]fn fixes(){let s="fn main(){let a:u8=1;a=2;}";let (_,f)=quick_fix(s,"pic16f887").unwrap();assert!(check(&f,"pic16f887").ok);}
 #[test]fn extension_schema(){let mut e=builtin().remove(0);assert!(e.validate().is_ok());e.schema_version=2;assert!(e.validate().is_err());}
}

pub fn diagnostic_line(message:&str)->Option<usize>{message.strip_prefix("[line ")?.split(',').next()?.parse::<usize>().ok().filter(|n|*n>0)}
