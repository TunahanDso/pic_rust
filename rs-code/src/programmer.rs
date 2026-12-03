//! Conservative IPECMD adapter. No automatic erase/retry/power override.
//! Hardware validation still requires a real programmer and target.
use std::{collections::BTreeMap,fs,io::{Read,Write},path::{Path,PathBuf},process::{Command,Stdio},sync::mpsc::{self,Receiver,Sender},time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
type R<T>=Result<T,String>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Mode { Discover, Diagnose, Program, Verify, Erase }
impl Mode {pub fn writes(self)->bool{matches!(self,Self::Program|Self::Erase)}}
#[derive(Clone,Debug)]
pub struct Request {pub exe:PathBuf,pub tool:String,pub target:String,pub mode:Mode,pub hex:Option<String>,pub voltage:String,pub wiring:bool,pub confirmed:bool,pub release:bool}
#[derive(Clone,Debug)]
pub struct Report{pub mode:Mode,pub ok:bool,pub summary:String,pub log:String,pub elapsed_ms:u128}
pub enum Event{Progress(String),Done(Report)}
pub struct Job{rx:Receiver<Event>}
impl Job{pub fn poll(&self)->Option<Event>{match self.rx.try_recv(){Ok(e)=>Some(e),Err(mpsc::TryRecvError::Empty)=>None,Err(_)=>Some(Event::Done(Report{mode:Mode::Diagnose,ok:false,summary:"Worker disconnected; hardware state unknown. Inspect before retry.".into(),log:String::new(),elapsed_ms:0}))}}}
pub fn discover_paths()->Vec<PathBuf>{
 let mut roots=Vec::new();
 for env in ["ProgramFiles","ProgramFiles(x86)","ProgramW6432"]{if let Some(root)=std::env::var_os(env){roots.push(PathBuf::from(root).join("Microchip/MPLABX"));}}
 let mut found=Vec::new();
 for root in roots{if let Ok(entries)=fs::read_dir(root){for entry in entries.flatten(){for rel in ["mplab_platform/mplab_ipe/ipecmd.exe","mplab_platform/bin/ipecmd.exe","mplab_ipe/ipecmd.exe"]{let p=entry.path().join(rel);if p.is_file()&&!found.contains(&p){found.push(p);}}}}}
 found.sort_by_key(|p|(!p.to_string_lossy().to_ascii_lowercase().contains("v6.20"),p.clone()));found
}
fn path_version(p:&Path)->Option<(u32,u32)>{
 for c in p.components(){let text=c.as_os_str().to_string_lossy();if let Some(v)=text.strip_prefix('v'){if let Some(pair)=version_pair(v){return Some(pair);}}}None
}
fn version_pair(v:&str)->Option<(u32,u32)>{
 let mut parts=v.split('.');let a=parts.next()?.parse().ok()?;let b=parts.next()?.parse().ok()?;if parts.next().is_some(){return None;}Some((a,b))
}
fn banner_version(output:&str)->Option<(u32,u32)>{
 for line in output.lines(){let l=line.trim().to_ascii_lowercase();if l.contains("version")||l.starts_with("mplab ipecmd")||l.starts_with("ipecmd"){
  for token in l.split_whitespace(){if let Some(v)=version_pair(token.trim_matches(|c:char|!c.is_ascii_digit()&&c!='.').trim_end_matches('.')){return Some(v);}}
 }}None
}
fn has_option(help:&str,option:&str)->bool{
 // Recognize help table entries, not arbitrary prose. Some releases prefix a dash.
 help.lines().any(|line|{let t=line.trim_start().trim_start_matches('-').trim_start_matches('/');t.split_whitespace().next().is_some_and(|word|word.eq_ignore_ascii_case(option)||word.to_ascii_uppercase().starts_with(&format!("{option}<")))})
}
fn checked_exe(path:&Path)->R<PathBuf>{
 let p=path.canonicalize().map_err(|e|format!("IPECMD not found: {e}"))?;
 if !p.is_file()||!p.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("ipecmd.exe")){return Err("Select the installed Microchip ipecmd.exe (not the GUI, JAR or arbitrary executable).".into());}Ok(p)
}
// DS41287D table 4-1 and DS39589B device ID table. Five revision bits.
fn expected_id(target:&str)->R<u16>{
 Ok(match target{"pic16f882"=>0x2000,"pic16f883"=>0x2020,"pic16f884"=>0x2040,"pic16f886"=>0x2060,"pic16f887"=>0x2080,"pic16f873a"=>0x0e40,"pic16f874a"=>0x0e60,"pic16f876a"=>0x0e00,"pic16f877a"=>0x0e20,_=>return Err("No audited device ID profile".into())})
}
fn actual_id(output:&str)->R<u16>{
 let mut ids=Vec::new();
 for line in output.lines(){let l=line.to_ascii_lowercase();
  if !l.contains("device id")&&!l.contains("deviceid"){continue;}
  if l.contains("expected")||l.contains("revision")||l.contains("invalid")||l.contains("mismatch")||l.contains("not match"){continue;}
  let Some((_,hex))=l.split_once("0x") else{continue;};
  let token:String=hex.chars().take_while(|c|c.is_ascii_hexdigit()).collect();
  if let Ok(n)=u16::from_str_radix(&token,16){if !ids.contains(&n){ids.push(n);}}
 }
 if ids.len()!=1{return Err("Target Device ID absent or ambiguous in tool output; no write authorized.".into());}
 let n=ids[0];if n==0||n==0x3fff||n>0x3fff{return Err(format!("Invalid physical Device ID 0x{n:04X}; check ICSP and supply."));}Ok(n)
}
fn selected_serial(output:&str,tool:&str)->R<String>{
 let model=match tool{"PK3"=>"pickit3","PK4"=>"pickit4","PK5"=>"pickit5",_=>return Err("Unsupported programmer".into())};
 let mut ids=Vec::new();
 for line in output.lines(){let l=line.to_ascii_lowercase();let compact=l.replace(' ',"");
  if !compact.contains(model)&&!l.split_whitespace().any(|x|x.eq_ignore_ascii_case(tool)){continue;}
  // Historical IPECMD list: "3 PICkit3 S.No : BUR..." ; accept only explicit serial labels.
  let marker=["s.no","serial number","serial no","serial:"].iter().find_map(|m|l.find(m).map(|i|(i,m.len())));
  if let Some((i,n))=marker{let s=line[i+n..].trim_start_matches(|c:char|c.is_whitespace()||c==':'||c=='='||c=='.').split_whitespace().next().unwrap_or("").trim_matches(|c:char|c==','||c==';');
   if s.len()>=4&&s.len()<=64&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'-'||c==b'_'){ids.push(s.to_owned());}
  }
 }
 if ids.len()!=1{return Err(format!("Expected exactly one identifiable {tool}, found {}. Disconnect other programmers or inspect raw output.",ids.len()));}Ok(ids.remove(0))
}
pub fn validate_hex(hex:&str,target:&str)->R<String>{
 let d=rustpic::device_info(target).ok_or("Unsupported target")?;
 if hex.len()>200_000||!hex.is_ascii(){return Err("HEX too large or non-ASCII".into());}
 let mut mem=BTreeMap::<usize,u8>::new();let mut eof=false;
 for (i,line) in hex.lines().enumerate(){
  if line.is_empty(){continue;}if eof{return Err("Data after EOF".into());}
  let raw=line.strip_prefix(':').ok_or("HEX record missing colon")?;
  if raw.len()<10||raw.len()%2!=0{return Err("Malformed HEX record".into());}
  let bytes=(0..raw.len()).step_by(2).map(|j|u8::from_str_radix(&raw[j..j+2],16).map_err(|_|"Invalid hex digit".to_owned())).collect::<R<Vec<_>>>()?;
  if bytes.len()!=bytes[0] as usize+5||bytes.iter().fold(0u8,|a,b|a.wrapping_add(*b))!=0{return Err(format!("HEX length/checksum failure at line {}",i+1));}
  let addr=u16::from_be_bytes([bytes[1],bytes[2]]) as usize;
  match bytes[3]{
   0=>{if bytes[0]==0||addr%2!=0||bytes[0]%2!=0{return Err("Unaligned or empty PIC word record".into());}for (j,b) in bytes[4..bytes.len()-1].iter().enumerate(){let a=addr+j;if !(a<d.flash_words*2||a==0x400e||a==0x400f||(!d.legacy&&(a==0x4010||a==0x4011))){return Err(format!("Unexpected byte address 0x{a:04X} (calibration/EEPROM/ID writes blocked)"));}if mem.insert(a,*b).is_some(){return Err("Overlapping HEX records".into());}}},
   1 if addr==0&&bytes[0]==0=>eof=true,
   _=>return Err("Only native RustPIC data and EOF records accepted".into()),
  }
 }
 if !eof||!mem.contains_key(&0){return Err("Missing EOF or reset vector".into());}
 let word=|a:usize|->R<u16>{let lo=*mem.get(&a).ok_or("Missing word low byte")?;let hi=*mem.get(&(a+1)).ok_or("Missing word high byte")?;let w=u16::from_le_bytes([lo,hi]);if w>0x3fff{return Err("Not a 14-bit PIC word".into());}Ok(w)};
 for a in mem.keys().filter(|a|**a%2==0){word(*a)?;}
 for (addr,value) in d.config(){if word(addr as usize*2)?!=value{return Err(format!("Unexpected configuration word at 0x{addr:04X}; expected 0x{value:04X}"));}}
 let count=mem.keys().filter(|a|**a<d.flash_words*2).count()/2;
 Ok(format!("{count} program words; checksum, bounds, EOF and XT configuration passed"))
}
#[derive(Clone,Debug)]
struct Output{success:bool,code:Option<i32>,text:String}
fn fail_reason(output:&str)->Option<(&'static str,&'static str)>{
 let l=output.to_ascii_lowercase();
 // Failure always takes precedence over success phrases.
 let cases=[
 (&["overcurrent","over current","short circuit"][..],"Electrical fault","Power off immediately; check shorts and wiring before reconnecting."),
 (&["invalid device id","device id mismatch","does not match the expected","wrong device","device id does not match"][..],"Device ID error","Check actual PIC marking, RB6/PGC, RB7/PGD, MCLR/VPP and both VDD/VSS pairs."),
 (&["target device was not found","target not found","target device not found","target voltage too low","target voltage too high","target device is not powered","target is not powered","no target power"][..],"Target supply/connection error","Measure VDD to VSS with multimeter; use one external supply and common ground."),
 (&["firmware mismatch","firmware download failed","failed to download firmware","firmware update failed","invalid firmware"][..],"Programmer firmware error","Close other tools and consult Microchip's supported recovery procedure; no automatic firmware flash."),
 (&["unsupported programmer","not supported","unsupported tool","unknown option","invalid option","unrecognized option"][..],"Tool/version incompatibility","Use supported IPE and inspect the installed CLI help."),
 (&["unable to connect","connection failed","could not connect","failed to connect","communication failed","communication error","usb communication","no tools found","no tool found","no programmer found"][..],"Connection/USB error","Close MPLAB GUI, check data cable, USB port and programmer detection."),
 (&["verify failed","verification failed","verify unsuccessful","verification unsuccessful","verification error","verify error","failed to verify","verification mismatch","verify incomplete","verification incomplete","not verified","verification not completed"][..],"Verify failed","Do not mark firmware valid. Check power and ICSP; diagnose again before any write."),
 (&["program failed","programming failed","programming error","program unsuccessful","erase failed","erase unsuccessful","operation failed","operation unsuccessful","failed to program","failed to erase","programming not completed","programming incomplete","not programmed","error:","error -"][..],"Operation failed","Inspect raw output; do not retry or erase automatically."),
 ];
 for (patterns,title,advice) in cases{if patterns.iter().any(|p|l.contains(p)){return Some((title,advice));}}None
}
fn markers(output:&str,mode:Mode)->bool{
 let l=output.to_ascii_lowercase();
 match mode{
 Mode::Program=>["program succeeded","programming succeeded","programming complete","programming/verify complete","programming successful"].iter().any(|p|l.contains(p)),
 Mode::Verify=>["verify succeeded","verification succeeded","verify complete","verification complete","verify successful","verification successful","device verified"].iter().any(|p|l.contains(p)),
 Mode::Erase=>["erase succeeded","erase complete","erase successful","device erased"].iter().any(|p|l.contains(p)),
 _=>false,
 }
}
fn read_limited(mut f:fs::File)->R<String>{let mut b=Vec::new();Read::by_ref(&mut f).take(250_001).read_to_end(&mut b).map_err(|e|e.to_string())?;if b.len()>250_000{return Err("Tool output exceeded safety limit; result unknown".into());}Ok(String::from_utf8_lossy(&b).into_owned())}
fn invoke(exe:&Path,args:&[String],limit:Duration)->R<Output>{
 let dir=tempfile::tempdir().map_err(|e|e.to_string())?;let stdout=dir.path().join("out.txt");let stderr=dir.path().join("err.txt");
 let out=fs::File::create(&stdout).map_err(|e|e.to_string())?;let err=fs::File::create(&stderr).map_err(|e|e.to_string())?;
 let mut cmd=Command::new(exe);cmd.args(args).stdin(Stdio::null()).stdout(Stdio::from(out)).stderr(Stdio::from(err));
 if let Some(parent)=exe.parent(){cmd.current_dir(parent);}
 #[cfg(windows)] {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 let mut child=cmd.spawn().map_err(|e|format!("IPECMD launch failed: {e}"))?;let start=Instant::now();
 loop{match child.try_wait(){
  Ok(Some(status))=>{let a=read_limited(fs::File::open(&stdout).map_err(|e|e.to_string())?)?;let b=read_limited(fs::File::open(&stderr).map_err(|e|e.to_string())?)?;return Ok(Output{success:status.success(),code:status.code(),text:format!("{a}\n{b}")});},
  Ok(None) if start.elapsed()<limit=>std::thread::sleep(Duration::from_millis(100)),
  Ok(None)=>{let _=child.kill();let _=child.wait();let partial=fs::File::open(&stdout).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();let errors=fs::File::open(&stderr).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();return Err(format!("Timeout after {} s. IPECMD stopped; child tool/target state may be unknown. Do not retry automatically; close tools, safely inspect power and reconnect.\nPartial output:\n{partial}\n{errors}",limit.as_secs()));},
  Err(e)=>{let _=child.kill();let _=child.wait();return Err(format!("IPECMD wait error: {e}; state unknown."));}
 }}
}
fn append(log:&mut String,tx:&Sender<Event>,msg:&str){log.push_str(msg);log.push('\n');let _=tx.send(Event::Progress(msg.to_owned()));}
fn run_step(exe:&Path,args:Vec<String>,seconds:u64,label:&str,log:&mut String,tx:&Sender<Event>)->R<Output>{
 append(log,tx,&format!("=== {label} ===\n{exe:?} {args:?}"));
 let out=invoke(exe,&args,Duration::from_secs(seconds))?;
 append(log,tx,&format!("Exit {:?}\n{}",out.code,out.text));Ok(out)
}
fn require_clean(o:&Output)->R<()>{
 if let Some((title,advice))=fail_reason(&o.text){return Err(format!("{title}: {advice}"));}
 if !o.success{return Err(format!("IPECMD exit {:?}; inspect output. No operation success asserted.",o.code));}Ok(())
}
// IPECMD 6.20 returns 50 for informational tool listing, even when a tool is present.
fn discovery_serial(o:&Output,tool:&str)->R<String>{
 if let Some((title,advice))=fail_reason(&o.text){return Err(format!("{title}: {advice}"));}
 if !o.success && !(o.code==Some(50)&&o.text.lines().any(|l|l.trim().eq_ignore_ascii_case("Available Tool List"))){return Err(format!("IPECMD discovery exit {:?}; inspect output.",o.code));}
 let lower=o.text.to_ascii_lowercase();
 if lower.contains("no tools connected")||lower.contains("no tool connected"){return Err("No programmer connected.".into());}
 let serial=selected_serial(&o.text,tool)?;
 // DEFAULT_PK3 is not a unique physical serial. Permit only a single listed tool.
 if serial.eq_ignore_ascii_case("DEFAULT_PK3"){
  if tool!="PK3"||!o.text.lines().any(|l|l.trim().eq_ignore_ascii_case("Available Tool List")){return Err("Default PICkit identity without a recognized tool list.".into());}
  let rows=o.text.lines().filter(|l|l.trim_start().split_whitespace().next().is_some_and(|w|w.parse::<u32>().is_ok())).count();
  if rows!=1{return Err("Default PICkit identity is ambiguous; disconnect all other programmers.".into());}
 }
 Ok(serial)
}
fn run_request(req:Request,log:&mut String,tx:&Sender<Event>)->R<String>{run_request_with(req,log,tx,run_step)}
fn run_request_with(req:Request,log:&mut String,tx:&Sender<Event>,mut step:impl FnMut(&Path,Vec<String>,u64,&str,&mut String,&Sender<Event>)->R<Output>)->R<String>{
 let exe=checked_exe(&req.exe)?;
 if !["PK3","PK4","PK5"].contains(&req.tool.as_str()){return Err("Unsupported programmer selection".into());}
 let expected=expected_id(&req.target)?;
 let mut snapshot=None;
 if matches!(req.mode,Mode::Program|Mode::Verify){
  let hex=req.hex.as_deref().ok_or("Build and export native HEX first")?;
  append(log,tx,&format!("HEX: {}",validate_hex(hex,&req.target)?));
  let dir=tempfile::tempdir().map_err(|e|e.to_string())?;let p=dir.path().join("firmware.hex");fs::write(&p,hex).map_err(|e|e.to_string())?;snapshot=Some((dir,p));
 }
 if req.mode!=Mode::Discover{
  let voltage=req.voltage.trim().replace(',',".").parse::<f32>().map_err(|_|"Enter measured target voltage in volts")?;
  if !voltage.is_finite()||!(4.75..=5.25).contains(&voltage)||!req.wiring{return Err("5 V lab policy: measure 4.75–5.25 V, confirm one external supply, common ground, ICSP wiring and no other programmer client.".into());}
  if req.mode.writes()&&!req.confirmed{return Err("Explicit write/erase authorization required".into());}
  append(log,tx,&format!("MANUAL electrical check: {voltage:.2} V entered by operator; not automatically measured. Wiring attested."));
 }
 let help=step(&exe,vec!["-?".into()],20,"Installed CLI help",log,tx)?;
 // Help often exits nonzero; require identifiable option table, not exit alone.
 if !help.text.to_ascii_lowercase().contains("ipecmd")||!has_option(&help.text,"T"){return Err("Cannot recognize installed IPECMD help; inspect installation.".into());}
 let banner=banner_version(&help.text);let folder=path_version(&exe);
 if banner.is_some()&&folder.is_some()&&banner!=folder{return Err("IPECMD version banner and installation folder disagree; choose a consistent official installation.".into());}
 let version=banner.or(folder);
 if req.tool=="PK3"{
  match version{Some((a,b)) if (a,b)<=(6,20)=>{},Some((a,b))=>return Err(format!("PICkit 3 unsupported by IPE {a}.{b}; install 6.20 or a compatible older version.")),None=>return Err("Cannot establish PICkit 3 compatible IPE version; select official v6.20 installation.".into())}
 }
 append(log,tx,&format!("IPE version evidence: {:?} (CLI banner, or installation folder inference)",version));
 if req.mode!=Mode::Discover{
  for opt in ["I","P","T"]{if !has_option(&help.text,opt){return Err(format!("CLI help does not advertise {opt}; refusing target operation."));}}
  let needed=match req.mode{Mode::Program=>Some("M"),Mode::Verify=>Some("Y"),Mode::Erase=>Some("E"),_=>None};
  if let Some(opt)=needed{if !has_option(&help.text,opt){return Err(format!("CLI help does not advertise {opt}."));}}
  if matches!(req.mode,Mode::Program|Mode::Verify)&&!has_option(&help.text,"F"){return Err("CLI lacks HEX file option; operation blocked.".into());}
  if req.mode==Mode::Program&&!has_option(&help.text,"OV"){return Err("CLI lacks OV device ID verification before program; programming blocked.".into());}
  if req.mode==Mode::Program&&!has_option(&help.text,"Y"){return Err("CLI lacks verify option; programming blocked.".into());}
  if req.release&&!has_option(&help.text,"OL"){return Err("CLI lacks OL release option; uncheck release after verification.".into());}
 }
 let discovery=step(&exe,vec!["-T".into()],30,"USB programmer discovery",log,tx)?;
 let serial=discovery_serial(&discovery,&req.tool)?;
 let default_identity=serial.eq_ignore_ascii_case("DEFAULT_PK3");
 append(log,tx,&format!("Selected programmer: {} identity {}{}",req.tool,serial,if default_identity{" (default identity, not unique; single listed tool only)"}else{""}));
 if req.mode==Mode::Discover{return Ok("Programmer discovered; target not contacted.".into());}
 let mut common=vec![format!("-P{}",req.target.trim_start_matches("pic").to_ascii_uppercase()),format!("-TP{}",req.tool)];
 if !default_identity{common.push(format!("-TS{serial}"));}
 let mut args=common.clone();args.push("-I".into());
 let id=step(&exe,args,90,"Read physical Device ID (no memory write requested)",log,tx)?;require_clean(&id)?;
 let actual=actual_id(&id.text)?;
 if actual&0x3fe0!=expected{return Err(format!("Wrong physical device: read 0x{actual:04X}, expected 0x{expected:04X} masked by 0x3FE0. No write performed."));}
 append(log,tx,&format!("Physical device match: 0x{actual:04X}, revision 0x{:02X}",actual&31));
 if req.mode==Mode::Diagnose{return Ok("Programmer and device ID passed. Electrical check is manual; no memory write requested.".into());}
 // No write for ambiguous or stale images; write the immutable session copy.
 if req.mode==Mode::Erase{
  let mut args=common;args.push("-E".into());let o=step(&exe,args,180,"Explicit erase",log,tx)?;require_clean(&o)?;
  if !markers(&o.text,Mode::Erase){return Err("Erase result not confirmed by explicit tool success marker. State unknown.".into());}
  return Ok("Erase reported successful; blank check not performed.".into());
 }
 let (_,path)=snapshot.as_ref().ok_or("Missing firmware snapshot")?;
 let mut args=common.clone();args.push(format!("-F{}",path.display()));
 if req.mode==Mode::Program{
  args.push("-OV".into());args.push("-M".into());let o=step(&exe,args,180,"Program (may erase flash and EEPROM)",log,tx)?;require_clean(&o)?;
  if !markers(&o.text,Mode::Program){return Err("Programming result ambiguous; separate verification not started. Inspect output.".into());}
 }
 let mut args=common;args.push(format!("-F{}",path.display()));args.push("-Y".into());if req.release{args.push("-OL".into());}
 let o=step(&exe,args,120,"Independent memory verification",log,tx)?;require_clean(&o)?;
 if !markers(&o.text,Mode::Verify){return Err("No explicit verification success marker; target state unknown. Do not claim verified.".into());}
 Ok(if req.mode==Mode::Program{"Program and independent verification reported successful; runtime test still required.".into()}else{"Verification reported successful; runtime not tested.".into()})
}
pub fn start(req:Request)->Job{
 let (tx,rx)=mpsc::channel();std::thread::spawn(move||{
  let start=Instant::now();let mode=req.mode;let mut log=String::new();
  let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
  append(&mut log,&tx,&format!("RS Code {} | UTC epoch {stamp} | {:?} | {} | {}",crate::project::IDE_VERSION,mode,req.target,req.tool));
  // Cooperative cross-instance lock. Crash can leave stale lock; never remove automatically.
  let lock=std::env::temp_dir().join("tunix-rs-code-ipecmd.lock");
  let result=match fs::OpenOptions::new().write(true).create_new(true).open(&lock){
   Ok(mut f)=>{let _=writeln!(f,"pid={} started={stamp}",std::process::id());let r=run_request(req,&mut log,&tx);drop(f);
    let uncertain=r.as_ref().err().is_some_and(|e|e.contains("Timeout after")||e.contains("wait error")||e.contains("output exceeded safety limit"));
    if uncertain{append(&mut log,&tx,&format!("Session lock retained: {}. Inspect and close all tool processes before removing it manually.",lock.display()));}else{let _=fs::remove_file(&lock);}r},
   Err(e)=>Err(format!("Cannot acquire programmer session lock {}: {e}. Close other RS Code sessions; remove stale lock only after confirming no IPECMD process is active.",lock.display())),
  };
  let (ok,summary)=match result{Ok(s)=>(true,s),Err(s)=>(false,s)};
  append(&mut log,&tx,&format!("RESULT: {summary}"));
  let _=tx.send(Event::Done(Report{mode,ok,summary,log,elapsed_ms:start.elapsed().as_millis()}));
 });Job{rx}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn real_compiler_hex_all_profiles(){for d in rustpic::DEVICES{let b=rustpic::build("fn main(){loop{gpio_high();delay_ms(10);gpio_low();delay_ms(10);}}",d.id,4_000_000).unwrap();assert!(validate_hex(&b.hex,d.id).is_ok());assert!(expected_id(d.id).is_ok());}}
 #[test]fn hex_rejects_corruption(){let b=rustpic::build("fn main(){loop{}}","pic16f887",4_000_000).unwrap();assert!(validate_hex(&b.hex.replace(":00000001FF",":0000000100"),"pic16f887").is_err());assert!(validate_hex(&b.hex.replace(":00000001FF",""),"pic16f887").is_err());assert!(validate_hex(&b.hex,"pic16f877a").is_err());}
 #[test]fn detection_and_id(){assert_eq!(selected_serial("1 PICkit3 S.No : BUR1234567","PK3").unwrap(),"BUR1234567");assert!(selected_serial("1 PICkit3 S.No : A123\n2 PICkit3 S.No : B123","PK3").is_err());assert!(selected_serial("No tools found","PK3").is_err());assert_eq!(actual_id("Target Device ID: 0x2083").unwrap()&0x3fe0,expected_id("pic16f887").unwrap());assert!(actual_id("Invalid Device ID 0x0000").is_err());assert!(actual_id("Expected Device ID: 0x2080").is_err());assert!(actual_id("Device ID: 0x2081\nDevice ID: 0x2061").is_err());}
 #[test]fn fails_closed(){assert!(fail_reason("Program Succeeded.\nVerify failed").is_some());assert!(fail_reason("Connection Failed.").is_some());assert!(!markers("Operation Succeeded.",Mode::Verify));assert!(markers("Verify Succeeded.",Mode::Verify));assert_eq!(banner_version("IPECMD COMMAND LINE HELP\nVersion v6.20"),Some((6,20)));assert!(has_option(" M<memory region> Program Device","M"));assert!(has_option(" T P = Tool Selection","T"));assert!(!has_option("Not supported","Y"));}

 #[test]fn mock_program_sequence_and_guards(){
  let dir=tempfile::tempdir().unwrap();
  let exe=dir.path().join("ipecmd.exe");fs::write(&exe,b"mock").unwrap();
  let build=rustpic::build("fn main(){loop{gpio_high();delay_ms(10);gpio_low();delay_ms(10);}}","pic16f887",4_000_000).unwrap();
  let req=Request{exe,tool:"PK3".into(),target:"pic16f887".into(),mode:Mode::Program,hex:Some(build.hex),voltage:"5.00".into(),wiring:true,confirmed:true,release:false};
  let help="IPECMD COMMAND LINE HELP\nVersion v6.20\nT P = tool\nI Display Device ID\nP<part> Part\nF<file> Hex\nM<memory> Program\nY<memory> Verify\nE Erase\nOL Release\nOV Verify Device ID before program";
  let discovery="1 PICkit3 S.No : BUR1234567";
  let case=|r:Request,transcript:Vec<&str>|{
   let (tx,_rx)=mpsc::channel();let mut log=String::new();let mut queue=std::collections::VecDeque::from(transcript);let mut calls=Vec::<Vec<String>>::new();
   let result=run_request_with(r,&mut log,&tx,|_,args,_,_,_,_|{
    calls.push(args);let text=queue.pop_front().ok_or("Unexpected IPECMD command in mock")?.to_owned();Ok(Output{success:true,code:Some(0),text})
   });(result,calls)
  };
  let (r,calls)=case(req.clone(),vec![help,discovery,"Device ID: 0x2083","Program Succeeded.","Verify Succeeded."]);assert!(r.is_ok(),"{r:?}");assert_eq!(calls.len(),5);
  assert!(calls[2].contains(&"-TSBUR1234567".into()));assert!(calls[3].contains(&"-M".into()));assert!(calls[3].contains(&"-OV".into()));assert!(!calls[3].contains(&"-Y".into()));assert!(calls[4].contains(&"-Y".into()));assert!(calls.iter().flatten().all(|a|!a.starts_with("-W")));
  let (r,calls)=case(req.clone(),vec![help,discovery,"Device ID: 0x2061"]);assert!(r.is_err());assert_eq!(calls.len(),3);assert!(!calls.iter().flatten().any(|a|a=="-M"));
  let (r,calls)=case(req.clone(),vec![help,discovery,"Device ID: 0x2083","Connection Failed."]);assert!(r.is_err());assert_eq!(calls.len(),4);
  let (r,calls)=case(req.clone(),vec![help,discovery,"Device ID: 0x2083","Program Succeeded.","Operation Succeeded."]);assert!(r.is_err());assert_eq!(calls.len(),5);
  let (r,calls)=case(req.clone(),vec![help,discovery,"Device ID: 0x2083","Program Succeeded.","Verify failed"]);assert!(r.is_err());assert_eq!(calls.len(),5);
  let mut wrong=req.clone();wrong.voltage="3.3".into();let (r,calls)=case(wrong,vec![]);assert!(r.is_err());assert!(calls.is_empty());
  let mut denied=req.clone();denied.confirmed=false;let (r,calls)=case(denied,vec![]);assert!(r.is_err());assert!(calls.is_empty());
  let (r,calls)=case(req.clone(),vec![&help.replace("6.20","6.30")]);assert!(r.is_err());assert_eq!(calls.len(),1);
  let (r,calls)=case(req,vec![help,"1 PICkit3 S.No : BUR123\n2 PICkit3 S.No : BUR456"]);assert!(r.is_err());assert_eq!(calls.len(),2);
 }


 #[test]fn actual_v620_discovery_exit_50(){
  let out=|s:&str|Output{success:false,code:Some(50),text:s.into()};
  let log="Available Tool List\r\n-------------------\r\n1  PICkit3 S.No : DEFAULT_PK3\r\n";
  assert_eq!(discovery_serial(&out(log),"PK3").unwrap(),"DEFAULT_PK3");
  assert!(discovery_serial(&out("No Tools Connected."),"PK3").is_err());
  assert!(discovery_serial(&out("1 PICkit3 S.No : DEFAULT_PK3"),"PK3").is_err());
  assert!(discovery_serial(&out(&format!("{log}2 PICkit3 S.No : DEFAULT_PK3\n")),"PK3").is_err());
  assert!(discovery_serial(&out(&format!("{log}2 PICkit4 S.No : ABCD1234\n")),"PK3").is_err());
  assert!(discovery_serial(&out(&format!("{log}Connection Failed.\n")),"PK3").is_err());
  assert!(discovery_serial(&Output{success:false,code:Some(99),text:log.into()},"PK3").is_err());
 }
}
