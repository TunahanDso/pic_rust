use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path,PathBuf}};

#[derive(Serialize,Deserialize)]
pub struct Draft {pub name:String,pub text:String}

/// Each process owns one directory and keeps its lock until exit. A crash
/// releases the OS lock, leaving its last complete snapshot recoverable.
pub struct Recovery {dir:PathBuf,_lock:fs::File}
impl Recovery {
 pub fn open()->io::Result<Self>{
    let root=std::env::var_os("LOCALAPPDATA").or_else(||std::env::var_os("XDG_STATE_HOME"))
        .map(PathBuf::from).or_else(||std::env::var_os("HOME").map(|v|PathBuf::from(v).join(".local/state")))
        .ok_or_else(||io::Error::other("Missing local state directory"))?.join("Tunix/RSCode/recovery");
    fs::create_dir_all(&root)?;
    let dir=tempfile::Builder::new().prefix("session-").tempdir_in(root)?;
    let lock=fs::File::create(dir.path().join("lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    Ok(Self{dir:dir.keep(),_lock:lock})
 }
 pub fn write(&self,docs:&[super::Doc],discard:bool)->io::Result<()>{
    let dest=self.dir.join("drafts.json");
    let drafts:Vec<_>=docs.iter().filter(|d|!discard && d.dirty()).map(|d|Draft{name:d.name(),text:d.text.clone()}).collect();
    if drafts.is_empty(){return match fs::remove_file(dest){Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(()),r=>r};}
    let mut f=tempfile::NamedTempFile::new_in(&self.dir)?;
    serde_json::to_writer(f.as_file_mut(),&drafts)?;f.as_file().sync_all()?;f.persist(dest)?;Ok(())
 }
 pub fn available(&self)->Vec<PathBuf>{
    let mut result=Vec::new();
    if let Ok(entries)=fs::read_dir(self.dir.parent().unwrap()){
        for e in entries.flatten(){let p=e.path();if p!=self.dir && p.join("drafts.json").is_file() && Self::claim(&p).is_ok(){result.push(p);}}
    }
    result.sort();result
 }
 pub fn claim(dir:&Path)->io::Result<fs::File>{let lock=fs::OpenOptions::new().read(true).write(true).open(dir.join("lock"))?;lock.try_lock().map_err(io::Error::other)?;Ok(lock)}
}
impl Drop for Recovery{
 fn drop(&mut self){if !self.dir.join("drafts.json").exists(){let _=self._lock.unlock();let _=fs::remove_file(self.dir.join("lock"));let _=fs::remove_dir(&self.dir);}}
}
