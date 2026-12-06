//! Conservative IPECMD adapter. No automatic erase/retry/power override.
//! Hardware validation still requires a real programmer and target.
use std::{collections::BTreeMap,fs,io::{Read,Write},path::{Path,PathBuf},process::{Command,Stdio},sync::mpsc::{self,Receiver,Sender},time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
type R<T>=Result<T,String>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Mode { Discover, Diagnose, Program, Verify, Erase, Read, BlankCheck }
impl Mode {pub fn writes(self)->bool{matches!(self,Self::Program|Self::Erase)}}
#[derive(Clone,Debug)]
pub struct Request {pub exe:PathBuf,pub tool:String,pub target:String,pub mode:Mode,pub hex:Option<String>,pub voltage:String,pub tool_power:bool,pub setpoint:String,pub low_load:bool,pub wiring:bool,pub confirmed:bool,pub release:bool,pub experimental_id:bool}
#[derive(Clone,Debug)]
pub struct Report{pub mode:Mode,pub ok:bool,pub summary:String,pub log:String,pub elapsed_ms:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase { Hex, Power, Cli, Usb, Identity, Erase, Program, Verify, Read, BlankCheck }
#[derive(Clone,Debug)]
pub enum Event{Progress(String),Live(String),Phase(Phase,bool),Evidence(Evidence),Done(Report)}
#[derive(Clone,Debug)]
pub enum Evidence { HexWords(usize), Programmer(String), Identity(String), ConfigVerified, ResetRequested, MemoryRead(crate::memory_tools::Image) }
pub struct Job{rx:Receiver<Event>,mode:Mode}
impl Job{pub fn poll(&self)->Option<Event>{match self.rx.try_recv(){Ok(e)=>Some(e),Err(mpsc::TryRecvError::Empty)=>None,Err(_)=>Some(Event::Done(Report{mode:self.mode,ok:false,summary:"Worker disconnected; hardware state unknown. Inspect before retry.".into(),log:String::new(),elapsed_ms:0}))}}}
pub fn discover_paths()->Vec<PathBuf>{
 let mut roots=Vec::new();
 for env in ["ProgramFiles","ProgramFiles(x86)","ProgramW6432"]{if let Some(root)=std::env::var_os(env){roots.push(PathBuf::from(root).join("Microchip/MPLABX"));}}
 let mut found=Vec::new();
 for root in roots{if let Ok(entries)=fs::read_dir(root){for entry in entries.flatten(){for rel in ["mplab_platform/mplab_ipe/ipecmd.exe","mplab_platform/mplab_ipe/bin/ipecmd.exe","mplab_platform/bin/ipecmd.exe","mplab_ipe/ipecmd.exe","mplab_ipe/bin/ipecmd.exe","mplabx_ipe/ipecmd.exe","mplab_ide/bin/ipecmd.exe"]{let p=entry.path().join(rel);if p.is_file()&&!found.contains(&p){found.push(p);}}}}}
 found.sort_by_key(|p|{let v=path_version(p);(v.is_none_or(|x|x>(6,20)),std::cmp::Reverse(v),p.clone())});found
}
fn path_version(p:&Path)->Option<(u32,u32)>{
 // Legacy installations can use "v 3.10", mixed case, or a patch suffix.
 for c in p.components(){let text=c.as_os_str().to_string_lossy();let text=text.trim();
  if let Some(v)=text.strip_prefix('v').or_else(||text.strip_prefix('V')){if let Some(pair)=version_pair(v.trim()){return Some(pair);}}
 }None
}
fn version_pair(v:&str)->Option<(u32,u32)>{
 let mut parts=v.split('.');let a=parts.next()?.parse().ok()?;let b=parts.next()?.parse().ok()?;
 // Optional numeric build/patch fields do not change the IPE compatibility family.
 if parts.any(|p|p.is_empty()||!p.bytes().all(|b|b.is_ascii_digit())){return None;}Some((a,b))
}
fn banner_version(output:&str)->Option<(u32,u32)>{
 // Never mistake MPLABComm, programmer firmware, DFP or Java versions for IPE.
 for line in output.lines(){let l=line.trim().to_ascii_lowercase();
  if !(l.starts_with("version")||l.starts_with("ipe version")||l.starts_with("mplab ipe")||l.starts_with("mplab(r) ide")||l.starts_with("mplab x")||l.starts_with("ipecmd")){continue;}
  for token in l.split_whitespace(){if let Some(v)=version_pair(token.trim_matches(|c:char|!c.is_ascii_digit()&&c!='.').trim_end_matches('.')){return Some(v);}}
 }None
}
fn has_option(help:&str,option:&str)->bool{
 // Both old and new tables use bare letters, -letters or /letters, with
 // optional value notation. Match the option token, not a substring of prose.
 help.lines().any(|line|{
  let t=line.trim_start().trim_start_matches('-').trim_start_matches('/');
  let Some(word)=t.split_whitespace().next()else{return false;};
  let word=word.trim_end_matches(':').to_ascii_uppercase();
  word==option||["<","[","="].iter().any(|suffix|word.starts_with(&format!("{option}{suffix}")))
 })
}
fn recognizable_help(help:&str)->bool{
 let l=help.to_ascii_lowercase();
 (l.contains("ipecmd")||l.contains("ipe command line"))&&has_option(help,"T")&&has_option(help,"P")
}
fn supports_probe_power(help:&str,version:Option<(u32,u32)>)->bool{
 // Only known MPLAB X families with the PICkit-style power-from-tool option;
 // older help sometimes describes W as external power (PM3), which is not equivalent.
 version.is_some_and(|v|((3,10)..=(6,20)).contains(&v))&&help.lines().any(|line|{
  let s=line.trim_start().trim_start_matches('-').trim_start_matches('/').to_ascii_lowercase();
  has_option(line,"W")&&(s.contains("power target from tool")||s.contains("power target circuit from tool")||s.contains("power target from programmer"))
 })
}
fn identity_option(help:&str,legacy:bool)->R<&'static str>{
 if has_option(help,"I"){Ok("-I")}else if legacy&&has_option(help,"OK"){Ok("-OK")}
 else if legacy&&has_option(help,"G"){Ok("-GF")}else{Err("CLI lacks a supported read-only identity/connect operation (I, OK or legacy GF). Inspect installed help.".into())}
}
// Old Windows launchers can fail to parse extended-length paths, including
// their own executable path and working directory. Validate first, then pass
// the ordinary absolute drive/UNC spelling to the vendor process.
fn conventional_path(path:&Path)->PathBuf{
 let Some(s)=path.to_str()else{return path.to_path_buf();};
 if let Some(rest)=s.strip_prefix(r"\\?\UNC\"){return PathBuf::from(format!(r"\\{rest}"));}
 if let Some(rest)=s.strip_prefix(r"\\?\"){
  let b=rest.as_bytes();
  if b.len()>=3&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&b[2]==b'\\'{return PathBuf::from(rest);}
 }
 path.to_path_buf()
}
fn checked_exe(path:&Path)->R<PathBuf>{
 let p=path.canonicalize().map_err(|e|format!("IPECMD not found: {e}"))?;
 if !p.is_file()||!p.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("ipecmd.exe")){return Err("Select the installed Microchip ipecmd.exe (not the GUI or arbitrary executable).".into());}Ok(conventional_path(&p))
}
// Locate only the matching IPE installation's bundled runtime. Do not
// silently use another MPLAB version or an arbitrary Java on PATH.
fn bundled_java(launcher:&Path)->Option<PathBuf>{
 let root=launcher.ancestors().find(|p|p.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.starts_with('v')&&version_pair(n[1..].trim()).is_some()))?;
 let mut homes=vec![root.join("sys/java"),root.join("jre"),root.join("java"),root.join("sys/java/jre")];
 if let Ok(entries)=fs::read_dir(root.join("sys/java")){
  let mut dirs:Vec<_>=entries.flatten().map(|e|e.path()).filter(|p|p.is_dir()&&p.file_name().is_some_and(|n|{let n=n.to_string_lossy().to_ascii_lowercase();n.starts_with("jre")||n.starts_with("jdk")})).collect();
  dirs.sort();dirs.reverse();homes.extend(dirs);
 }
 homes.into_iter().flat_map(|h|[h.join("bin/java.exe"),h.join("jre/bin/java.exe")]).find(|p|p.is_file()).map(|p|conventional_path(&p))
}
fn matching_jar(exe:&Path)->Option<PathBuf>{
 let parent=exe.parent()?;
 // IPECMD JAR is distributed beside its native wrapper.
 let jar=fs::read_dir(parent).ok()?.flatten().map(|e|e.path()).find(|p|p.is_file()&&p.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("ipecmd.jar")))?;
 bundled_java(&jar)?;Some(conventional_path(&jar))
}
fn launch_spec(launcher:&Path,args:&[String])->R<(PathBuf,Vec<String>)>{
 if launcher.extension().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("jar")){
  let java=bundled_java(launcher).ok_or("Bundled MPLAB Java runtime not found; repair the selected IPE installation.")?;
  let mut actual=vec!["-jar".into(),conventional_path(launcher).to_string_lossy().into_owned()];actual.extend_from_slice(args);Ok((java,actual))
 }else{Ok((conventional_path(launcher),args.to_vec()))}
}
fn access_violation(code:Option<i32>)->bool{code==Some(0xC0000005u32 as i32)}
fn usable_help(o:&Output)->bool{!access_violation(o.code)&&recognizable_help(&o.text)}
fn help_failure(o:&Output)->String{
 if access_violation(o.code){"IPECMD crashed (Windows 0xC0000005 / access violation) before USB discovery. Test the installed launcher outside RS Code; if the matching Java fallback is unavailable or also fails, repair IPE or use compatible 6.20.".into()}
 else if o.text.trim().is_empty(){format!("IPECMD returned no help output (exit {:?}); inspect installation and bundled Java.",o.code)}
 else{"Cannot recognize installed IPECMD option table; inspect raw help and verify the selected MPLAB X installation.".into()}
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
/// A successful IPECMD -I may report a recognized model and revision instead
/// of the raw device ID word. Keep these evidence types separate.
fn identity_evidence(output:&str,target:&str)->R<String>{
 let expected=expected_id(target)?;
 let mut found=false;let mut revision:Option<u16>=None;let mut raw_present=false;
 for line in output.lines(){
  let l=line.trim().to_ascii_lowercase();
  if let Some(model)=l.strip_prefix("target device ").and_then(|s|s.strip_suffix(" found.")){
   if model!=target{return Err(format!("IPECMD reported a different target: {model}; expected {target}. No write authorized."));}
   found=true;
  }
  if let Some(s)=l.strip_prefix("device revision id"){
   let token=s.trim_start().strip_prefix('=').or_else(||s.trim_start().strip_prefix(':')).ok_or("Malformed Device Revision ID")?.trim();
   let v=if let Some(hex)=token.strip_prefix("0x"){u16::from_str_radix(hex,16)}else{token.parse::<u16>()}.map_err(|_|"Invalid Device Revision ID")?;
   if v>31||revision.is_some_and(|r|r!=v){return Err("Conflicting or out-of-range Device Revision ID; no write authorized.".into());}
   revision=Some(v);
  }
  if (l.contains("device id")||l.contains("deviceid"))&&!l.contains("revision")&&!l.contains("expected"){raw_present=true;}
 }
 if raw_present{
  let actual=actual_id(output)?;
  if actual&0x3fe0!=expected{return Err(format!("Wrong physical device: read 0x{actual:04X}, expected 0x{expected:04X} masked by 0x3FE0. No write performed."));}
  if revision.is_some_and(|r|r!=actual&31){return Err("Reported revision conflicts with raw Device ID; no write authorized.".into());}
  return Ok(format!("Physical device match: raw ID 0x{actual:04X}, revision 0x{:02X}",actual&31));
 }
 if found&&output.lines().any(|l|l.trim().eq_ignore_ascii_case("Operation Succeeded")){
  if let Some(rev)=revision{return Ok(format!("Physical device match: IPECMD recognized {} (revision {rev}); raw Device ID not reported. Model recognition evidence only.",target.to_ascii_uppercase()));}
 }
 Err("Target Device ID absent or ambiguous in tool output; no write authorized.".into())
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
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VoltageMismatch{pub requested:f32,pub measured:f32}
fn number_after(line:&str,marker:&str)->Option<f32>{
 let (_,tail)=line.split_once(marker)?;
 let token:String=tail.trim_start().chars().take_while(|c|c.is_ascii_digit()||*c==','||*c=='.').collect();
 let n=token.replace(',',".").parse::<f32>().ok()?;
 if n.is_finite()&&(0.0..=6.0).contains(&n){Some(n)}else{None}
}
pub fn voltage_mismatch(output:&str)->Option<VoltageMismatch>{
 output.lines().filter_map(|line|{
  let l=line.to_ascii_lowercase();
  Some(VoltageMismatch{requested:number_after(&l,"trying to supply ")?,measured:number_after(&l,"target vdd is measured to be ")?})
 }).last()
}
impl VoltageMismatch{
 pub fn description(self)->String{
  let delta=self.requested-self.measured;
  let percent=if self.requested>0.0{delta/self.requested*100.0}else{0.0};
  format!("VDD mismatch: requested {:.3} V, measured by programmer {:.3} V, difference {:+.3} V ({:+.1}%). No successful connection/verification may be asserted.",self.requested,self.measured,delta,percent)
 }
}
pub fn power_error(output:&str)->Option<String>{
 let l=output.to_ascii_lowercase();
 if let Some(v)=voltage_mismatch(output){return Some(format!("{}\nDisconnect target power safely; check for shorts and excess load, disconnect LCD/backlight and other peripherals, use direct USB/data cable, or use one regulated external supply. Do not override the tool's voltage fault.",v.description()));}
 if let Err(e)=validate_reported_vdd(output){return Some(e);}
 if l.contains("target circuit may require more power")||l.contains("target vdd is measured to be")||l.contains("target voltage is out of range")||l.contains("vdd voltage is too low")||l.contains("vdd voltage is too high"){
  return Some("Target VDD/power fault: stop and check supply, load and wiring; use a single external regulated source if needed. No actual voltage inferred.".into());
 }
 None
}
/// Evidence from a tool transcript, never a direct electrical measurement.
#[derive(Clone,Debug,PartialEq)]
pub struct DiagnosticFinding{pub category:&'static str,pub detail:String,pub action:String}
pub fn diagnostic_findings(output:&str)->Vec<DiagnosticFinding>{
 let mut findings=Vec::new();
 if let Some(reason)=power_error(output){findings.push(DiagnosticFinding{category:"Target power / VDD",detail:reason,action:"Disconnect power before changing wiring. Isolate the MCU, inspect supply and ground, measure VDD at the PIC pins. Use a regulated external supply if unstable.".into()});}
 if let Some((category,action))=fail_reason(output){findings.push(DiagnosticFinding{category,detail:"Recognized failure evidence in transcript; success is not established.".into(),action:action.into()});}
 let l=output.to_ascii_lowercase();
 if ["verify failed","verification failed","failed to verify","verify unsuccessful","verification mismatch"].iter().any(|p|l.contains(p))&&!findings.iter().any(|f|f.category=="Verify failed"){findings.push(DiagnosticFinding{category:"Verify failed",detail:"Verification failed or was blocked by an earlier fault. Firmware validity is not established.".into(),action:"Resolve the earlier fault and perform fresh physical diagnosis before verification.".into()});}
 findings
}
/// Parse explicit measured-VDD statements only; do not treat setpoints or
/// 'power enabled - VDD =' as measured values.
pub fn measured_vdd(output:&str)->Option<f32>{
 output.lines().filter_map(|line|{
  let l=line.to_ascii_lowercase();
  ["target vdd is measured to be ","measured target vdd: ","measured target vdd = ","measured vdd: ","measured vdd = "].iter().find_map(|marker|number_after(&l,marker))
 }).last()
}
fn validate_reported_vdd(output:&str)->R<()>{
 // A missing numeric measurement is not evidence of good or bad VDD.
 // Explicit out-of-policy measurements are always a blocker.
 for line in output.lines(){if let Some(v)=measured_vdd(line){if !(4.75..=5.25).contains(&v){return Err(format!("Programmer-reported measured VDD {v:.3} V outside 4.75–5.25 V lab policy. Stop and inspect power. No success asserted."));}}}
 Ok(())
}
pub fn electrical_check(req:&Request)->R<Option<String>>{
 if !req.wiring{return Err("Confirm ICSP, common ground, only one power source and no competing IPE client.".into());}
 if req.tool_power{
  if req.tool!="PK3"{return Err("Tool-supplied power is currently qualified for PICkit 3 only.".into());}
  if !req.low_load{return Err("PICkit power requires isolated low-current target; disconnect LCD/backlight, motors and external supplies. Confirm load below 30 mA (RS Code policy <=20 mA).".into());}
  let v=req.setpoint.trim().replace(',',".").parse::<f32>().map_err(|_|"Enter requested PICkit voltage")?;
  if !v.is_finite()||!(4.75..=5.0).contains(&v){return Err("PICkit requested voltage must be 4.75–5.00 V for this 5 V lab profile.".into());}
  // IPECMD/PICkit manages target power and performs its own voltage checks.
  // A manual reading is optional for probe power; if supplied it must be valid.
  // The tool setpoint is never substituted for a measurement.
  if !req.voltage.trim().is_empty(){
   let measured=req.voltage.trim().replace(',',".").parse::<f32>().map_err(|_|"Optional measured VDD is invalid; clear the entry or enter a real measurement")?;
   if !measured.is_finite()||!(4.75..=5.25).contains(&measured)||(measured-v).abs()>0.25{return Err("Measured VDD must be 4.75–5.25 V and within 0.25 V of setpoint; use external supply if unstable.".into());}
  }
  Ok(Some(format!("-W{v:.2}")))
 }else{
  let v=req.voltage.trim().replace(',',".").parse::<f32>().map_err(|_|"Enter measured target voltage")?;
  if !v.is_finite()||!(4.75..=5.25).contains(&v){return Err("External 5 V lab policy: measure 4.75–5.25 V.".into());}
  Ok(None)
 }
}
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
fn invoke(exe:&Path,args:&[String],limit:Duration,tx:&Sender<Event>)->R<Output>{
 let dir=tempfile::tempdir().map_err(|e|e.to_string())?;let stdout=dir.path().join("out.txt");let stderr=dir.path().join("err.txt");
 let out=fs::File::create(&stdout).map_err(|e|e.to_string())?;let err=fs::File::create(&stderr).map_err(|e|e.to_string())?;
 let (program,actual)=launch_spec(exe,args)?;
 let mut cmd=Command::new(program);cmd.args(actual).stdin(Stdio::null()).stdout(Stdio::from(out)).stderr(Stdio::from(err));
 if let Some(parent)=exe.parent(){cmd.current_dir(conventional_path(parent));}
 #[cfg(windows)] {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 let mut child=cmd.spawn().map_err(|e|format!("IPECMD launch failed: {e}"))?;let start=Instant::now();let mut last_live=String::new();let mut last_poll=Instant::now();
 loop{match child.try_wait(){
  Ok(Some(status))=>{let a=read_limited(fs::File::open(&stdout).map_err(|e|e.to_string())?)?;let b=read_limited(fs::File::open(&stderr).map_err(|e|e.to_string())?)?;return Ok(Output{success:status.success(),code:status.code(),text:format!("{a}\n{b}")});},
  Ok(None) if start.elapsed()<limit=>{if last_poll.elapsed()>=Duration::from_millis(500){last_poll=Instant::now();let a=fs::File::open(&stdout).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();let b=fs::File::open(&stderr).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();let combined=format!("{a}\n{b}");let tail:String=combined.chars().rev().take(16000).collect::<Vec<_>>().into_iter().rev().collect();if tail!=last_live{last_live=tail.clone();let _=tx.send(Event::Live(tail));}}std::thread::sleep(Duration::from_millis(100));},
  Ok(None)=>{let _=child.kill();let _=child.wait();let partial=fs::File::open(&stdout).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();let errors=fs::File::open(&stderr).ok().and_then(|f|read_limited(f).ok()).unwrap_or_default();return Err(format!("Timeout after {} s. IPECMD stopped; child tool/target state may be unknown. Do not retry automatically; close tools, safely inspect power and reconnect.\nPartial output:\n{partial}\n{errors}",limit.as_secs()));},
  Err(e)=>{let _=child.kill();let _=child.wait();return Err(format!("IPECMD wait error: {e}; state unknown."));}
 }}
}
fn phase(tx:&Sender<Event>,p:Phase,passed:bool){let _=tx.send(Event::Phase(p,passed));}
fn evidence(tx:&Sender<Event>,e:Evidence){let _=tx.send(Event::Evidence(e));}
fn append(log:&mut String,tx:&Sender<Event>,msg:&str){log.push_str(msg);log.push('\n');let _=tx.send(Event::Progress(msg.to_owned()));}
fn run_step(exe:&Path,args:Vec<String>,seconds:u64,label:&str,log:&mut String,tx:&Sender<Event>)->R<Output>{
 let (program,actual)=launch_spec(exe,&args)?;
 append(log,tx,&format!("=== {label} ===\n{program:?} {actual:?}"));
 let _=tx.send(Event::Live(String::new()));let out=invoke(exe,&args,Duration::from_secs(seconds),tx)?;let _=tx.send(Event::Live(String::new()));
 append(log,tx,&format!("Exit {:?}{}\n{}",out.code,if access_violation(out.code){" (Windows 0xC0000005 ACCESS_VIOLATION)"}else{""},out.text));Ok(out)
}
fn require_clean(o:&Output)->R<()>{
 if let Some(reason)=power_error(&o.text){return Err(reason);}
 validate_reported_vdd(&o.text)?;
 if let Some((title,advice))=fail_reason(&o.text){return Err(format!("{title}: {advice}"));}
 if !o.success{return Err(format!("IPECMD exit {:?}; inspect output. No operation success asserted.",o.code));}Ok(())
}
// IPECMD 6.20 returns 50 for informational tool listing, even when a tool is present.
// Accept only the exact documented IPE invalid-ID warning for all-zero/all-one
// reads. Do not suppress any wrong-model or unrelated communication/power fault.
fn unreadable_id_only(output:&str,preflight:bool)->Option<String>{
 let mut warning=false;let mut rest=String::new();
 for line in output.lines(){
  let l=line.trim().to_ascii_lowercase();
  if ["0x0","0x0000","0x3fff"].iter().any(|id|l==format!("target device id ({id}) is an invalid device id. please check your connections to the target device.")){
   warning=true;continue;
  }
  if preflight&&l=="operation failed"{continue;}
  if (l.contains("device id")||l.contains("deviceid")||l.starts_with("target device "))&&!l.contains("revision"){return None;}
  rest.push_str(line);rest.push('\n');
 }
 if !warning||power_error(output).is_some()||fail_reason(&rest).is_some()||rest.to_ascii_lowercase().contains("could not detect target voltage"){return None;}
 Some(rest)
}
fn experimental_clean(o:&Output,target:&str)->R<()>{
 if let Some(rest)=unreadable_id_only(&o.text,false){
  let filtered=Output{success:o.success,code:o.code,text:rest};return require_clean(&filtered);
 }
 require_clean(o)?;
 // Any positive identity evidence must still agree with the selected model.
 if o.text.lines().any(|line|{let l=line.to_ascii_lowercase();(l.contains("device id")&&!l.contains("revision")&&!l.contains("expected"))||l.trim().starts_with("target device ")&&l.trim().ends_with(" found.")}){
  identity_evidence(&o.text,target)?;
 }
 Ok(())
}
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
 let mut exe=checked_exe(&req.exe)?;
 if !["PK3","PK4","PK5"].contains(&req.tool.as_str()){return Err("Unsupported programmer selection".into());}
 expected_id(&req.target)?;
 let mut snapshot=None;
 if matches!(req.mode,Mode::Program|Mode::Verify){
  phase(tx,Phase::Hex,false);
  let hex=req.hex.as_deref().ok_or("Build and export native HEX first")?;
  let stats=validate_hex(hex,&req.target)?;
  let count=stats.split_whitespace().next().and_then(|n|n.parse::<usize>().ok()).ok_or("Validated HEX word count unavailable")?;
  append(log,tx,&format!("HEX: {stats}"));evidence(tx,Evidence::HexWords(count));phase(tx,Phase::Hex,true);
  let dir=tempfile::tempdir().map_err(|e|e.to_string())?;let p=dir.path().join("firmware.hex");fs::write(&p,hex).map_err(|e|e.to_string())?;snapshot=Some((dir,p));
 }
 let power_arg=if req.mode!=Mode::Discover{
  phase(tx,Phase::Power,false);
  let arg=electrical_check(&req)?;
  if req.mode.writes()&&!req.confirmed{return Err("Explicit write/erase authorization required".into());}
  if let Some(flag)=&arg{append(log,tx,&format!("PICkit 3 power requested: {flag}; isolated <=20 mA target attested. IPECMD-managed voltage protection active; manual reading {}. No independent continuous voltage measurement.",if req.voltage.trim().is_empty(){"not supplied".into()}else{format!("supplied by operator: {:?}",req.voltage)}));}
  else{append(log,tx,&format!("External supply; MANUAL measured VDD entry {:?}. Not an automatic measurement.",req.voltage));}
  phase(tx,Phase::Power,true);arg
 }else{None};
 phase(tx,Phase::Cli,false);
 let mut help=step(&exe,vec!["-?".into()],45,"Installed CLI help",log,tx)?;
 // A slash retry is useful for old syntax, not a native access violation.
 if !usable_help(&help)&&!access_violation(help.code){help=step(&exe,vec!["/?".into()],45,"Legacy CLI help",log,tx)?;}
 if !usable_help(&help){
  append(log,tx,&help_failure(&help));
  if let Some(jar)=matching_jar(&exe){
   append(log,tx,"Native help unavailable; trying same-installation IPECMD JAR with bundled Java. No target contacted.");
   let jhelp=step(&jar,vec!["-?".into()],60,"Bundled Java IPECMD help",log,tx)?;
   if !usable_help(&jhelp){return Err(format!("Native and Java CLI help failed. {}",help_failure(&jhelp)));}
   exe=jar;help=jhelp;
  }else{return Err(format!("{} Matching IPECMD JAR/bundled Java pair not found.",help_failure(&help)));}
 }
 append(log,tx,&format!("Selected IPECMD backend: {}",if exe.extension().is_some_and(|x|x.to_string_lossy().eq_ignore_ascii_case("jar")){"bundled Java"}else{"native executable"}));
 let banner=banner_version(&help.text);let folder=path_version(&exe).or_else(||path_version(&req.exe));
 if banner.is_some()&&folder.is_some()&&banner!=folder{return Err("IPECMD version banner and installation folder disagree; choose a consistent official installation.".into());}
 let version=banner.or(folder);
 if req.tool=="PK3"{
  match version{Some((a,b)) if ((3,10)..=(6,20)).contains(&(a,b))=>{},Some((a,b))=>return Err(format!("PICkit 3 unsupported by IPE {a}.{b}; install 6.20 or a compatible older version.")),None=>return Err("Cannot establish PICkit 3 compatible IPE version; select an official MPLAB X IPE 3.10–6.20 installation.".into())}
 }
 let legacy=req.tool=="PK3"&&version.is_some_and(|v|v<(6,20));
 let native_ov=has_option(&help.text,"OV");
 let identity_flag=if req.mode==Mode::Discover{"-I"}else{identity_option(&help.text,legacy)?};
 append(log,tx,&format!("IPE version evidence: {:?} (CLI banner, or installation folder inference); profile: {}; identity: {}; OV: {}",version,if legacy{"legacy PK3"}else{"standard"},identity_flag,native_ov));
 if req.mode!=Mode::Discover{
  if power_arg.is_some()&&!supports_probe_power(&help.text,version){return Err("Installed IPECMD does not document PICkit power-from-tool W semantics; use external regulated power or a compatible IPE installation.".into());}
  for opt in ["P","T"]{if !has_option(&help.text,opt){return Err(format!("CLI help does not advertise {opt}; refusing target operation."));}}
  let needed=match req.mode{Mode::Program=>Some("M"),Mode::Verify=>Some("Y"),Mode::Erase=>Some("E"),Mode::Read=>Some("G"),Mode::BlankCheck=>Some("C"),_=>None};
  if let Some(opt)=needed{if !has_option(&help.text,opt){return Err(format!("CLI help does not advertise {opt}."));}}
  if matches!(req.mode,Mode::Program|Mode::Verify)&&!has_option(&help.text,"F"){return Err("CLI lacks HEX file option; operation blocked.".into());}
  if req.mode==Mode::Program&&!native_ov&&!legacy{return Err("CLI lacks OV device ID verification before program; programming blocked.".into());}
  if req.mode==Mode::Program&&!has_option(&help.text,"Y"){return Err("CLI lacks verify option; programming blocked.".into());}
  if req.release&&!has_option(&help.text,"OL"){append(log,tx,"Installed CLI lacks OL; reset release omitted. Disconnect the programmer and cycle target power manually after verified programming.");}
 }
 phase(tx,Phase::Cli,true);phase(tx,Phase::Usb,false);
 let discovery=step(&exe,vec!["-T".into()],30,"USB programmer discovery",log,tx)?;
 let serial=discovery_serial(&discovery,&req.tool)?;
 let default_identity=serial.eq_ignore_ascii_case("DEFAULT_PK3");
 append(log,tx,&format!("Selected programmer: {} identity {}{}",req.tool,serial,if default_identity{" (default identity, not unique; single listed tool only)"}else{""}));
 evidence(tx,Evidence::Programmer(serial.clone()));phase(tx,Phase::Usb,true);
 if req.mode==Mode::Discover{return Ok("Programmer discovered; target not contacted.".into());}
 let mut common=vec![format!("-P{}",req.target.trim_start_matches("pic").to_ascii_uppercase()),format!("-TP{}",req.tool)];
 if !default_identity{common.push(format!("-TS{serial}"));}
 if let Some(flag)=power_arg{common.push(flag);}
 phase(tx,Phase::Identity,false);
 let mut args=common.clone();
 // Old IPECMD may only expose a connect or read command; these do not write.
 let id_dir=if identity_flag=="-GF"{Some(tempfile::tempdir().map_err(|e|e.to_string())?)}else{None};
 if let Some(dir)=&id_dir{args.push(format!("-GF{}",dir.path().join("identity-read.hex").display()));}else{args.push(identity_flag.into());}
 let id=step(&exe,args,120,"Read physical Device ID (no memory write requested)",log,tx)?;
 let mut experimental=false;
 if req.mode==Mode::Program&&req.experimental_id&&req.confirmed&&identity_flag=="-I"&&(id.success||id.code==Some(1))&&unreadable_id_only(&id.text,true).is_some(){
  experimental=true;
  append(log,tx,"EXPERIMENTAL: physical ID unreadable; operator authorized one write attempt without -OV. Identity is NOT verified. No reset release.");
 }else{
  require_clean(&id)?;
  let identity=identity_evidence(&id.text,&req.target)?;append(log,tx,&identity);evidence(tx,Evidence::Identity(identity));phase(tx,Phase::Identity,true);
 }
 if req.mode==Mode::Diagnose{return Ok(if req.tool_power{"Programmer and device ID passed. No memory write requested. PICkit/IPECMD manages target power; no independent numeric VDD measurement is implied. Manual measurement optional.".into()}else{"Programmer and device ID passed. No memory write requested. External supply measurement is operator-reported.".into()});}
 if req.mode==Mode::Read{
  phase(tx,Phase::Read,false);
  let dir=tempfile::tempdir().map_err(|e|e.to_string())?;
  let path=dir.path().join("readback.hex");let mut args=common;
  args.push(format!("-GF{}",path.display()));
  let o=step(&exe,args,120,"Read target into HEX (no memory write requested)",log,tx)?;require_clean(&o)?;
  let lower=o.text.to_ascii_lowercase();
  if ["read failed","read unsuccessful","failed to read","read error","code protected","code protection enabled","read not completed"].iter().any(|x|lower.contains(x)){return Err("Read failure or code protection reported.".into());}
  if !o.text.lines().any(|l|l.trim().eq_ignore_ascii_case("Operation Succeeded")||l.trim().eq_ignore_ascii_case("Read Succeeded.")||l.trim().eq_ignore_ascii_case("Read successful.")){return Err("Read result lacks explicit success evidence.".into());}
  let image=crate::memory_tools::Image::load(&path,&req.target)?;
  if !image.bytes.keys().any(|a|*a<(rustpic::device_info(&req.target).unwrap().flash_words*2) as u32){return Err("Readback contains no program memory data.".into());}
  append(log,tx,&format!("Readback validated: {} address bytes. Completeness and code-protection state not independently verified.",image.bytes.len()));
  evidence(tx,Evidence::MemoryRead(image));phase(tx,Phase::Read,true);
  return Ok("Target read reported successful; HEX checksum validated. Backup completeness not independently proven.".into());
 }
 if req.mode==Mode::BlankCheck{
  phase(tx,Phase::BlankCheck,false);
  let mut args=common;args.push("-C".into());
  let o=step(&exe,args,120,"Blank check (no memory write requested)",log,tx)?;require_clean(&o)?;
  let lower=o.text.to_ascii_lowercase();
  if lower.contains("not blank")||lower.contains("blank check failed")||lower.contains("blank check unsuccessful"){return Err("Target reported not blank or blank check failed. No erase requested.".into());}
  if !o.text.lines().any(|l|matches!(l.trim().to_ascii_lowercase().as_str(),"blank check successful"|"blank check successful."|"blank check succeeded"|"blank check succeeded."|"device is blank"|"device is blank."|"device blank check passed"|"blank check passed."|"blank check passed")){return Err("Blank check result ambiguous; no blank status asserted.".into());}
  phase(tx,Phase::BlankCheck,true);return Ok("Blank check reported successful; no erase requested.".into());
 }
 // No write for ambiguous or stale images; write the immutable session copy.
 if req.mode==Mode::Erase{
  phase(tx,Phase::Erase,false);
  let mut args=common;args.push("-E".into());let o=step(&exe,args,180,"Explicit erase",log,tx)?;require_clean(&o)?;
  if !markers(&o.text,Mode::Erase){return Err("Erase result not confirmed by explicit tool success marker. State unknown.".into());}
  phase(tx,Phase::Erase,true);
  return Ok("Erase reported successful; blank check not performed.".into());
 }
 let (_,path)=snapshot.as_ref().ok_or("Missing firmware snapshot")?;
 let mut args=common.clone();args.push(format!("-F{}",path.display()));
 if req.mode==Mode::Program{
  phase(tx,Phase::Program,false);
  if !experimental&&native_ov{args.push("-OV".into());}else if !experimental{append(log,tx,"Legacy CLI lacks OV; explicit physical identity preflight passed. Independent verification and fresh post-verify identity are required.");}args.push("-M".into());
  let o=step(&exe,args,180,if experimental{"Experimental write attempt (identity unverified; may erase flash and EEPROM)"}else{"Program (may erase flash and EEPROM)"},log,tx)?;
  if experimental{experimental_clean(&o,&req.target)?;}else{require_clean(&o)?;}
  if !markers(&o.text,Mode::Program){return Err("Programming result ambiguous; separate verification not started. Inspect output.".into());}
  if o.text.lines().any(|l|l.trim().eq_ignore_ascii_case("Device Erased...")){phase(tx,Phase::Erase,true);}
  phase(tx,Phase::Program,true);
 }
 phase(tx,Phase::Verify,false);
 let mut args=common;args.push(format!("-F{}",path.display()));args.push("-Y".into());if req.release&&!experimental&&native_ov&&has_option(&help.text,"OL"){args.push("-OL".into());evidence(tx,Evidence::ResetRequested);}
 let o=step(&exe,args,120,"Independent memory verification",log,tx)?;if experimental{experimental_clean(&o,&req.target)?;}else{require_clean(&o)?;}
 if !markers(&o.text,Mode::Verify){return Err("No explicit verification success marker; target state unknown. Do not claim verified.".into());}
 if o.text.lines().any(|l|l.trim().eq_ignore_ascii_case("configuration memory")){evidence(tx,Evidence::ConfigVerified);}
 // In legacy mode without native OV, recheck physical identity before
 // declaring the independent memory verification successful.
 if req.mode==Mode::Program&&!experimental&&!native_ov{
  let mut args=vec![format!("-P{}",req.target.trim_start_matches("pic").to_ascii_uppercase()),format!("-TP{}",req.tool)];
  if !default_identity{args.push(format!("-TS{serial}"));}
  if req.tool_power{args.push(format!("-W{:.2}",req.setpoint.trim().replace(',',".").parse::<f32>().map_err(|_|"Invalid setpoint")?));}
  if let Some(dir)=&id_dir{args.push(format!("-GF{}",dir.path().join("post-verify-read.hex").display()));}else{args.push(identity_flag.into());}
  let after=step(&exe,args,120,"Legacy post-verify physical identity (read only)",log,tx)?;require_clean(&after)?;
  let identity=identity_evidence(&after.text,&req.target)?;append(log,tx,&identity);
 }
 phase(tx,Phase::Verify,true);
 if experimental{return Err("Experimental write and verify reported by IPECMD; physical identity unverified. Firmware validity and runtime are NOT established.".into());}
 Ok(if req.mode==Mode::Program{"Program and independent verification reported successful; runtime test still required.".into()}else{"Verification reported successful; runtime not tested.".into()})
}
pub fn start(req:Request)->Job{
 let (tx,rx)=mpsc::channel();let job_mode=req.mode;std::thread::spawn(move||{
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
 });Job{rx,mode:job_mode}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn real_compiler_hex_all_profiles(){for d in rustpic::DEVICES{let b=rustpic::build("fn main(){loop{gpio_high();delay_ms(10);gpio_low();delay_ms(10);}}",d.id,4_000_000).unwrap();assert!(validate_hex(&b.hex,d.id).is_ok());assert!(expected_id(d.id).is_ok());}}
 #[test]fn hex_rejects_corruption(){let b=rustpic::build("fn main(){loop{}}","pic16f887",4_000_000).unwrap();assert!(validate_hex(&b.hex.replace(":00000001FF",":0000000100"),"pic16f887").is_err());assert!(validate_hex(&b.hex.replace(":00000001FF",""),"pic16f887").is_err());assert!(validate_hex(&b.hex,"pic16f877a").is_err());}
 #[test]fn detection_and_id(){assert_eq!(selected_serial("1 PICkit3 S.No : BUR1234567","PK3").unwrap(),"BUR1234567");assert!(selected_serial("1 PICkit3 S.No : A123\n2 PICkit3 S.No : B123","PK3").is_err());assert!(selected_serial("No tools found","PK3").is_err());assert_eq!(actual_id("Target Device ID: 0x2083").unwrap()&0x3fe0,expected_id("pic16f887").unwrap());assert!(actual_id("Invalid Device ID 0x0000").is_err());assert!(actual_id("Expected Device ID: 0x2080").is_err());assert!(actual_id("Device ID: 0x2081\nDevice ID: 0x2061").is_err());}
 #[test]fn windows_launcher_path_and_crash(){
  assert_eq!(conventional_path(Path::new(r"\\?\C:\Program Files (x86)\Microchip\MPLABX\v3.10\mplab_ipe\ipecmd.exe")),PathBuf::from(r"C:\Program Files (x86)\Microchip\MPLABX\v3.10\mplab_ipe\ipecmd.exe"));
  assert_eq!(conventional_path(Path::new(r"\\?\UNC\server\share\ipe.exe")),PathBuf::from(r"\\server\share\ipe.exe"));
  assert!(access_violation(Some(-1073741819)));
  assert!(!access_violation(Some(1)));
  let crash=Output{success:false,code:Some(-1073741819),text:String::new()};
  assert!(!usable_help(&crash));assert!(help_failure(&crash).contains("0xC0000005"));
 }
 #[test]fn bundled_java_fallback_before_usb(){
  let d=tempfile::tempdir().unwrap();let root=d.path().join("v3.10");let folder=root.join("mplab_ipe");let exe=folder.join("ipecmd.exe");let jar=folder.join("ipecmd.jar");let java=root.join("sys/java/jre1.8.0_45/bin/java.exe");
  fs::create_dir_all(&folder).unwrap();fs::create_dir_all(java.parent().unwrap()).unwrap();
  for path in [&exe,&jar,&java]{fs::write(path,b"mock").unwrap();}
  let req=Request{exe:exe.clone(),tool:"PK3".into(),target:"pic16f887".into(),mode:Mode::Discover,hex:None,voltage:String::new(),tool_power:false,setpoint:"4.75".into(),low_load:false,wiring:false,confirmed:false,release:false,experimental_id:false};
  let (tx,_rx)=mpsc::channel();let mut log=String::new();let mut calls=Vec::new();
  let result=run_request_with(req.clone(),&mut log,&tx,|path,args,_,_,_,_|{
   calls.push((path.to_path_buf(),args.clone()));
   Ok(match calls.len(){
    1=>Output{success:false,code:Some(-1073741819),text:String::new()},
    2=>Output{success:true,code:Some(0),text:"IPECMD COMMAND LINE HELP\nVersion v3.10\nT P = Tool Selection\nP<part> Part Selection".into()},
    3=>Output{success:true,code:Some(0),text:"1 PICkit3 S.No : BUR1234567".into()},
    _=>panic!("unexpected call")
   })
  });
  assert!(result.is_ok(),"{result:?}");assert_eq!(calls.len(),3);
  assert!(calls[0].0.ends_with("ipecmd.exe"));assert!(calls[1].0.ends_with("ipecmd.jar"));assert_eq!(calls[1].1,vec!["-?".to_string()]);assert_eq!(calls[2].0,calls[1].0);assert_eq!(calls[2].1,vec!["-T".to_string()]);
  let (j,args)=launch_spec(&calls[1].0,&["-T".into()]).unwrap();assert!(j.ends_with("java.exe"));assert_eq!(args[0],"-jar");assert!(args[1].ends_with("ipecmd.jar"));assert_eq!(args[2],"-T");
  fs::remove_file(&java).unwrap();
  let mut count=0;let result=run_request_with(req,&mut log,&tx,|_,_,_,_,_,_|{count+=1;Ok(Output{success:false,code:Some(-1073741819),text:String::new()})});
  assert_eq!(count,1);assert!(result.unwrap_err().contains("0xC0000005"));
 }
 #[test]fn legacy_version_and_help_parsing(){
  assert_eq!(path_version(Path::new("Microchip/MPLABX/v 3.10/mplab_ipe/ipecmd.exe")),Some((3,10)));
  assert_eq!(path_version(Path::new("Microchip/MPLABX/V3.10.1/mplab_ipe/ipecmd.exe")),Some((3,10)));
  assert_eq!(banner_version("MPLABComm USB Version: 3.47\nFirmware Suite Version: 01.56.09\nVersion v3.10"),Some((3,10)));
  assert_eq!(banner_version("MPLABComm USB Version: 3.47"),None);
  assert!(has_option("/W<voltage> Power target from tool","W"));
  assert!(!has_option("OV Verify Device ID","O"));
 }
 #[test]fn fails_closed(){assert!(fail_reason("Program Succeeded.\nVerify failed").is_some());assert!(fail_reason("Connection Failed.").is_some());assert!(!markers("Operation Succeeded.",Mode::Verify));assert!(markers("Verify Succeeded.",Mode::Verify));assert_eq!(banner_version("IPECMD COMMAND LINE HELP\nVersion v6.20"),Some((6,20)));assert!(has_option(" M<memory region> Program Device","M"));assert!(has_option(" T P = Tool Selection","T"));assert!(!has_option("Not supported","Y"));}

 #[test]fn mock_program_sequence_and_guards(){
  let dir=tempfile::tempdir().unwrap();
  let exe=dir.path().join("ipecmd.exe");fs::write(&exe,b"mock").unwrap();
  let build=rustpic::build("fn main(){loop{gpio_high();delay_ms(10);gpio_low();delay_ms(10);}}","pic16f887",4_000_000).unwrap();
  let req=Request{exe,tool:"PK3".into(),target:"pic16f887".into(),mode:Mode::Program,hex:Some(build.hex),voltage:"5.00".into(),tool_power:false,setpoint:"4.75".into(),low_load:false,wiring:true,confirmed:true,release:false,experimental_id:false};
  let help="IPECMD COMMAND LINE HELP\nVersion v6.20\nT P = tool\nI Display Device ID\nP<part> Part\nF<file> Hex\nM<memory> Program\nY<memory> Verify\nE Erase\nOL Release\nOV Verify Device ID before program\nW Power target from tool";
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
  let invalid="Target Device ID (0x0) is an Invalid Device ID. Please check your connections to the Target Device.";
  let (r,calls)=case(req.clone(),vec![help,discovery,invalid]);assert!(r.is_err());assert_eq!(calls.len(),3);
  let mut experimental=req.clone();experimental.experimental_id=true;
  let (r,calls)=case(experimental.clone(),vec![help,discovery,invalid,"Program Succeeded.","Verify Succeeded."]);assert!(r.unwrap_err().contains("physical identity unverified"));assert_eq!(calls.len(),5);assert!(!calls[3].contains(&"-OV".into()));assert!(calls[3].contains(&"-M".into()));assert!(calls[4].contains(&"-Y".into()));
  let (r,calls)=case(experimental.clone(),vec![help,discovery,"Device ID: 0x2061"]);assert!(r.is_err());assert_eq!(calls.len(),3);
  let mixed=format!("{invalid}\nMeasured VDD: 4.625 V");
  let (r,calls)=case(experimental.clone(),vec![help,discovery,&mixed]);assert!(r.is_err());assert_eq!(calls.len(),3);
  let mixed=format!("{invalid}\nConnection Failed.");
  let (r,calls)=case(experimental.clone(),vec![help,discovery,&mixed]);assert!(r.is_err());assert_eq!(calls.len(),3);
  let (r,calls)=case(experimental.clone(),vec![help,discovery,invalid,"Operation Failed."]);assert!(r.is_err());assert_eq!(calls.len(),4);
  experimental.release=true;
  let warning_success=format!("{invalid}\nProgram Succeeded.");
  let (r,calls)=case(experimental,vec![help,discovery,invalid,&warning_success,"Verify Succeeded."]);assert!(r.is_err());assert_eq!(calls.len(),5);assert!(!calls[4].contains(&"-OL".into()));
  // Legacy 3.10 mock capability table: no OV, with explicit W semantics.
  let legacy_help=help.replace("6.20","3.10").replace("OV Verify Device ID before program\n","");
  let (r,calls)=case(req.clone(),vec![&legacy_help,discovery,"Device ID: 0x2083","Program Succeeded.","Verify Succeeded.","Device ID: 0x2083"]);assert!(r.is_ok(),"{r:?}");assert_eq!(calls.len(),6);assert!(!calls[3].contains(&"-OV".into()));assert!(calls[5].contains(&"-I".into()));
  let (r,calls)=case(req.clone(),vec![&legacy_help,discovery,"Device ID: 0x2061"]);assert!(r.is_err());assert_eq!(calls.len(),3);
  let (r,calls)=case(req.clone(),vec![&legacy_help,discovery,"Device ID: 0x2083","Program Succeeded.","Verify Succeeded.","Device ID: 0x2061"]);assert!(r.is_err());assert_eq!(calls.len(),6);
  let mut legacy_probe=req.clone();legacy_probe.tool_power=true;legacy_probe.low_load=true;legacy_probe.voltage.clear();legacy_probe.mode=Mode::Diagnose;
  let (r,calls)=case(legacy_probe.clone(),vec![&legacy_help,discovery,"Device ID: 0x2083"]);assert!(r.is_ok(),"{r:?}");assert!(calls[2].contains(&"-W4.75".into()));
  let old_connect=legacy_help.replace("I Display Device ID","OK Just Connect");
  let (r,calls)=case(legacy_probe.clone(),vec![&old_connect,discovery,"Device ID: 0x2083"]);assert!(r.is_ok(),"{r:?}");assert!(calls[2].contains(&"-OK".into()));
  let ambiguous=legacy_help.replace("W Power target from tool","W Externally power target Power from PM3");
  let (r,calls)=case(legacy_probe,vec![&ambiguous]);assert!(r.is_err());assert_eq!(calls.len(),1);
  let old_read=legacy_help.replace("I Display Device ID","G<Type><range/path> Read functions");
  let mut diag=req.clone();diag.mode=Mode::Diagnose;
  let (r,calls)=case(diag,vec![&old_read,discovery,"Device ID: 0x2083"]);assert!(r.is_ok(),"{r:?}");assert!(calls[2].iter().any(|a|a.starts_with("-GF")));
  let mut wrong=req.clone();wrong.voltage="3.3".into();let (r,calls)=case(wrong,vec![]);assert!(r.is_err());assert!(calls.is_empty());
  let mut denied=req.clone();denied.confirmed=false;let (r,calls)=case(denied,vec![]);assert!(r.is_err());assert!(calls.is_empty());
  let (r,calls)=case(req.clone(),vec![&help.replace("6.20","6.30")]);assert!(r.is_err());assert_eq!(calls.len(),1);
  let (r,calls)=case(req.clone(),vec![help,"1 PICkit3 S.No : BUR123\n2 PICkit3 S.No : BUR456"]);assert!(r.is_err());assert_eq!(calls.len(),2);
  let mut probe=req.clone();probe.tool_power=true;probe.low_load=true;probe.mode=Mode::Diagnose;probe.voltage.clear();
  let (r,calls)=case(probe.clone(),vec![help,discovery,"Device ID: 0x2083"]);assert!(r.is_ok(),"{r:?}");assert_eq!(calls.len(),3);assert!(calls[2].contains(&"-W4.75".into()));
  let (r,calls)=case(probe.clone(),vec![help,discovery,"PICkit 3 is trying to supply 5,000000 volts from the USB port, but the target VDD is measured to be 4,625000 volts.\nConnection Failed."]);assert!(r.unwrap_err().contains("4.625 V"));assert_eq!(calls.len(),3);
  probe.mode=Mode::Program;
  let physical="Programmer to target power is enabled - VDD = 4,750000 volts.\nTarget device PIC16F887 found.\nDevice Revision ID = 2\nOperation Succeeded";
  let (r,calls)=case(probe.clone(),vec![help,discovery,physical,"Program Succeeded.","Verify Succeeded."]);assert!(r.is_ok(),"{r:?}");assert_eq!(calls.len(),5);assert!(calls[3].contains(&"-OV".into()));
  assert!(calls[2..].iter().all(|a|a.contains(&"-W4.75".into())));
  let fault="PICkit 3 is trying to supply 5,000000 volts from the USB port, but the target VDD is measured to be 4,625000 volts.\nConnection Failed.";
  let (r,calls)=case(probe.clone(),vec![help,discovery,fault]);assert!(r.is_err());assert_eq!(calls.len(),3);assert!(!calls.iter().flatten().any(|a|a=="-M"));
  let (r,calls)=case(probe.clone(),vec![help,discovery,physical,"Program Succeeded.",fault]);assert!(r.is_err());assert_eq!(calls.len(),5);
  let (r,calls)=case(probe.clone(),vec![help,discovery,physical,"Measured VDD: 4.625 V\nProgram Succeeded."]);assert!(r.is_err());assert_eq!(calls.len(),4);
  let mut read=probe.clone();read.mode=Mode::Verify;let (r,calls)=case(read,vec![help,discovery,physical,"Verify Succeeded."]);assert!(r.is_ok());assert_eq!(calls.len(),4);
  let mut external=req.clone();external.voltage.clear();let (r,calls)=case(external,vec![]);assert!(r.is_err());assert!(calls.is_empty());
  probe.voltage="4.625".into();let (r,calls)=case(probe.clone(),vec![]);assert!(r.is_err());assert!(calls.is_empty());
  probe.voltage="4.80".into();let (r,calls)=case(probe.clone(),vec![help,discovery,"Device ID: 0x2083","Program Succeeded.","Verify Succeeded."]);assert!(r.is_ok(),"{r:?}");assert!(calls[2..].iter().all(|args|args.contains(&"-W4.75".into())));
  probe.low_load=false;let (r,calls)=case(probe,vec![]);assert!(r.is_err());assert!(calls.is_empty());
 }

 #[test]fn voltage_fault_parser(){
  let log="PICkit 3 is trying to supply 5,000000 volts from the USB port, but the target VDD is measured to be 4,625000 volts. This could be due to the USB port power capabilities or the target circuitry affecting the measured VDD.\nThe target circuit may require more power than the debug tool can provide.\nConnection Failed.\nVerify failed";
  let v=voltage_mismatch(log).unwrap();assert_eq!(v.requested,5.0);assert_eq!(v.measured,4.625);assert!(v.description().contains("+0.375 V"));assert!(v.description().contains("+7.5%"));
  assert!(power_error(log).is_some());assert!(require_clean(&Output{success:true,code:Some(0),text:format!("Verify Succeeded.\n{log}")}).is_err());
  assert_eq!(voltage_mismatch(&log.replace(',',".")),Some(v));
  assert!(voltage_mismatch("Programmer to target power is enabled - VDD = 5.000000 volts.").is_none());
  assert!(power_error("The target circuit may require more power than the debug tool can provide.").is_some());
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

 #[test]fn measured_vdd_evidence_and_multiple_faults(){
  let log="PICkit 3 is trying to supply 5,000000 volts from the USB port, but the target VDD is measured to be 4,625000 volts.\nConnection Failed.\nVerify failed";
  assert_eq!(measured_vdd(log),Some(4.625));
  let f=diagnostic_findings(log);assert!(f.iter().any(|x|x.category=="Target power / VDD"));assert!(f.iter().any(|x|x.category=="Connection/USB error"));assert!(f.iter().any(|x|x.category=="Verify failed"));
  assert_eq!(measured_vdd("Programmer to target power is enabled - VDD = 5.000000 volts."),None);
  assert_eq!(measured_vdd("Measured target VDD: 4,98 V"),Some(4.98));
  assert!(require_clean(&Output{success:true,code:Some(0),text:"Measured VDD: 4.60 V\nVerify Succeeded.".into()}).is_err());
  assert!(require_clean(&Output{success:true,code:Some(0),text:"Measured VDD: 4.90 V\nVerify Succeeded.".into()}).is_ok());
  assert!(validate_reported_vdd("Measured VDD: 4.60 V\nMeasured VDD: 5.00 V").is_err());
  assert!(diagnostic_findings("No voltage evidence.").is_empty());
 }

 #[test]fn physical_v620_model_and_revision_evidence(){
  let actual="DFP Version Used : PIC16Fxxx_DFP,1.6.156,Microchip\r\nConnecting to MPLAB PICkit 3...\r\nFirmware Suite Version.....01.56.09\r\nProgrammer to target power is enabled - VDD = 4,750000 volts.\r\nTarget device PIC16F887 found.\r\nDevice Revision ID = 2\r\nTarget device PIC16F887 found.\r\nDevice Revision ID = 2\r\nOperation Succeeded\r\n";
  let evidence=identity_evidence(actual,"pic16f887").unwrap();assert!(evidence.contains("revision 2"));assert!(evidence.contains("raw Device ID not reported"));assert!(!evidence.contains("0x2082"));
  assert!(identity_evidence(actual,"pic16f886").is_err());
  assert!(identity_evidence(&actual.replace("Operation Succeeded",""),"pic16f887").is_err());
  assert!(identity_evidence(&actual.replace("Device Revision ID = 2","Device Revision ID = 32"),"pic16f887").is_err());
  assert!(identity_evidence(&format!("{actual}\nDevice Revision ID = 3"),"pic16f887").is_err());
  assert!(identity_evidence(&format!("{actual}\nTarget device PIC16F886 found."),"pic16f887").is_err());
  assert!(identity_evidence(&format!("{actual}\nTarget Device ID: 0x2062"),"pic16f887").is_err());
  assert!(identity_evidence(&format!("{actual}\nTarget Device ID: 0x2083"),"pic16f887").is_err());
  assert!(identity_evidence(&format!("{actual}\nTarget Device ID: 0x2082"),"pic16f887").unwrap().contains("raw ID 0x2082"));
  assert!(identity_evidence(&format!("{actual}\nTarget Device ID: unreadable"),"pic16f887").is_err());
  assert!(identity_evidence("Device Revision ID = 2\nOperation Succeeded","pic16f887").is_err());
  assert!(require_clean(&Output{success:true,code:Some(0),text:format!("{actual}\nConnection Failed.")}).is_err());
  assert!(require_clean(&Output{success:false,code:Some(1),text:actual.into()}).is_err());
  assert!(measured_vdd(actual).is_none());
 }

 #[test]fn read_and_blank_mock_sequences(){
  let dir=tempfile::tempdir().unwrap();let exe=dir.path().join("ipecmd.exe");fs::write(&exe,b"mock").unwrap();
  let req=Request{exe,tool:"PK3".into(),target:"pic16f887".into(),mode:Mode::Read,hex:None,voltage:String::new(),tool_power:true,setpoint:"4.75".into(),low_load:true,wiring:true,confirmed:false,release:false,experimental_id:false};
  let run=|mode:Mode,output:&str,create:bool|{
   let mut r=req.clone();r.mode=mode;let(tx,rx)=mpsc::channel();let mut log=String::new();let mut calls=Vec::new();
   let result=run_request_with(r,&mut log,&tx,|_,args,_,_,_,_|{
    let n=calls.len();calls.push(args.clone());
    let text=match n{0=>"IPECMD COMMAND LINE HELP\nVersion v6.20\nT P = tool\nI Display ID\nP<part> Part\nW Power target from tool\nG<Type><range/path> Read\nC Blank Check",1=>"1 PICkit3 S.No : BUR1234567",2=>"Target device PIC16F887 found.\nDevice Revision ID = 2\nOperation Succeeded",_=>{if create{if let Some(path)=args.iter().find_map(|x|x.strip_prefix("-GF")){fs::write(path,":020000003412B8\n:00000001FF\n").unwrap();}}output}};
    Ok(Output{success:true,code:Some(0),text:text.into()})
   });
   assert!(calls.iter().flatten().all(|x|x!="-M"&&x!="-E"));
   (result,rx.try_iter().any(|e|matches!(e,Event::Evidence(Evidence::MemoryRead(_)))))
  };
  assert!(!Mode::Read.writes()&&!Mode::BlankCheck.writes());
  assert!(run(Mode::Read,"Read Succeeded.",true).1);
  assert!(run(Mode::Read,"Operation Succeeded",false).0.is_err());
  assert!(run(Mode::Read,"Read failed\nOperation Succeeded",true).0.is_err());
  assert!(run(Mode::BlankCheck,"Blank Check successful.",false).0.is_ok());
  assert!(run(Mode::BlankCheck,"Device is not blank.\nOperation Succeeded",false).0.is_err());
  assert!(run(Mode::BlankCheck,"Operation Succeeded",false).0.is_err());
 }
}
