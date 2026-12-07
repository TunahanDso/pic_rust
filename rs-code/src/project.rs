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
        let manifest: Manifest = serde_json::from_str(&io(crate::safe_io::read_text(&path,crate::safe_io::MANIFEST_LIMIT))?).map_err(|e| e.to_string())?;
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
        io(crate::safe_io::write(&self.path,(json+"\n").as_bytes(),None,crate::safe_io::MANIFEST_LIMIT))
    }
    pub fn create(parent: &Path, name: &str, source: &str) -> R<Self> { Self::create_target(parent,name,source,rustpic::TARGET) }
    /// Files created immediately; the HEX is intentionally not fabricated before F5.
    pub fn scaffold_layout(target:&str,name:&str)->Vec<String>{
        let mut files=vec![format!("{name}.trs"),"src/main.rs".into(),"build/".into(),"docs/README.md".into(),"hardware/README.md".into(),"proteus/README.md".into(),"README.md".into(),".gitignore".into()];
        if crate::avr::is_avr(target){files.extend(["Cargo.toml".into(),".cargo/config.toml".into()]);}
        files
    }
    pub fn create_target(parent: &Path, name: &str, source: &str,target:&str) -> R<Self> {
        let mut manifest = Manifest::new(name);manifest.target=target.into();manifest.clock_hz=crate::avr::clock(target);
        manifest.validate()?;
        let root = io(parent.canonicalize())?.join(name);
        // Never overwrite an existing project directory.
        if let Err(e)=fs::create_dir(&root){
            return Err(if e.kind()==std::io::ErrorKind::AlreadyExists{format!("Project folder already exists: {}",root.display())}else{format!("Cannot create project folder: {e}")});
        }
        let result:R<Self> = (|| {
            for dir in ["src","build","docs","hardware","proteus"]{io(fs::create_dir(root.join(dir)))?;}
            io(fs::write(root.join("src/main.rs"),source))?;
            let is_avr=crate::avr::is_avr(target);
            if is_avr{crate::avr::scaffold(&root,name)?;}
            else{io(fs::write(root.join(".gitignore"),"/build/\n/target/\n"))?;}
            let toolchain=if is_avr{"Rust Cargo / AVR (nightly + AVR tools)"}else{"Native RustPIC (limited Rust dialect; no Cargo.toml required)"};
            io(fs::write(root.join("README.md"),format!("# {name}\n\nTunix RS Code project / Tunix RS Code projesi\n\n- Target / Hedef: {target}\n- Clock / Saat: {} Hz\n- Toolchain / Araç zinciri: {toolchain}\n- Manifest: {name}.trs\n- Entry / Giriş: src/main.rs\n- Build / Derleme: F5 in RS Code\n- Output / Çıktı: {} (created after successful build / başarılı derleme sonrası oluşur)\n\nOpen the .trs file in RS Code. Save your source, build with F5, inspect the output and verify the physical target before programming.\n\n.trs dosyasını RS Code ile aç. Kaynağı kaydet, F5 ile derle ve fiziksel hedefi doğrulamadan programlama yapma.\n\n## Folders / Klasörler\n- src/: source / kaynak\n- build/: generated HEX / üretilen HEX\n- docs/: notes / notlar\n- hardware/: schematic and references / şema ve referanslar\n",manifest.clock_hz,manifest.output)))?;
            io(fs::write(root.join("docs/README.md"),"# Project notes / Proje notları\n\nRecord requirements, wiring decisions, test results and known limitations here.\n\nGereksinimleri, bağlantıları, test sonuçlarını ve kısıtları burada kaydet.\n"))?;
            io(fs::write(root.join("hardware/README.md"),"# Hardware / Donanım\n\nStore circuit references here. No physical schematic has been assumed. For supported PIC projects, save a real design using RS Code Hardware Designer to create schematic.json when ready.\n\nDevre referanslarını burada sakla. Fiziksel şema varsayılmadı. Desteklenen PIC projelerinde şema hazır olduğunda RS Code Donanım Tasarımcısı ile kaydet.\n"))?;
            io(fs::write(root.join("proteus/README.md"),"# Proteus\n\nStore exported netlists and project references here. RS Code Proteus Bridge can save local link metadata as link.json. No native schematic is generated automatically.\n\nDışa aktarılan netlist ve proje referanslarını burada sakla. Proteus Köprüsü yerel bağlantı bilgilerini link.json olarak kaydedebilir. Otomatik yerel şema oluşturulmaz.\n"))?;
            let p = Self {path: root.join(format!("{name}.trs")),manifest};
            p.save()?;
            // Validate through the same loader used when reopening projects.
            Self::open(&p.path)
        })();
        // Preserve any partial files on I/O failure, never delete user data.
        result.map_err(|e|format!("Project creation incomplete at {}: {e}. Inspect the folder before retrying.",root.display()))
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
        for item in Project::scaffold_layout(&p.manifest.target,"demo"){assert!(p.root().join(item).exists());}
        assert!(!p.root().join("Cargo.toml").exists());
        assert!(!p.root().join("build/demo.hex").exists());
        assert!(!p.root().join("hardware/schematic.json").exists());
    }
    #[test] fn avr_scaffold_and_existing_directory(){
        let t=tempfile::tempdir().unwrap();
        let p=Project::create_target(t.path(),"uno",crate::avr::BLINK,crate::avr::UNO).unwrap();
        for item in Project::scaffold_layout(&p.manifest.target,"uno"){assert!(p.root().join(item).exists());}
        assert_eq!(p.manifest.clock_hz,16_000_000);
        assert!(!p.root().join("build/uno.hex").exists());
        let old=t.path().join("occupied");fs::create_dir(&old).unwrap();fs::write(old.join("keep.txt"),"keep").unwrap();
        assert!(Project::create(t.path(),"occupied","fn main(){}").is_err());
        assert_eq!(fs::read_to_string(old.join("keep.txt")).unwrap(),"keep");
        assert!(!old.join("src").exists());
        assert!(Project::create(t.path(),"../escape","fn main(){}").is_err());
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
