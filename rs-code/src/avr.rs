//! Arduino AVR toolchain adapter; separate from RustPIC.
use std::{path::{Path,PathBuf},fs,process::Command,sync::mpsc::{self,Receiver}};
pub const UNO:&str="arduino-uno-r3";
pub const NANO:&str="arduino-nano-classic";
pub const BOARDS:&[(&str,&str)]=&[(UNO,"Arduino Uno R3"),(NANO,"Arduino Nano Classic")];
pub fn is_avr(id:&str)->bool{BOARDS.iter().any(|b|b.0==id)}
pub fn label(id:&str)->String{BOARDS.iter().find(|b|b.0==id).map(|b|b.1.to_owned()).unwrap_or_else(||id.to_uppercase())}
pub fn clock(id:&str)->u32{if is_avr(id){16_000_000}else{rustpic::CLOCK_HZ}}
pub const BLINK:&str=include_str!("../templates/avr-blink.rs");
pub fn scaffold(root:&Path,name:&str)->Result<(),String>{
 let pkg=format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[profile.release]\npanic = \"abort\"\nopt-level = \"s\"\nlto = true\n");
 fs::write(root.join("Cargo.toml"),pkg).map_err(|e|e.to_string())?;
 fs::create_dir(root.join(".cargo")).map_err(|e|e.to_string())?;
 fs::write(root.join(".cargo/config.toml"),"[build]\ntarget = \"avr-none\"\nrustflags = [\"-C\", \"target-cpu=atmega328p\"]\n\n[unstable]\nbuild-std = [\"core\"]\n").map_err(|e|e.to_string())?;
 fs::write(root.join(".gitignore"),"/target/\n/build/\n").map_err(|e|e.to_string())?;Ok(())
}
pub struct Job{rx:Receiver<Result<PathBuf,String>>}
impl Job{pub fn poll(&self)->Option<Result<PathBuf,String>>{match self.rx.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Empty)=>None,Err(_)=>Some(Err("AVR worker disconnected".into()))}}}
fn run(cmd:&mut Command)->Result<String,String>{
 let o=cmd.output().map_err(|e|format!("Tool launch failed: {e}"))?;
 let log=format!("{}\n{}",String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr));
 if !o.status.success(){return Err(log.chars().take(60000).collect());}Ok(log)
}
pub fn build(p:crate::project::Project)->Job{
 let (tx,rx)=mpsc::channel();std::thread::spawn(move||{
 let result=(||{
  let root=p.root();let out=p.output()?;
  let target=root.join("target");
  run(Command::new("cargo").current_dir(root).args(["+nightly","build","--release","--target","avr-none","-Z","build-std=core","--bin",&p.manifest.name,"--target-dir"]).arg(&target).env("CARGO_TARGET_AVR_NONE_RUSTFLAGS","-C target-cpu=atmega328p"))?;
  let elf=target.join("avr-none/release").join(format!("{}.elf",p.manifest.name));
  if !elf.is_file(){return Err(format!("Expected ELF missing: {}",elf.display()));}
  // Convert to a separate temporary path, then publish only a successful result.
  let tmp=out.with_extension("hex.rs-code-tmp");
  if tmp.exists(){return Err("Temporary HEX exists; remove it after checking".into());}
  let result=run(Command::new("avr-objcopy").args(["-O","ihex","-R",".eeprom"]).arg(&elf).arg(&tmp));
  if let Err(e)=result{let _=fs::remove_file(&tmp);return Err(e);}
  let hex=fs::read_to_string(&tmp).map_err(|e|e.to_string())?;
  if !hex.lines().any(|l|l==":00000001FF"){let _=fs::remove_file(&tmp);return Err("Invalid Intel HEX output".into());}
  fs::copy(&tmp,&out).map_err(|e|e.to_string())?;let _=fs::remove_file(tmp);Ok(out)
 })();let _=tx.send(result);
 });Job{rx}
}
pub fn upload_args(board:&str,port:&str,hex:&Path,old_bootloader:bool)->Result<Vec<String>,String>{
 if !is_avr(board)||port.trim().is_empty()||port.starts_with('-')||port.contains('\0')||!hex.is_file(){return Err("Select board, serial port and existing HEX".into());}
 let baud=if board==NANO&&old_bootloader{"57600"}else{"115200"};
 Ok(vec!["-p".into(),"m328p".into(),"-c".into(),"arduino".into(),"-P".into(),port.into(),"-b".into(),baud.into(),"-D".into(),"-U".into(),format!("flash:w:{}:i",hex.display())])
}
#[cfg(test)]mod tests{use super::*;#[test]fn create_avr(){let t=tempfile::tempdir().unwrap();let p=crate::project::Project::create_target(t.path(),"blink",BLINK,UNO).unwrap();assert_eq!(p.manifest.clock_hz,16_000_000);assert!(p.root().join("Cargo.toml").is_file());assert!(crate::project::Project::open(&p.path).is_ok());}#[test]fn port_args(){let t=tempfile::tempdir().unwrap();let p=t.path().join("a.hex");fs::write(&p,":00000001FF").unwrap();assert!(upload_args(NANO,"COM3",&p,true).unwrap().contains(&"57600".into()));}}
