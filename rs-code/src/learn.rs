//! Canonical bilingual Markdown encyclopedia; no network or legacy JSON content dependency.
use include_dir::{include_dir,Dir};
use serde::Deserialize;
use std::{collections::BTreeSet,fs,io::Read,path::{Path,PathBuf}};
static BUNDLED:Dir=include_dir!("$CARGO_MANIFEST_DIR/../docs/encyclopedia");
const LIMIT:usize=1024*1024;
#[derive(Clone,Copy,Debug,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub enum Book{Guide,Pic,Arduino,Reference}
impl Book{
 pub fn label(self,tr:bool)->&'static str{match (self,tr){
 (Self::Guide,true)=>"IDE Kılavuzu",(Self::Guide,false)=>"IDE Handbook",
 (Self::Pic,true)=>"PIC Programlama",(Self::Pic,false)=>"PIC Programming",
 (Self::Arduino,_)=>"Arduino / AVR",
 (Self::Reference,true)=>"Arşiv Kılavuzları",(Self::Reference,false)=>"Archived Handbooks",
 }}
 fn directory(self)->&'static str{match self{Self::Guide=>"01-guide",Self::Pic=>"02-pic",Self::Arduino=>"03-arduino",Self::Reference=>"04-reference"}}
}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]
struct Catalog{schema_version:u32,pages:Vec<Entry>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]
struct Entry{book:Book,number:String,path:String,example:bool,archived:bool}
pub struct Lesson{
 pub book:Book,pub number:String,pub chapter:String,pub path:String,pub archived:bool,
 tr_title:String,en_title:String,tr:String,en:String,detail_tr:String,detail_en:String,pub code:Option<String>,
}
impl Lesson{
 pub fn title(&self,tr:bool)->&str{if tr{&self.tr_title}else{&self.en_title}}
 pub fn body(&self,tr:bool)->&str{if tr{&self.tr}else{&self.en}}
 pub fn detail(&self,tr:bool)->&str{if tr{&self.detail_tr}else{&self.detail_en}}
 pub fn chapter_title(&self,tr:bool)->&str{match (self.chapter.as_str(),tr){
 ("01-workspace",true)=>"Çalışma alanı",("01-workspace",false)=>"Workspace",
 ("02-build-and-hardware",true)=>"Derleme ve donanım",("02-build-and-hardware",false)=>"Build and hardware",
 ("03-tools",true)=>"Araçlar",("03-tools",false)=>"Tools",
 ("01-foundations",true)=>"Temeller",("01-foundations",false)=>"Foundations",
 ("02-peripherals",true)=>"Fonksiyonlar ve çevre birimleri",("02-peripherals",false)=>"Functions and peripherals",
 ("03-applications",true)=>"Uygulamalar",("03-applications",false)=>"Applications",
 ("01-avr",true)=>"AVR geliştirme",("01-avr",false)=>"AVR development",
 ("01-original-handbooks",true)=>"Özgün kılavuzlar",("01-original-handbooks",false)=>"Original handbooks",
 _=>&self.chapter,
 }}
 pub fn matches(&self,q:&str)->bool{
  let q=q.to_lowercase();[self.title(true),self.title(false),self.body(true),self.body(false),self.detail(true),self.detail(false),self.chapter_title(true),self.chapter_title(false),self.book.label(true),self.book.label(false),self.code.as_deref().unwrap_or("")].iter().any(|s|s.to_lowercase().contains(&q))
 }
}
pub fn directory()->Option<PathBuf>{Some(std::env::current_exe().ok()?.parent()?.join("docs/encyclopedia"))}
fn split(raw:&str)->Result<(String,String,String),String>{
 let (title,body)=raw.split_once('\n').ok_or("Missing Markdown body")?;
 let title=title.trim_end_matches('\r').strip_prefix("# ").ok_or("Missing H1 title")?.trim();
 if title.is_empty(){return Err("Empty page title".into());}
 let (body,notes)=body.split_once("<!-- practical-notes -->").unwrap_or((body,""));
 if body.trim().is_empty(){return Err("Empty page body".into());}
 Ok((title.into(),body.trim().into(),notes.trim().into()))
}
fn load_catalog(read:impl Fn(&str)->Result<String,String>)->Result<Vec<Lesson>,String>{
 let c:Catalog=serde_json::from_str(&read("index.json")?).map_err(|e|e.to_string())?;
 if c.schema_version!=1||c.pages.is_empty()||c.pages.len()>512{return Err("Unsupported or empty encyclopedia catalog".into());}
 let mut ids=BTreeSet::new();let mut paths=BTreeSet::new();let mut out=Vec::new();
 for e in c.pages{
  let parts:Vec<_>=e.path.split('/').collect();
  if parts.len()!=3||parts[0]!=e.book.directory()||parts[2]!=e.number||e.number.len()!=2||!e.number.bytes().all(|b|b.is_ascii_digit())||parts.iter().any(|p|p.is_empty()||!p.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_'))||!ids.insert((e.book,e.number.clone()))||!paths.insert(e.path.clone()){return Err(format!("Invalid or duplicate page: {}",e.path));}
  let (tr_title,tr,detail_tr)=split(&read(&format!("{}/tr.md",e.path))?).map_err(|x|format!("{}/tr.md: {x}",e.path))?;
  let (en_title,en,detail_en)=split(&read(&format!("{}/en.md",e.path))?).map_err(|x|format!("{}/en.md: {x}",e.path))?;
  let code=if e.example{Some(read(&format!("{}/example.rs",e.path))?)}else{None};
  out.push(Lesson{book:e.book,number:e.number,chapter:parts[1].to_owned(),path:e.path,archived:e.archived,tr_title,en_title,tr,en,detail_tr,detail_en,code});
 }
 out.sort_by(|a,b|(a.book,&a.number).cmp(&(b.book,&b.number)));Ok(out)
}
fn embedded()->Result<Vec<Lesson>,String>{load_catalog(|name|{
 let f=BUNDLED.get_file(name).ok_or_else(||format!("Missing bundled page: {name}"))?;
 if f.contents().len()>LIMIT{return Err(format!("Page exceeds size limit: {name}"));}
 f.contents_utf8().map(str::to_owned).ok_or_else(||format!("Invalid UTF-8: {name}"))
})}
fn external(dir:&Path)->Result<Vec<Lesson>,String>{
 let root=dir.canonicalize().map_err(|e|e.to_string())?;
 load_catalog(|name|{
  let path=root.join(name);let actual=path.canonicalize().map_err(|e|format!("{name}: {e}"))?;
  if !actual.starts_with(&root)||!actual.is_file(){return Err(format!("Page escapes archive: {name}"));}
  let mut data=Vec::new();fs::File::open(actual).map_err(|e|e.to_string())?.take((LIMIT+1) as u64).read_to_end(&mut data).map_err(|e|e.to_string())?;
  if data.len()>LIMIT{return Err(format!("Page exceeds size limit: {name}"));}
  String::from_utf8(data).map_err(|e|e.to_string())
 })
}
pub fn load()->(Vec<Lesson>,Vec<String>){
 let mut errors=Vec::new();
 if let Some(dir)=directory().filter(|p|p.exists()){match external(&dir){Ok(p)=>return(p,errors),Err(e)=>errors.push(format!("External encyclopedia invalid; embedded fallback / Harici ansiklopedi geçersiz; gömülü arşiv kullanılıyor: {e}"))}}
 match embedded(){Ok(p)=>(p,errors),Err(e)=>{errors.push(e);(Vec::new(),errors)}}
}
/// Lightweight native Markdown rendering: headings, paragraphs, lists, fenced code and quotes.
pub fn render(ui:&mut eframe::egui::Ui,raw:&str,font:f32){
 use eframe::egui::{self,RichText};
 let mut code=false;let mut fenced=String::new();let mut para=String::new();
 fn flush(ui:&mut egui::Ui,para:&mut String,font:f32){if !para.is_empty(){ui.label(RichText::new(std::mem::take(para)).size(font));ui.add_space(4.);}}
 for line in raw.lines(){
  if line.trim_start().starts_with("~~~")||line.trim_start().starts_with("\u{60}\u{60}\u{60}"){
   if code{ui.group(|ui|{ui.monospace(std::mem::take(&mut fenced));});}else{flush(ui,&mut para,font);}code=!code;continue;
  }
  if code{fenced.push_str(line);fenced.push('\n');continue;}
  if line.trim().is_empty(){flush(ui,&mut para,font);continue;}
  if let Some(h)=line.strip_prefix("### ").or_else(||line.strip_prefix("## ")).or_else(||line.strip_prefix("# ")){flush(ui,&mut para,font);ui.add_space(5.);ui.label(RichText::new(h).size(font+3.).strong());continue;}
  if line.starts_with("- ")||line.starts_with("* ")||line.starts_with("• ")||line.starts_with("> "){
   flush(ui,&mut para,font);ui.label(RichText::new(line).size(font));continue;
  }
  if !para.is_empty(){para.push('\n');}para.push_str(line);
 }
 if code&&!fenced.is_empty(){ui.monospace(fenced);}
 flush(ui,&mut para,font);
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn shipped_pages(){
  let pages=embedded().unwrap();assert_eq!(pages.len(),24);
  assert_eq!(pages.iter().filter(|p|p.book==Book::Guide).count(),7);
  assert_eq!(pages.iter().filter(|p|p.book==Book::Pic).count(),11);
  assert_eq!(pages.iter().filter(|p|p.book==Book::Arduino).count(),4);
  assert_eq!(pages.iter().filter(|p|p.book==Book::Reference).count(),2);
  assert!(pages.iter().any(|p|p.book==Book::Arduino&&p.matches("USBasp")));
  for p in pages{if let Some(src)=p.code{assert!(rustpic::build(&src,rustpic::TARGET,rustpic::CLOCK_HZ).is_ok(),"{}",p.en_title);}}
 }
 #[test]fn invalid_catalog_and_markdown(){
  assert!(split("title\nbody").is_err());assert!(split("# Title\n").is_err());
  let invalid=r#"{"schema_version":1,"pages":[{"book":"Pic","number":"01","path":"02-pic/../01","example":false,"archived":false}]}"#;
  assert!(load_catalog(|_|Ok(invalid.into())).is_err());
  assert!(external(tempfile::tempdir().unwrap().path()).is_err());
 }
}
