//! Project-local Proteus link metadata; no credentials, executable authorization, or project mutations.
use crate::project::Project;
use serde::{Deserialize,Serialize};
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
const LIMIT:u64=32*1024;
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link{pub schema_version:u32,pub native:Option<PathBuf>,pub netlist:Option<PathBuf>,pub reference:String}
impl Link{
 fn validate(&self)->Result<(),String>{
 if self.schema_version!=1||self.reference.trim().is_empty()||self.reference.len()>64||self.reference.chars().any(char::is_control){return Err("Invalid Proteus link metadata".into());}
 for (path,exts) in [(self.native.as_ref(),&["pdsprj","dsn"][..]),(self.netlist.as_ref(),&["sdf","net","asc","txt"][..])]{if let Some(p)=path{if !p.is_absolute()||p.to_string_lossy().len()>4096||!p.extension().is_some_and(|e|exts.iter().any(|x|e.to_string_lossy().eq_ignore_ascii_case(x))){return Err("Invalid external Proteus link path".into());}}}Ok(())
 }
}
fn path(p:&Project,create:bool)->Result<PathBuf,String>{
 let dir=p.root().join("proteus");match fs::symlink_metadata(&dir){Ok(_)=>{},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{if !create{return Ok(dir.join("link.json"));}fs::create_dir(&dir).map_err(|e|e.to_string())?;},Err(e)=>return Err(e.to_string())}
 let md=fs::symlink_metadata(&dir).map_err(|e|e.to_string())?;if !md.is_dir()||md.file_type().is_symlink()||dir.canonicalize().map_err(|e|e.to_string())?.parent()!=Some(p.root()){return Err("Invalid project-local Proteus directory".into());}Ok(dir.join("link.json"))
}
fn read_file(p:&Path)->Result<Link,String>{
 let md=fs::symlink_metadata(p).map_err(|e|e.to_string())?;if !md.is_file()||md.file_type().is_symlink()||md.len()>LIMIT{return Err("Invalid Proteus link file".into());}
 let mut b=Vec::new();fs::File::open(p).map_err(|e|e.to_string())?.take(LIMIT+1).read_to_end(&mut b).map_err(|e|e.to_string())?;if b.len() as u64>LIMIT{return Err("Proteus link too large".into());}
 let l:Link=serde_json::from_slice(&b).map_err(|e|e.to_string())?;l.validate()?;Ok(l)
}
pub fn load(p:&Project)->Result<Option<Link>,String>{let path=path(p,false)?;match fs::symlink_metadata(&path){Err(e)if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),Err(e)=>Err(e.to_string()),Ok(_)=>read_file(&path).map(Some)}}
pub fn save(p:&Project,l:&Link)->Result<(),String>{l.validate()?;let path=path(p,true)?;if fs::symlink_metadata(&path).is_ok(){read_file(&path)?;}let b=serde_json::to_vec_pretty(l).map_err(|e|e.to_string())?;if b.len() as u64>LIMIT{return Err("Proteus link too large".into());}let mut tmp=tempfile::NamedTempFile::new_in(path.parent().unwrap()).map_err(|e|e.to_string())?;tmp.write_all(&b).map_err(|e|e.to_string())?;tmp.as_file().sync_all().map_err(|e|e.to_string())?;tmp.persist(path).map_err(|e|e.to_string())?;Ok(())}
#[cfg(test)]mod tests{use super::*;#[test]fn roundtrip(){let t=tempfile::tempdir().unwrap();let p=Project::create(t.path(),"test","fn main(){loop{}}").unwrap();assert!(load(&p).unwrap().is_none());let l=Link{schema_version:1,native:Some(t.path().join("test.pdsprj")),netlist:None,reference:"U1".into()};save(&p,&l).unwrap();assert_eq!(load(&p).unwrap().unwrap().native,l.native);let bad=Link{native:Some(PathBuf::from("../other.pdsprj")),..l};assert!(save(&p,&bad).is_err());}}
