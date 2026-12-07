use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path,PathBuf}};
const MAX_DRAFTS:usize=128;
const MAX_SNAPSHOT:usize=32*1024*1024;
const MAX_NAME:usize=512;

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {pub name:String,pub text:String}
fn invalid(message:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,message)}
fn validate(drafts:&[Draft])->io::Result<()>{
    if drafts.len()>MAX_DRAFTS{return Err(invalid("Too many recovery drafts"));}
    let mut total=0usize;
    for d in drafts{
        if d.name.is_empty()||d.name.len()>MAX_NAME||d.name.chars().any(char::is_control)||d.text.len()>crate::safe_io::SOURCE_LIMIT{
            return Err(invalid("Invalid recovery draft name or source size"));
        }
        total=total.checked_add(d.text.len()).ok_or_else(||invalid("Recovery size overflow"))?;
        if total>MAX_SNAPSHOT{return Err(invalid("Recovery source data exceeds limit"));}
    }
    Ok(())
}
fn encode(drafts:&[Draft])->io::Result<Vec<u8>>{
    validate(drafts)?;
    let mut bytes=Vec::new();
    // Bound serialized size including JSON escaping, before touching the last good snapshot.
    struct Bounded<'a>(&'a mut Vec<u8>);
    impl io::Write for Bounded<'_>{
        fn write(&mut self,b:&[u8])->io::Result<usize>{
            if b.len()>MAX_SNAPSHOT-self.0.len(){return Err(invalid("Serialized recovery snapshot exceeds limit"));}
            self.0.extend_from_slice(b);Ok(b.len())
        }
        fn flush(&mut self)->io::Result<()>{Ok(())}
    }
    serde_json::to_writer(Bounded(&mut bytes),drafts)?;Ok(bytes)
}
fn decode(path:&Path)->io::Result<Vec<Draft>>{
    let bytes=crate::safe_io::read_bytes(path,MAX_SNAPSHOT)?;
    let drafts:Vec<Draft>=serde_json::from_slice(&bytes)?;validate(&drafts)?;Ok(drafts)
}
fn collect(docs:&[super::Doc])->io::Result<Vec<Draft>>{
    let dirty=docs.iter().filter(|d|d.dirty());
    let mut drafts=Vec::new();let mut total=0usize;
    for d in dirty{
        if drafts.len()>=MAX_DRAFTS||d.text.len()>crate::safe_io::SOURCE_LIMIT{return Err(invalid("Recovery draft count or source limit exceeded"));}
        total+=d.text.len();if total>MAX_SNAPSHOT{return Err(invalid("Recovery source data exceeds limit"));}
        drafts.push(Draft{name:d.name(),text:d.text.clone()});
    }
    Ok(drafts)
}
/// Each process owns one directory and keeps its lock until exit.
pub struct Recovery {dir:PathBuf,_lock:fs::File}
impl Recovery {
 pub fn open()->io::Result<Self>{
    let root=std::env::var_os("LOCALAPPDATA").or_else(||std::env::var_os("XDG_STATE_HOME"))
        .map(PathBuf::from).or_else(||std::env::var_os("HOME").map(|v|PathBuf::from(v).join(".local/state")))
        .ok_or_else(||io::Error::other("Missing local state directory"))?.join("Tunix/RSCode/recovery");
    Self::open_in(&root)
 }
 fn open_in(root:&Path)->io::Result<Self>{
    fs::create_dir_all(root)?;
    let dir=tempfile::Builder::new().prefix("session-").tempdir_in(root)?;
    let lock=fs::File::create(dir.path().join("lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    Ok(Self{dir:dir.keep(),_lock:lock})
 }
 fn write_drafts(&self,drafts:&[Draft])->io::Result<()>{
    let dest=self.dir.join("drafts.json");
    if drafts.is_empty(){return match fs::remove_file(dest){Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(()),r=>r};}
    let bytes=encode(drafts)?;
    crate::safe_io::write(&dest,&bytes,None,MAX_SNAPSHOT)
 }
 pub fn write(&self,docs:&[super::Doc],discard:bool)->io::Result<()>{
    if discard{return self.write_drafts(&[]);}
    self.write_drafts(&collect(docs)?)
 }
 pub fn available(&self)->Vec<PathBuf>{
    let mut result=Vec::new();
    if let Ok(entries)=fs::read_dir(self.dir.parent().unwrap()){
        for e in entries.flatten().take(2048){
            let p=e.path();if p!=self.dir && Self::is_session(&p) && p.join("drafts.json").is_file() && Self::claim(&p).is_ok(){result.push(p);}
        }
    }
    result.sort();result
 }
 fn is_session(dir:&Path)->bool{
    dir.file_name().is_some_and(|n|n.to_string_lossy().starts_with("session-"))&&
        fs::symlink_metadata(dir).is_ok_and(|m|m.file_type().is_dir())
 }
 fn claim(dir:&Path)->io::Result<fs::File>{
    if !Self::is_session(dir)||!fs::symlink_metadata(dir.join("lock"))?.file_type().is_file(){return Err(invalid("Invalid recovery session"));}
    let lock=fs::OpenOptions::new().read(true).write(true).open(dir.join("lock"))?;lock.try_lock().map_err(io::Error::other)?;Ok(lock)
 }
 /// Validate all recovered documents and commit a combined snapshot before returning
 /// any editor text. Keep the original if staging fails. Delete only after staging;
 /// if cleanup fails return the drafts plus a warning, not a misleading failure.
 pub fn restore(&self,dir:&Path,docs:&[super::Doc])->io::Result<(Vec<Draft>,bool)>{
    if dir==self.dir || dir.parent()!=self.dir.parent(){return Err(invalid("Recovery session is outside this state root"));}
    let _lock=Self::claim(dir)?;
    let snapshot=dir.join("drafts.json");
    let drafts=decode(&snapshot)?;
    if drafts.is_empty(){return Err(invalid("Empty recovery session"));}
    let mut combined=collect(docs)?;
    if combined.len()+drafts.len()>MAX_DRAFTS{return Err(invalid("Combined recovery exceeds draft count"));}
    // Copy only after validating the total unescaped size.
    let total=combined.iter().chain(&drafts).map(|d|d.text.len()).sum::<usize>();
    if total>MAX_SNAPSHOT{return Err(invalid("Combined recovery exceeds source limit"));}
    combined.extend(drafts.iter().map(|d|Draft{name:d.name.clone(),text:d.text.clone()}));
    self.write_drafts(&combined)?;
    let removed=fs::remove_file(snapshot).is_ok();
    Ok((drafts,removed))
 }
}
impl Drop for Recovery{
 fn drop(&mut self){if !self.dir.join("drafts.json").exists(){let _=self._lock.unlock();let _=fs::remove_file(self.dir.join("lock"));let _=fs::remove_dir(&self.dir);}}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn draft(text:&str)->Draft{Draft{name:"test.rs".into(),text:text.into()}}
 #[test]fn roundtrip_and_bad_json(){let t=tempfile::tempdir().unwrap();let p=t.path().join("drafts.json");
    fs::write(&p,encode(&[draft("hello")]).unwrap()).unwrap();assert_eq!(decode(&p).unwrap()[0].text,"hello");
    fs::write(&p,b"[{").unwrap();assert!(decode(&p).is_err());}
 #[test]fn failed_write_preserves_snapshot(){let t=tempfile::tempdir().unwrap();let r=Recovery::open_in(t.path()).unwrap();
    r.write_drafts(&[draft("good")]).unwrap();assert!(r.write_drafts(&[draft(&"x".repeat(crate::safe_io::SOURCE_LIMIT+1))]).is_err());
    assert_eq!(decode(&r.dir.join("drafts.json")).unwrap()[0].text,"good");}
 #[test]fn live_session_cannot_be_restored(){let t=tempfile::tempdir().unwrap();let old=Recovery::open_in(t.path()).unwrap();let new=Recovery::open_in(t.path()).unwrap();
    old.write_drafts(&[draft("old")]).unwrap();assert!(new.restore(&old.dir,&[]).is_err());assert!(!new.available().contains(&old.dir));}
 #[test]fn restore_stages_before_removing_old(){let t=tempfile::tempdir().unwrap();let old=Recovery::open_in(t.path()).unwrap();old.write_drafts(&[draft("old")]).unwrap();let p=old.dir.clone();drop(old);
    let new=Recovery::open_in(t.path()).unwrap();let (drafts,removed)=new.restore(&p,&[]).unwrap();assert!(removed);assert_eq!(drafts[0].text,"old");assert!(!p.join("drafts.json").exists());
    assert_eq!(decode(&new.dir.join("drafts.json")).unwrap()[0].text,"old");}
 #[test]fn corrupt_original_kept(){let t=tempfile::tempdir().unwrap();let old=Recovery::open_in(t.path()).unwrap();let p=old.dir.clone();fs::write(p.join("drafts.json"),b"bad").unwrap();drop(old);
    let new=Recovery::open_in(t.path()).unwrap();assert!(new.restore(&p,&[]).is_err());assert_eq!(fs::read(p.join("drafts.json")).unwrap(),b"bad");}
 #[test]fn recovered_empty_source_remains_dirty_and_snapshotted(){
    let d=super::super::Doc{id:1,path:None,text:String::new(),saved:String::new(),recovered:true};
    assert!(d.dirty());let drafts=collect(&[d]).unwrap();assert_eq!(drafts.len(),1);assert!(drafts[0].text.is_empty());
 }
 #[test]fn bounds_and_unknown_fields(){assert!(encode(&(0..129).map(|_|draft("x")).collect::<Vec<_>>()).is_err());
    let t=tempfile::tempdir().unwrap();let p=t.path().join("drafts.json");fs::write(&p,br#"[{"name":"x","text":"x","path":"evil"}]"#).unwrap();assert!(decode(&p).is_err());}
}
