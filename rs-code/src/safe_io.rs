//! Bounded regular-file IO and staged replacement. Not a hostile-filesystem sandbox.
use std::{fs,io::{self,Read,Write},path::Path};
pub const SOURCE_LIMIT:usize=1_000_000;
pub const MANIFEST_LIMIT:usize=256*1024;
fn invalid(message:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,message)}
fn regular(path:&Path)->io::Result<Option<fs::Metadata>>{
    match fs::symlink_metadata(path){
        Ok(m) if m.file_type().is_file()=>Ok(Some(m)),
        Ok(_)=>Err(invalid("Expected a regular file; symbolic links and directories are rejected")),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(None),
        Err(e)=>Err(e),
    }
}
pub fn read_bytes(path:&Path,limit:usize)->io::Result<Vec<u8>>{
    let meta=regular(path)?.ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"File no longer exists"))?;
    if meta.len()>limit as u64{return Err(invalid("File exceeds size limit"));}
    let file=fs::File::open(path)?;
    if !file.metadata()?.is_file(){return Err(invalid("Expected regular file"));}
    let mut bytes=Vec::new();
    file.take(limit as u64+1).read_to_end(&mut bytes)?;
    if bytes.len()>limit{return Err(invalid("File exceeds size limit"));}
    Ok(bytes)
}
pub fn read_text(path:&Path,limit:usize)->io::Result<String>{
    String::from_utf8(read_bytes(path,limit)?).map_err(|_|invalid("File is not valid UTF-8"))
}
/// Stage in the destination directory, sync contents, then replace. A new destination
/// uses no-clobber persist. When expected is supplied, compare before AND after staging.
/// Concurrent external writes in the final check/rename window are not excluded.
pub fn write(path:&Path,data:&[u8],expected:Option<&[u8]>,limit:usize)->io::Result<()>{
    if data.len()>limit{return Err(invalid("New content exceeds size limit"));}
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));
    let before=regular(path)?;
    let check=||->io::Result<()>{
        if let Some(expected)=expected{
            let same=read_bytes(path,limit).map(|bytes|bytes==expected).unwrap_or(false);
            if !same{return Err(io::Error::other("File changed on disk or is unreadable; preserve editor text with Save As to a different file"));}
        }
        Ok(())
    };
    check()?;
    let mut temp=tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(data)?;
    if let Some(meta)=&before{temp.as_file().set_permissions(meta.permissions())?;}
    temp.as_file().sync_all()?;
    check()?;
    match before{
        Some(_)=>{
            if regular(path)?.is_none(){return Err(io::Error::other("Destination disappeared during save"));}
            temp.persist(path).map_err(|e|e.error)?;
        }
        None=>{temp.persist_noclobber(path).map_err(|e|e.error)?;}
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn replace_and_create(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a.rs");
        write(&p,b"old",None,100).unwrap();write(&p,b"new",Some(b"old"),100).unwrap();
        assert_eq!(read_text(&p,100).unwrap(),"new");}
    #[test]fn conflict_preserves_external_bytes(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a.rs");
        fs::write(&p,b"external").unwrap();assert!(write(&p,b"editor",Some(b"old"),100).is_err());
        assert_eq!(fs::read(&p).unwrap(),b"external");}
    #[test]fn deleted_file_is_not_recreated_on_normal_save(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a.rs");
        assert!(write(&p,b"editor",Some(b"old"),100).is_err());assert!(!p.exists());}
    #[test]fn bounds_and_utf8(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a.rs");
        fs::write(&p,b"old").unwrap();assert!(write(&p,b"oversize",None,3).is_err());assert_eq!(fs::read(&p).unwrap(),b"old");
        assert!(read_text(&p,2).is_err());fs::write(&p,[0xff]).unwrap();assert!(read_text(&p,3).is_err());}
    #[test]fn directory_rejected(){let t=tempfile::tempdir().unwrap();assert!(write(t.path(),b"x",None,100).is_err());}
    #[cfg(unix)]
    #[test]fn symlink_target_not_overwritten(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a");let q=t.path().join("b");
        fs::write(&p,b"original").unwrap();std::os::unix::fs::symlink(&p,&q).unwrap();
        assert!(write(&q,b"x",None,100).is_err());assert!(read_bytes(&q,100).is_err());assert_eq!(fs::read(&p).unwrap(),b"original");}
}
