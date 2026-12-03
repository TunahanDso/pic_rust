use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf, Component}};

pub type R<T> = Result<T, String>;
pub const SCHEMA: u32 = 1;
pub const IDE_VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub target: String,
    pub clock_hz: u32,
    pub entry: String,
    pub output: String,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub sources:Vec<String>,
}
#[derive(Clone)]
pub struct Project {
    pub path: PathBuf,
    pub manifest: Manifest,
}
pub fn io<T>(r: std::io::Result<T>) -> R<T> { r.map_err(|e| e.to_string()) }
pub fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 &&
        s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') &&
        !["CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"].contains(&s.to_ascii_uppercase().as_str())
}
pub fn version_valid(s: &str) -> bool {
    let mut p = s.split('.');
    (0..3).all(|_| p.next().map(|v| !v.is_empty() && (v == "0" || !v.starts_with('0')) && v.bytes().all(|b| b.is_ascii_digit()) && v.parse::<u32>().is_ok()).unwrap_or(false)) && p.next().is_none()
}
fn relative(s: &str, ext: &str) -> bool {
    let p = Path::new(s);
    !s.is_empty() && !s.contains('\\') && !s.contains(':') &&
        s.split('/').all(|part| !part.is_empty() && part != "." && part != "..") &&
        p.components().all(|c| matches!(c, Component::Normal(_))) &&
        p.extension().and_then(|x| x.to_str()) == Some(ext)
}
impl Manifest {
    pub fn new(name: &str) -> Self {
        Self { schema_version: SCHEMA, name: name.into(), version: "0.1.0".into(), target: rustpic::TARGET.into(), clock_hz: rustpic::CLOCK_HZ, entry: "src/main.rs".into(), output: format!("build/{name}.hex"), sources:Vec::new() }
    }
    pub fn validate(&self) -> R<()> {
        if self.schema_version != SCHEMA { return Err(format!("Unsupported .trs schema {}", self.schema_version)); }
        if !valid_name(&self.name) { return Err("Project name: use 1–64 ASCII letters, digits, - or _; avoid reserved Windows names".into()); }
        if !version_valid(&self.version) { return Err("Version must be MAJOR.MINOR.PATCH (e.g. 0.1.0)".into()); }
        if (rustpic::device_info(&self.target).is_none()&&!crate::avr::is_avr(&self.target)) || self.clock_hz != crate::avr::clock(&self.target) { return Err("Unsupported target or clock".into()); }
        if crate::avr::is_avr(&self.target) && (self.entry!="src/main.rs"||!self.sources.is_empty()) {return Err("AVR Cargo projects use src/main.rs and Rust modules, not TRS extra sources".into());}
        if !relative(&self.entry,"rs") || !relative(&self.output,"hex") { return Err("Entry/output must be relative .rs/.hex paths without traversal; use / separators".into()); }
        if self.sources.len()>64{return Err("At most 64 extra source files".into());}
        let mut seen=std::collections::BTreeSet::new();seen.insert(&self.entry);
        for s in &self.sources{if !relative(s,"rs")||!seen.insert(s){return Err("Invalid or duplicate source path".into());}}
        Ok(())
    }
}
impl Project {
    pub fn root(&self) -> &Path { self.path.parent().expect("absolute manifest path") }
    pub fn entry(&self) -> R<PathBuf> {
        let p = io(self.root().join(&self.manifest.entry).canonicalize())?;
        if !p.starts_with(self.root()) || !p.is_file() { return Err("Entry must be a file inside the project".into()); }
        Ok(p)
    }
    pub fn compilation_files(&self)->R<Vec<PathBuf>>{
        let mut paths=vec![self.entry()?];for s in &self.manifest.sources{
            let p=io(self.root().join(s).canonicalize())?;
            if !p.starts_with(self.root())||!p.is_file()||paths.contains(&p){return Err("Invalid, duplicate or out-of-project source file".into());}
            paths.push(p);
        }Ok(paths)
    }
    pub fn output(&self) -> R<PathBuf> {
        let dest = self.root().join(&self.manifest.output);
        let parent = dest.parent().ok_or("Missing output parent")?;
        // Walk each parent before creating directories to avoid escaping via symlinks.
        let mut cur = self.root().to_path_buf();
        for c in parent.strip_prefix(self.root()).map_err(|e| e.to_string())?.components() {
            cur.push(c);
            if !cur.exists() { io(fs::create_dir(&cur))?; }
            let actual = io(cur.canonicalize())?;
            if !actual.starts_with(self.root()) || !actual.is_dir() { return Err("Output directory escapes project".into()); }
        }
        if dest.exists() && !io(dest.canonicalize())?.starts_with(self.root()) { return Err("Output file escapes project".into()); }
        Ok(dest)
    }
    pub fn open(path: &Path) -> R<Self> {
        let path = io(path.canonicalize())?;
        let manifest: Manifest = serde_json::from_str(&io(fs::read_to_string(&path))?).map_err(|e| e.to_string())?;
        manifest.validate()?;
        let p = Self {path,manifest};
        p.compilation_files()?;
        if crate::avr::is_avr(&p.manifest.target)&&!p.root().join("Cargo.toml").is_file(){return Err("AVR project missing Cargo.toml".into());}
        Ok(p)
    }
    pub fn save(&self) -> R<()> {
        self.manifest.validate()?;
        self.compilation_files()?;
        let json = serde_json::to_string_pretty(&self.manifest).map_err(|e| e.to_string())?;
        io(fs::write(&self.path, json + "\n"))
    }
    pub fn create(parent: &Path, name: &str, source: &str) -> R<Self> { Self::create_target(parent,name,source,rustpic::TARGET) }
    pub fn create_target(parent: &Path, name: &str, source: &str,target:&str) -> R<Self> {
        let mut manifest = Manifest::new(name);manifest.target=target.into();manifest.clock_hz=crate::avr::clock(target);
        manifest.validate()?;
        let root = io(parent.canonicalize())?.join(name);
        // Never overwrite an existing project directory.
        io(fs::create_dir(&root))?;
        let result = (|| {
            io(fs::create_dir(root.join("src")))?;
            io(fs::write(root.join("src/main.rs"),source))?;
            if crate::avr::is_avr(target){crate::avr::scaffold(&root,name)?;}
            let p = Self {path: root.join(format!("{name}.trs")),manifest};
            p.save()?;
            Ok(p)
        })();
        result
    }
    pub fn sources(&self) -> Vec<PathBuf> {
        fn visit(dir: &Path, out: &mut Vec<PathBuf>, depth: u8) {
            if depth > 8 || out.len() >= 500 { return; }
            if let Ok(entries)=fs::read_dir(dir) {
                for e in entries.flatten() {
                    if out.len() >= 500 {break;}
                    let p=e.path();
                    if let Ok(t)=e.file_type() {
                        if t.is_dir() && ![".git","target","build"].contains(&e.file_name().to_string_lossy().as_ref()) { visit(&p,out,depth+1); }
                        else if t.is_file() && p.extension().and_then(|s|s.to_str())==Some("rs") { out.push(p); }
                    }
                }
            }
        }
        let mut out=Vec::new(); visit(self.root(),&mut out,0); out.sort(); out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn schema_and_paths() {
        let mut m=Manifest::new("demo"); assert!(m.validate().is_ok());
        m.entry="../bad.rs".into();assert!(m.validate().is_err());
        m.entry="src/main.rs".into();m.target="pic18f4550".into();assert!(m.validate().is_err());
        m.target=rustpic::TARGET.into();m.version="1.02.0".into();assert!(m.validate().is_err());
        m.version="1.2.0".into();m.output="C:/bad.hex".into();assert!(m.validate().is_err());
        assert!(!valid_name("CON"));
    }
    #[test] fn manifest_roundtrip() {
        let m=Manifest::new("demo");
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(),m);
    }
    #[test] fn create_reopen_and_no_overwrite() {
        let temp=tempfile::tempdir().unwrap();
        let p=Project::create(temp.path(),"demo","fn main() {}").unwrap();
        assert_eq!(Project::open(&p.path).unwrap().manifest,p.manifest);
        assert!(Project::create(temp.path(),"demo","overwritten").is_err());
        assert_eq!(fs::read_to_string(p.entry().unwrap()).unwrap(),"fn main() {}");
        assert!(p.output().unwrap().ends_with("build/demo.hex"));
        assert_eq!(p.sources().len(),1);
    }
    #[test] fn project_to_hex(){
        let temp=tempfile::tempdir().unwrap();
        let p=Project::create(temp.path(),"blink",include_str!("../../examples/blink/main.rs")).unwrap();
        let source=fs::read_to_string(p.entry().unwrap()).unwrap();
        let b=rustpic::build(&source,&p.manifest.target,p.manifest.clock_hz).unwrap();
        let out=p.output().unwrap();fs::write(&out,&b.hex).unwrap();
        assert_eq!(fs::read_to_string(out).unwrap(),b.hex);
        assert!(b.words>0 && b.words<2048);
        assert!(b.hex.ends_with(":00000001FF\n"));
    }
}

#[cfg(test)]mod multifile_tests{use super::*;#[test]fn old_schema_and_multiple_files(){let t=tempfile::tempdir().unwrap();let mut p=Project::create(t.path(),"test","fn main(){helper();}").unwrap();fs::write(p.root().join("src/helper.rs"),"fn helper(){gpio_high();}").unwrap();p.manifest.sources.push("src/helper.rs".into());p.save().unwrap();let reopened=Project::open(&p.path).unwrap();let src=reopened.compilation_files().unwrap().iter().map(|p|fs::read_to_string(p).unwrap()).collect::<Vec<_>>().join("\n");assert!(rustpic::build(&src,rustpic::TARGET,rustpic::CLOCK_HZ).is_ok());}}
