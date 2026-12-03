use serde::Deserialize;
use std::sync::mpsc::{self,Receiver};
#[derive(Deserialize)]
struct Release {tag_name:String,html_url:String,draft:bool,prerelease:bool}
#[derive(Clone,Debug)]
pub struct Info{pub version:String,pub url:String,pub available:bool}
pub fn newer(current:&str,tag:&str)->bool{
 let a=semver::Version::parse(current);let b=semver::Version::parse(tag.trim_start_matches("rs-code-v").trim_start_matches('v'));
 matches!((a,b),(Ok(a),Ok(b)) if b>a)
}
pub fn check(preview:bool)->Receiver<Result<Option<Info>,String>>{
 let (tx,rx)=mpsc::channel();
 std::thread::spawn(move||{
 let result=(||{
 let agent=ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(15)).build();
 let releases:Vec<Release>=agent.get("https://api.github.com/repos/TunahanDso/pic_rust/releases?per_page=30").set("User-Agent","Tunix-RS-Code").set("Accept","application/vnd.github+json").call().map_err(|e|e.to_string())?.into_json().map_err(|e|e.to_string())?;
 let best=releases.into_iter().filter(|r|!r.draft&&(preview||!r.prerelease)&&r.tag_name.starts_with("rs-code-v")&&r.html_url.starts_with("https://github.com/TunahanDso/pic_rust/releases/tag/")).filter_map(|r|semver::Version::parse(r.tag_name.trim_start_matches("rs-code-v")).ok().map(|v|(v,r))).max_by(|a,b|a.0.cmp(&b.0));
 Ok(best.map(|(v,r)|Info{available:newer(crate::project::IDE_VERSION,&r.tag_name),version:v.to_string(),url:r.html_url}))
 })();let _=tx.send(result);
 });rx
}
#[cfg(test)]mod tests{use super::*;#[test]fn ordering(){assert!(newer("3.0.0-rc.1","rs-code-v3.0.0"));assert!(!newer("3.0.0","rs-code-v3.0.0-rc.2"));assert!(!newer("3.0.0","garbage"));}}

#[cfg(windows)]
pub fn previous_installation() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("Tunix").join("RSCode").canonicalize().ok()?;
    let current = std::env::current_exe().ok()?.canonicalize().ok()?;
    let directory = current.parent()?;
    if directory.parent()? != root { return None; }
    let current_id: u64 = directory.file_name()?.to_str()?.parse().ok()?;
    root.read_dir().ok()?.filter_map(Result::ok).filter_map(|entry| {
        let id: u64 = entry.file_name().to_str()?.parse().ok()?;
        let binary = entry.path().join("RSCode.exe");
        (id < current_id && entry.file_type().ok()?.is_dir() && binary.is_file()).then_some((id, binary))
    }).max_by_key(|item| item.0).map(|item| item.1)
}
