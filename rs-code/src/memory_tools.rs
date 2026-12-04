//! Readback inspection is intentionally separate from the native write gate.
use std::{collections::BTreeMap,fs,io::{Read,Write},path::Path};
#[derive(Clone,Debug)]
pub struct Image{pub target:String,pub raw:String,pub bytes:BTreeMap<u32,u8>}
impl Image{
 pub fn load(path:&Path,target:&str)->Result<Self,String>{
  let mut raw=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(1_000_001).read_to_end(&mut raw).map_err(|e|e.to_string())?;
  if raw.len()>1_000_000{return Err("Readback file too large.".into());}
  Self::parse(std::str::from_utf8(&raw).map_err(|e|e.to_string())?,target)
 }
 pub fn parse(raw:&str,target:&str)->Result<Self,String>{
  if raw.len()>1_000_000||!raw.is_ascii(){return Err("Invalid readback HEX size or encoding.".into());}
  let mut bytes=BTreeMap::new();let mut base=0u32;let mut eof=false;
  for line in raw.lines().filter(|s|!s.trim().is_empty()){
   if eof{return Err("Data after EOF".into());}
   let r=line.strip_prefix(':').ok_or("HEX record missing colon")?;
   if r.len()<10||r.len()%2!=0{return Err("Malformed HEX record".into());}
   let b=(0..r.len()).step_by(2).map(|i|u8::from_str_radix(&r[i..i+2],16).map_err(|_|"Invalid hex digit".to_owned())).collect::<Result<Vec<_>,_>>()?;
   let n=b[0] as usize;let a=u16::from_be_bytes([b[1],b[2]]) as u32;
   if b.len()!=n+5||b.iter().fold(0u8,|a,b|a.wrapping_add(*b))!=0{return Err("Readback HEX checksum/length failure.".into());}
   match b[3]{
    0 if n>0&&a+n as u32<=0x10000=>{for (i,v) in b[4..4+n].iter().enumerate(){let addr=base.checked_add(a+i as u32).ok_or("HEX address overflow")?;if bytes.insert(addr,*v).is_some(){return Err("Overlapping HEX records".into());}}},
    1 if n==0&&a==0=>eof=true,
    2 if n==2&&a==0=>base=(u16::from_be_bytes([b[4],b[5]]) as u32)<<4,
    4 if n==2&&a==0=>base=(u16::from_be_bytes([b[4],b[5]]) as u32)<<16,
    _=>return Err("Unsupported readback HEX record.".into()),
   }
  }
  if !eof||bytes.is_empty(){return Err("Missing EOF or readback data.".into());}
  Ok(Self{target:target.into(),raw:raw.into(),bytes})
 }
 pub fn word(&self,a:u32)->Option<u16>{let b=a.checked_mul(2)?;Some(u16::from_le_bytes([*self.bytes.get(&b)?,*self.bytes.get(&b.checked_add(1)?)?]))}
 pub fn save_new(&self,path:&Path)->Result<(),String>{
  let parent=path.parent().ok_or("Missing backup folder")?;
  let mut tmp=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;tmp.write_all(self.raw.as_bytes()).map_err(|e|e.to_string())?;
  tmp.persist_noclobber(path).map_err(|e|e.to_string())?;Ok(())
 }
}
#[derive(Clone,Debug,serde::Serialize,serde::Deserialize)]
pub struct History{pub mode:String,pub target:String,pub ok:bool,pub seconds:f64,pub epoch:u64,pub summary:String}
impl History{pub fn new(r:&crate::programmer::Report,target:&str)->Self{Self{mode:format!("{:?}",r.mode),target:target.into(),ok:r.ok,seconds:r.elapsed_ms as f64/1000.,epoch:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),summary:r.summary.chars().take(2048).collect()}}}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn parse_and_export(){assert!(Image::parse(":040000003412FF3F79\n:00000001FF\n","pic16f887").is_err());let s=":020000003412B8\n:00000001FF\n";let i=Image::parse(s,"pic16f887").unwrap();assert_eq!(i.word(0),Some(0x1234));assert_eq!(i.word(1),None);let t=tempfile::tempdir().unwrap();let p=t.path().join("read.hex");i.save_new(&p).unwrap();assert!(i.save_new(&p).is_err());assert_eq!(fs::read_to_string(p).unwrap(),s);assert!(Image::parse(":020000003412B8\n","pic16f887").is_err());assert!(Image::parse(&format!(":020000003412B8\n{s}"),"pic16f887").is_err());}
}
