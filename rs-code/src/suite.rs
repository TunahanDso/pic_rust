//! Explicitly invoked external integrations; no shell interpolation.
use std::{path::PathBuf,process::Command,sync::mpsc::{self,Receiver}};
pub struct Job {rx:Receiver<String>}
impl Job {
 pub fn poll(&self)->Option<String>{match self.rx.try_recv(){Ok(s)=>Some(s),Err(mpsc::TryRecvError::Empty)=>None,Err(_)=>Some("Worker disconnected".into())}}
}
pub fn start(exe:PathBuf,args:Vec<String>)->Job{
 let (tx,rx)=mpsc::channel();
 std::thread::spawn(move||{
  let result=Command::new(exe).args(args).output().map(|o|format!("Process exit: {} (inspect tool output; exit code alone is not hardware verification)\n{}\n{}",o.status,String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr))).unwrap_or_else(|e|format!("Launch failed: {e}"));
  let _=tx.send(result.chars().take(100_000).collect());
 });Job{rx}
}
pub fn programmer_args(target:&str,tool:&str,hex:&str,program:bool)->Result<Vec<String>,String>{
 let d=rustpic::device_info(target).ok_or("Unsupported target")?;
 if !["PK3","PK4","PK5"].contains(&tool){return Err("Unsupported programmer selection".into());}
 let p=std::path::Path::new(hex);if !p.is_file()||p.extension().and_then(|x|x.to_str())!=Some("hex"){return Err("Select an existing HEX file".into());}
 let p=p.canonicalize().map_err(|e|e.to_string())?;
 let mut args=vec![format!("-P{}",d.id.trim_start_matches("pic").to_uppercase()),format!("-TP{tool}"),format!("-F{}",p.display())];
 // IPECMD's -TPPK4 etc. Tool syntax varies by installed version; inspect -? first.
 // No tool-provided target power flag. Program may erase the device.
 if program{args.push("-M".into());}args.push("-Y".into());Ok(args)
}
pub fn catalog()->Vec<crate::intelligence::Extension>{
 use crate::intelligence::{Extension,Snippet};
 [
 ("tunix-gpio","GPIO Toolkit",vec![("rbout","write_reg(PORTB, 0);\nwrite_reg(TRISB, 254);","RB0 output"),("rdinput","write_reg(TRISD, 255);","PORTD inputs (40-pin)"),("rdbit","let pin: u8 = read_reg(PORTD) & 16;","RD4 sample (40-pin)")]),
 ("tunix-timer","Timer register toolkit",vec![("timer0","write_reg(TMR0, 0);","Clear TMR0 (device configuration separate)"),("timer1off","write_reg(T1CON, 0);","Stop Timer1")]),
 ("tunix-i2c","I2C / LCD toolkit",vec![("i2cinit","write_reg(SSPCON, 0);\nwrite_reg(PORTC, 0);\nwrite_reg(TRISC, 255);","Open-drain software I2C setup"),("lcdjhd",include_str!("../../examples/jhd_soft_probe/main.rs"),"Complete JHD diagnostic; replace empty source manually")]),
 ("tunix-keypad","Matrix keypad examples",vec![("keypad",include_str!("../../examples/keypad_scan/main.rs"),"Complete 4x4 keypad example; PORTD target required")]),
 ].into_iter().map(|(id,name,items)|Extension{schema_version:1,id:id.into(),name:name.into(),version:"2.0.0".into(),snippets:items.into_iter().map(|(prefix,body,description)|Snippet{name:prefix.into(),prefix:prefix.into(),body:body.into(),description:description.into()}).collect()}).collect()
}
#[cfg(test)]mod tests{use super::*;#[test]fn catalog_valid(){for p in catalog(){p.validate().unwrap();}}#[test]fn args(){let d=tempfile::tempdir().unwrap();let p=d.path().join("a.hex");std::fs::write(&p,":00000001FF").unwrap();let args=programmer_args("pic16f887","PK4",p.to_str().unwrap(),true).unwrap();assert_eq!(args[0],"-P16F887");assert_eq!(args[1],"-TPPK4");assert!(args.contains(&"-M".to_string()));}}
