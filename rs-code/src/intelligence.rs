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
 if rustpic::device_info(target).is_some_and(|d|d.id=="pic16f887"){
  for &(name,desc) in rustpic::HAL_INTRINSICS{
   candidates.push(Proposal{label:name.into(),body:name.into(),description:format!("F887 HAL · {desc}")});
  }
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
 if register_error(&diagnostic.message).is_some(){
  // Correct only compiler-located exact case mismatches, never substitute peripherals.
  // Keep work bounded and offer nothing unless the final source fully builds.
  let mut candidate=source.to_owned();
  let mut current=diagnostic;
  let device=rustpic::device_info(target)?;
  for count in 1..=8 {
   let name=register_error(&current.message)?;
   let canonical=rustpic::REGISTER_NAMES.iter().copied().find(|n|n.eq_ignore_ascii_case(name)&&device.register(n).is_some())?;
   let (line,col)=diagnostic_location(&current.message)?;
   let start=byte_at(&candidate,cursor_at(&candidate,line,col));
   let end=start.checked_add(name.len())?;
   if candidate.get(start..end)!=Some(name)||canonical==name{return None;}
   if candidate[end..].chars().next().is_some_and(|c|c.is_alphanumeric()||c=='_'){return None;}
   candidate.replace_range(start..end,canonical);
   current=check(&candidate,target);
   if current.ok{return Some((format!("Register spelling / Register yazımı ({count})"),candidate));}
  }
  return None;
 }
 if diagnostic.message.contains("missing fn main") && source.trim().is_empty(){let x="fn main() {\n    loop {}\n}\n".to_owned();return Some(("Create main / main oluştur".into(),x));}
 if diagnostic.message.contains("assignment to immutable variable"){
  let bytes=source.as_bytes();
  for (i,_) in source.match_indices("let ").take(32){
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

pub fn diagnostic_location(message:&str)->Option<(usize,usize)>{
 let (prefix,_)=message.strip_prefix("[line ")?.split_once(']')?;
 let (line,col)=prefix.split_once(", col ")?;
 let line=line.parse::<usize>().ok()?;let col=col.parse::<usize>().ok()?;
 (line>0&&col>0).then_some((line,col))
}
pub fn diagnostic_line(message:&str)->Option<usize>{diagnostic_location(message).map(|x|x.0)}
pub fn cursor_at(source:&str,line:usize,col:usize)->usize{
 let mut offset=0;
 for (i,row) in source.split('\n').enumerate(){
  if i+1==line.max(1){return offset+col.saturating_sub(1).min(row.trim_end_matches('\r').chars().count());}
  offset+=row.chars().count()+1;
 }
 source.chars().count()
}
fn register_error(message:&str)->Option<&str>{
 let (_,body)=message.split_once("] ")?;
 let (name,_)=body.strip_prefix("Register ")?.split_once(" unavailable on ")?;
 Some(name)
}
pub fn fix_guidance(source:&str,target:&str,tr:bool)->String{
 let d=check(source,target);
 diagnostic_guidance(&d,target,tr)
}
pub fn diagnostic_guidance(d:&Check,target:&str,tr:bool)->String{
 if d.ok{return crate::loc(tr,"No compiler error remains.","Derleyici hatası kalmadı.").into();}
 if let Some(name)=register_error(&d.message){
  if rustpic::REGISTER_NAMES.contains(&name){
   return format!("{}: {}. {}",name,target,crate::loc(tr,"Register is not supported on this target. Check its datasheet; do not substitute or delete it automatically.","Register bu hedefte desteklenmiyor. Veri sayfasını kontrol et; otomatik olarak değiştirme veya silme."));
  }
  return format!("{}: {}",name,crate::loc(tr,"Unknown or unsupported register. Check the device datasheet and target; report missing support to RustPIC.","Bilinmeyen veya desteklenmeyen register. Hedefi ve veri sayfasını kontrol et; eksik desteği RustPIC'e bildir."));
 }
 crate::loc(tr,"No compiler-accepted safe edit found. Review the diagnostic and RustPIC language limits; the source has not changed.","Derleyicinin kabul ettiği güvenli bir değişiklik bulunamadı. Hata mesajını ve RustPIC dil sınırlarını incele; kaynak değiştirilmedi.").into()
}
#[cfg(test)]
mod navigation_tests{
 use super::*;
 #[test]fn unicode_and_crlf_navigation(){let s="// Türkçe\r\n  abc\n";assert_eq!(cursor_at(s,2,3),13);assert_eq!(cursor_at(s,999,1),s.chars().count());assert_eq!(diagnostic_location("[line 124, col 5] error"),Some((124,5)));}
 #[test]fn register_case_fix_and_guidance(){let s="fn main(){write_reg(cm1con0,0);loop{}}";let (_,f)=quick_fix(s,"pic16f887").unwrap();assert!(f.contains("CM1CON0"));assert!(check(&f,"pic16f887").ok);
 let s="fn main(){write_reg(CM1CON0,0);}";assert!(quick_fix(s,"pic16f877a").is_none());assert!(fix_guidance(s,"pic16f877a",true).contains("CM1CON0"));}
}

pub fn parse_location(text:&str)->Option<(usize,usize)>{
 let (l,c)=text.trim().split_once(':').unwrap_or((text.trim(),"1"));
 let line=l.trim().parse::<usize>().ok()?;let col=c.trim().parse::<usize>().ok()?;
 (line>0&&col>0).then_some((line,col))
}
#[cfg(test)]
#[test]
fn go_to_input_validation(){
 assert_eq!(parse_location("124:5"),Some((124,5)));
 assert_eq!(parse_location(" 124 "),Some((124,1)));
 for s in ["","0","3:0","-1","3:4:5","abc","99999999999999999999999999999999"]{assert_eq!(parse_location(s),None);}
}

/// Preview a contiguous changed line range. Exact bytes remain in the proposal.
pub struct ChangePreview {pub first_line:usize,pub before:String,pub after:String,pub removed:usize,pub added:usize}
pub fn change_preview(before:&str,after:&str)->ChangePreview{
 let a:Vec<_>=before.split_inclusive('\n').collect();
 let b:Vec<_>=after.split_inclusive('\n').collect();
 let prefix=a.iter().zip(&b).take_while(|(x,y)|x==y).count();
 let suffix=a[prefix..].iter().rev().zip(b[prefix..].iter().rev()).take_while(|(x,y)|x==y).count();
 let old=&a[prefix..a.len()-suffix];let new=&b[prefix..b.len()-suffix];
 ChangePreview{first_line:prefix+1,before:old.concat(),after:new.concat(),removed:old.len(),added:new.len()}
}
pub struct FixProposal{pub doc_id:u64,pub target:String,pub original:String,pub title:String,pub code:String}
impl FixProposal{
 pub fn matches(&self,id:u64,target:&str,source:&str)->bool{self.doc_id==id&&self.target==target&&self.original==source}
}
#[cfg(test)]
mod fix_preview_tests{
 use super::*;
 #[test]fn multiple_register_cases(){
  let s="fn main(){write_reg(cm1con0,0);write_reg(cm2con0,0);loop{}}";
  let (_,f)=quick_fix(s,"pic16f887").unwrap();assert!(f.contains("CM1CON0")&&f.contains("CM2CON0"));assert!(check(&f,"pic16f887").ok);
  assert!(quick_fix("fn main(){write_reg(cm1con0,0);write_reg(UNKNOWN,0);}", "pic16f887").is_none());
 }
 #[test]fn bounded_register_fixes(){
  let s=format!("fn main(){{{}loop{{}}}}","write_reg(cm1con0,0);".repeat(9));
  assert!(quick_fix(&s,"pic16f887").is_none());
 }
 #[test]fn preview_exact_line_range(){
  let p=change_preview("// Türkçe\r\nold\r\nend\r\n","// Türkçe\r\nnew\r\nend\r\n");
  assert_eq!((p.first_line,p.removed,p.added),(2,1,1));assert_eq!(p.before,"old\r\n");assert_eq!(p.after,"new\r\n");
  let p=change_preview("a\n","a\nb\n");assert_eq!((p.first_line,p.removed,p.added),(2,0,1));
  let p=change_preview("","x");assert_eq!(p.before,"");assert_eq!(p.after,"x");
 }
 #[test]fn proposal_requires_same_document_target_and_text(){
  let p=FixProposal{doc_id:7,target:"pic16f887".into(),original:"old".into(),title:"test".into(),code:"new".into()};
  assert!(p.matches(7,"pic16f887","old"));
  assert!(!p.matches(8,"pic16f887","old"));assert!(!p.matches(7,"pic16f877a","old"));assert!(!p.matches(7,"pic16f887","edited"));
 }
}
