//! Project-local electrical intent, not a SPICE solver or physical wiring detector.
use eframe::egui::{self,Color32};
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet},fs,io::{Read,Write},path::{Path,PathBuf}};
use crate::project::{Project,R};
const JHD:&str=include_str!("../../examples/calculator_jhd/main.rs");
const PCF:&str=include_str!("../../examples/calculator/main.rs");
const BLINK:&str=include_str!("../../examples/blink/main.rs");
const LIMIT:usize=128*1024;
pub const FILE:&str="hardware/schematic.json";
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Profile{Blink,Calculator,Custom}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Lcd{JhdNative,Pcf8574}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Load{pub name:String,pub max_ma:Option<f32>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board{
 pub schema_version:u32,pub target:String,pub profile:Profile,pub clock_hz:u32,
 pub pins:BTreeMap<u8,String>,pub columns:[u8;4],pub rows:[u8;4],
 pub lcd:Lcd,pub lcd_address:u8,pub loads:Vec<Load>,pub external_limit_ma:Option<f32>,
 pub decoupling:bool,pub mclr_pullup:bool,pub i2c_pullups:bool,pub row_pulldowns:bool,
 pub crystal_caps:bool,pub notes:String,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
 pub layout:BTreeMap<String,[f32;2]>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]
 pub extra_components:Vec<crate::custom_circuit::Component>,
}
#[derive(Clone,Debug)]
pub struct Finding{pub error:bool,pub code:&'static str,pub detail:String}
fn finding(out:&mut Vec<Finding>,error:bool,code:&'static str,detail:impl Into<String>){out.push(Finding{error,code,detail:detail.into()});}
pub const PINS:[&str;40]=["MCLR/VPP","RA0","RA1","RA2","RA3","RA4","RA5","RE0","RE1","RE2","VDD","VSS","OSC1","OSC2","RC0","RC1","RC2","RC3/SCL","RD0","RD1","RD2","RD3","RC4/SDA","RC5","RC6/TX","RC7/RX","RD4","RD5","RD6","RD7","VSS","VDD","RB0","RB1","RB2","RB3","RB4","RB5","RB6/PGC","RB7/PGD"];
fn base_pins()->BTreeMap<u8,String>{[(1,"MCLR"),(11,"+5V"),(32,"+5V"),(12,"GND"),(31,"GND"),(13,"XTAL1"),(14,"XTAL2"),(39,"PGC"),(40,"PGD")].into_iter().map(|(p,n)|(p,n.into())).collect()}
impl Board{
 pub fn new(profile:Profile)->Self{
  let mut b=Self{schema_version:1,target:"pic16f887".into(),profile,clock_hz:4_000_000,pins:base_pins(),columns:[19,20,21,22],rows:[27,28,29,30],lcd:Lcd::JhdNative,lcd_address:0x3e,loads:vec![Load{name:"PIC16F887".into(),max_ma:None}],external_limit_ma:None,decoupling:true,mclr_pullup:true,i2c_pullups:true,row_pulldowns:true,crystal_caps:true,layout:BTreeMap::new(),extra_components:Vec::new(),notes:"Design intent only; verify physical wiring and measured current before programming.".into()};
  match profile{Profile::Blink=>{b.pins.insert(19,"LED".into());b.loads.push(Load{name:"LED with series resistor".into(),max_ma:None});},Profile::Calculator=>{b.pins.insert(18,"SCL".into());b.pins.insert(23,"SDA".into());b.loads.push(Load{name:"LCD including backlight".into(),max_ma:None});b.loads.push(Load{name:"Keypad/pull resistors".into(),max_ma:None});b.sync_keypad();},Profile::Custom=>{}}
  b
 }
 pub fn sync_keypad(&mut self){
  self.pins.retain(|_,n|!matches!(n.as_str(),"C1"|"C2"|"C3"|"C4"|"R1"|"R2"|"R3"|"R4"));
  for (i,p) in self.columns.iter().enumerate(){self.pins.insert(*p,format!("C{}",i+1));}
  for (i,p) in self.rows.iter().enumerate(){self.pins.insert(*p,format!("R{}",i+1));}
 }
 pub fn shape(&self)->R<()>{
  if self.schema_version!=1||self.target!="pic16f887"||self.clock_hz!=4_000_000{return Err("Hardware schema 1 supports PIC16F887 DIP-40, XT 4 MHz only".into());}
  if self.pins.len()>40||self.pins.iter().any(|(p,n)|!(1..=40).contains(p)||n.len()>48||n.chars().any(char::is_control))||self.notes.len()>8192||self.loads.len()>64{return Err("Hardware document exceeds field limits or invalid pin".into());}
  crate::custom_circuit::validate(self)?;
  if self.layout.len()>64||self.layout.iter().any(|(id,xy)|id.is_empty()||id.len()>16||!id.bytes().all(|c|c.is_ascii_alphanumeric())||!xy[0].is_finite()||!xy[1].is_finite()||xy[0].abs()>100.||xy[1].abs()>80.){return Err("Invalid assembly layout".into());}
  if self.loads.iter().any(|l|l.name.trim().is_empty()||l.name.len()>96||l.name.chars().any(char::is_control)||l.max_ma.is_some_and(|v|!v.is_finite()||!(0.0..=10000.0).contains(&v)))||self.external_limit_ma.is_some_and(|v|!v.is_finite()||!(0.1..=10000.0).contains(&v)){return Err("Invalid current budget".into());}
  Ok(())
 }
 pub fn total_ma(&self)->Option<f32>{
  if self.loads.is_empty()||!self.extra_components.is_empty(){return None;}
  self.loads.iter().try_fold(0.0,|sum,l|l.max_ma.map(|v|sum+v))
 }
 pub fn probe_allowed(&self)->bool{
  self.profile==Profile::Blink&&self.loads.iter().any(|l|l.name=="PIC16F887"&&l.max_ma.is_some_and(|v|v>0.0))
  &&self.loads.iter().any(|l|l.name=="LED with series resistor"&&l.max_ma.is_some_and(|v|v>0.0))
  &&self.total_ma().is_some_and(|v|v<=20.0)
  &&!self.findings(&self.target).iter().any(|f|f.error||f.code=="CUSTOM_NET")
 }
 pub fn findings(&self,target:&str)->Vec<Finding>{
  let mut out=Vec::new();if let Err(e)=self.shape(){finding(&mut out,true,"SCHEMA",e);return out;}
  if self.target!=target{finding(&mut out,true,"TARGET","Hardware target differs from project target.");}
  let mut required=base_pins();
  if self.profile==Profile::Blink{required.insert(19,"LED".into());}
  if self.profile==Profile::Calculator{
   required.insert(18,"SCL".into());required.insert(23,"SDA".into());
   let c:BTreeSet<_>=self.columns.iter().copied().collect();let r:BTreeSet<_>=self.rows.iter().copied().collect();
   if c!=BTreeSet::from([19,20,21,22])||r!=BTreeSet::from([27,28,29,30]){finding(&mut out,true,"KEYPAD_MAP","Columns and rows must each be a permutation of their four supported pins.");}
   for(i,p)in self.columns.iter().enumerate(){required.insert(*p,format!("C{}",i+1));}
   for(i,p)in self.rows.iter().enumerate(){required.insert(*p,format!("R{}",i+1));}
   if !self.i2c_pullups{finding(&mut out,true,"I2C_PULLUPS","SCL/SDA need pull-ups to the correct supply.");}
   if !self.row_pulldowns{finding(&mut out,true,"KEYPAD_PULLDOWNS","Four rows require pull-downs for the generated scanner.");}
   if (self.lcd==Lcd::JhdNative&&self.lcd_address!=0x3e)||(self.lcd==Lcd::Pcf8574&&!(0x20..=0x27).contains(&self.lcd_address)&&!(0x38..=0x3f).contains(&self.lcd_address)){finding(&mut out,true,"LCD_ADDRESS","Selected LCD protocol/address combination is unsupported.");}
  }
  for (p,n) in &required{if self.pins.get(p)!=Some(n){finding(&mut out,true,"PIN_REQUIRED",format!("Pin {p} ({}) must connect to {n}.",PINS[(*p as usize).saturating_sub(1).min(39)]));}}
  let protected=["MCLR","XTAL1","XTAL2","PGC","PGD","LED","SCL","SDA","C1","C2","C3","C4","R1","R2","R3","R4"];
  for n in protected{let count=self.pins.values().filter(|v|v.as_str()==n).count();if count>1{finding(&mut out,true,"NET_ALIAS",format!("{n} connects multiple MCU pins; verify no output contention."));}}
  for (&p,n) in &self.pins{if !required.contains_key(&p)&&!n.is_empty(){if n=="+5V"||n=="GND"{finding(&mut out,true,"GPIO_RAIL",format!("GPIO pin {p} directly tied to {n}; unsafe for arbitrary firmware."));}else{finding(&mut out,false,"CUSTOM_NET",format!("Pin {p}: {n} — electrical behavior not modeled."));}}}
  if !self.decoupling{finding(&mut out,true,"DECOUPLING","Confirm 100 nF at each VDD/VSS pair.");}
  if !self.mclr_pullup{finding(&mut out,true,"MCLR","Confirm MCLR pull-up and VPP-compatible reset circuit.");}
  if !self.crystal_caps{finding(&mut out,true,"OSCILLATOR","Confirm XT 4 MHz crystal and appropriate load capacitors.");}
  match (self.total_ma(),self.external_limit_ma){(Some(load),Some(limit)) if load>limit=>finding(&mut out,true,"POWER_OVER_BUDGET",format!("Estimated worst-case {load:.1} mA exceeds supply budget {limit:.1} mA.")),(None,_)=>finding(&mut out,false,"POWER_UNKNOWN","Some component current bounds are unknown; no reliable total or PICkit eligibility."),(_,None)=>finding(&mut out,false,"SUPPLY_UNKNOWN","External supply current capacity not recorded."),_=>{}}
  if !self.extra_components.is_empty(){finding(&mut out,false,"CUSTOM_COMPONENTS","Custom component behavior, current and electrical compatibility are not modeled; require independent circuit review.");for c in &self.extra_components{let missing=c.kind.terminals().iter().filter(|p|!c.nets.contains_key(**p)).count();if missing>0{finding(&mut out,false,"OPEN_TERMINALS",format!("{}: {missing} unassigned terminal(s).",c.id));}}}
  if self.profile==Profile::Custom{finding(&mut out,false,"CUSTOM_CODE","Custom firmware pin behavior is not statically verified.");}
  out
 }
 pub fn net_csv(&self)->String{
  let mut out=String::from("pin,signal,net\n");for (&p,n) in &self.pins{if !n.is_empty(){let signal=PINS.get(p.saturating_sub(1) as usize).unwrap_or(&"?");out.push_str(&format!("{p},{signal},\"{}\"\n",n.replace('"',"\"\"")));}}out
 }
 pub fn assembly_report(&self)->String{
  let mut s=String::from("# RS Hardware Designer — assembly report\n\nDesign intent only. Verify every connection with the unpowered circuit, then measure VDD and current. No physical pass is asserted.\n\n");
  s.push_str(&format!("Target: {} | XT {} Hz | {:?}\n\n## Bill of materials (reference design)\n\n- PIC16F887 DIP-40 ×1\n- 4 MHz crystal ×1, load capacitors ×2 (22 pF typical; verify crystal datasheet)\n- 100 nF decoupling ×2, 10 µF bulk ×1\n- 10 kΩ MCLR pull-up ×1\n- Regulated 5 V supply, PICkit/ICSP header, breadboard and wires\n",self.target,self.clock_hz,self.profile));
  match self.profile{Profile::Blink=>s.push_str("- LED ×1, 330 Ω series resistor ×1\n"),Profile::Calculator=>s.push_str(&format!("- 4×4 passive keypad ×1; 10 kΩ row pull-down ×4\n- LCD {:?} at 7-bit 0x{:02X} ×1\n- 4.7 kΩ SCL/SDA pull-ups ×2 (check module already has pull-ups)\n",self.lcd,self.lcd_address)),Profile::Custom=>s.push_str("- Add custom components manually; their electrical behavior is not modeled.\n")}
  if !self.extra_components.is_empty(){s.push_str("\n## Custom component terminal assignments (unverified)\n\n");for c in &self.extra_components{s.push_str(&format!("- {}: {} {}\n",c.id,c.kind.label(false),c.value));for p in c.kind.terminals(){s.push_str(&format!("  - {p}: {}\n",c.nets.get(*p).map(String::as_str).unwrap_or("unassigned")));}}}
  s.push_str("\n## ICSP (power off when wiring)\n\n| PICkit | PIC16F887 |\n|---|---|\n| 1 VPP | 1 MCLR |\n| 2 VDD | 11 and 32 |\n| 3 VSS | 12 and 31 |\n| 4 PGD | 40 RB7 |\n| 5 PGC | 39 RB6 |\n| 6 AUX | NC |\n\nUse only one target supply. Never enable PICkit power when external VDD is connected.\n\n## Pin netlist\n\n");
  s.push_str("    ");s.push_str(&self.net_csv().replace('\n',"\n    "));s.push_str("\n\n## Power budget (user-supplied bounds, not measurements)\n\n");
  for l in &self.loads{s.push_str(&format!("- {}: {}\n",l.name,l.max_ma.map(|v|format!("{v:.1} mA")).unwrap_or("unknown".into())));}
  s.push_str(&format!("\nTotal: {}\n\n## ERC\n\n",self.total_ma().map(|v|format!("{v:.1} mA")).unwrap_or("unknown".into())));
  for f in self.findings(&self.target){s.push_str(&format!("- {} {}: {}\n",if f.error{"ERROR"}else{"WARNING"},f.code,f.detail));}
  s.push_str("\n## Physical acceptance (manual)\n\n- [ ] Both VDD/VSS pairs, MCLR, crystal, decoupling checked\n- [ ] Supply measured; current within supply limits\n- [ ] PICkit enumerated; actual Device ID matched\n- [ ] Current F5 HEX programmed and independently verified\n- [ ] Runtime function observed on real hardware\n");
  if self.profile==Profile::Calculator{s.push_str("- [ ] LCD protocol/address and backpack mapping confirmed\n- [ ] 12*56# = 68; 99*99# = 198; invalid fourth-column key handled\n");}
  s.push_str("\n## Notes\n\n");s.push_str(&self.notes);s
 }
 pub fn decode(&self)->R<String>{
  if self.columns.iter().any(|p|!(19..=22).contains(p))||self.rows.iter().any(|p|!(27..=30).contains(p)){return Err("Keypad mapping outside PORTD".into());}
  if self.columns.iter().collect::<BTreeSet<_>>().len()!=4||self.rows.iter().collect::<BTreeSet<_>>().len()!=4{return Err("Duplicate keypad pin".into());}
  let keys=b"123A456B789C*0#D";let mut s=String::from("fn decode(raw: u8) -> u8 {\n    let mut key: u8 = 255;\n");
  for r in 0..4{for c in 0..3{let raw=(1u8<<(self.rows[r]-23))|(1u8<<(self.columns[c]-19));s.push_str(&format!("    if raw == {raw} {{ key = {}; }}\n",keys[r*4+c]));}}
  s.push_str("    key\n}\n");Ok(s)
 }
 pub fn source(&self)->R<String>{
  if self.findings(&self.target).iter().any(|x|x.error){return Err("Resolve hardware errors before generating firmware.".into());}
  match self.profile{
   Profile::Custom=>Err("Custom profile does not generate firmware.".into()),
   Profile::Blink=>Ok(BLINK.into()),
   Profile::Calculator=>{
    let template=if self.lcd==Lcd::JhdNative{JHD.to_owned()}else{PCF.replace("send_byte(112);",&format!("send_byte({});",self.lcd_address*2))};
    let a=template.find("fn decode(").ok_or("Template decoder missing")?;let b=template[a..].find("fn scan(").ok_or("Template scanner missing")?+a;
    Ok(format!("{}{}{}",&template[..a],self.decode()?,&template[b..]))
   }
  }
 }
 // Managed profiles intentionally require generated code, allowing only formatting/comment changes.
 // Do not claim equivalence of arbitrary user Rust.
 pub fn source_check(&self,source:&str)->R<()>{
  if self.profile==Profile::Custom{return Ok(());}
  let generated=self.source()?;
  let normalize=|s:&str|s.lines().map(|l|l.split("//").next().unwrap_or("")).collect::<String>().chars().filter(|c|!c.is_whitespace()).collect::<String>();
  if normalize(source)!=normalize(&generated){return Err("Managed hardware profile and firmware differ. Generate matching source or explicitly choose Custom profile (no firmware equivalence check).".into());}Ok(())
 }
 pub fn virtual_keypad(&self)->R<String>{
  if self.profile!=Profile::Calculator{return Err("Virtual keypad is for Calculator profile".into());}
  let generated=self.source()?.replace("\r\n","\n");
  let a=generated.find("fn decode(").ok_or("Decoder missing")?;let b=generated[a..].find("fn scan(").ok_or("Scanner missing")?+a;
  // Exact generated scan function; isolate it from the unmodeled LCD bus.
  let end=generated[b..].find("\n}\n").ok_or("Scanner boundary missing")?+b+3;
  let harness=format!("{}\nfn main() {{ loop {{ let key: u8 = scan(); write_reg(TRISC, 0); write_reg(PORTC, key); }} }}",&generated[a..end]);
  let build=rustpic::build(&harness,"pic16f887",4_000_000)?;
  let keys=b"123A456B789C*0#D";let mut result=String::new();
  for r in 0..4{for c in 0..4{
   let expected=if c==3{255}else{keys[r*4+c]};let mut m=rustpic::simulator::Machine::from_build(&build)?;
   let col=1u8<<(self.columns[c]-19);let row=1u8<<(self.rows[r]-23);let mut ok=false;
   for _ in 0..30_000{let drive=m.latch(8)&!m.memory(0x88);m.input(8,if drive&col!=0{row}else{0})?;m.step()?;if m.memory(0x87)==0&&m.latch(7)==expected{ok=true;break;}}
   result.push_str(&format!("{} => {} {}\n",keys[r*4+c] as char,if expected==255{"invalid".into()}else{(expected as char).to_string()},if ok{"PASS"}else{"FAIL"}));
   if !ok{return Err(result);}
  }}Ok(format!("16/16 isolated keypad scan/decoder CPU tests passed.\n{result}Not a full LCD/analog circuit simulation."))
 }
}
fn safe_dir(p:&Project,create:bool)->R<PathBuf>{
 let dir=p.root().join("hardware");
 match fs::symlink_metadata(&dir){Ok(_)=>{},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{if !create{return Ok(dir);}fs::create_dir(&dir).map_err(|e|e.to_string())?;},Err(e)=>return Err(e.to_string())}
 let meta=fs::symlink_metadata(&dir).map_err(|e|e.to_string())?;
 if !meta.is_dir()||meta.file_type().is_symlink()||dir.canonicalize().map_err(|e|e.to_string())?.parent()!=Some(p.root()){return Err("Hardware directory is not a regular project-local directory".into());}
 Ok(dir)
}
fn read_bounded(path:&Path)->R<String>{
 let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
 if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>LIMIT as u64{return Err("Hardware document must be a regular file <=128 KiB".into());}
 let mut bytes=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(LIMIT as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len()>LIMIT{return Err("Hardware document too large".into());}
 String::from_utf8(bytes).map_err(|e|e.to_string())
}
pub fn load(p:&Project)->R<Option<Board>>{
 let dir=safe_dir(p,false)?;let path=dir.join("schematic.json");
 match fs::symlink_metadata(&path){Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e.to_string()),Ok(_)=>{}}
 let b:Board=serde_json::from_str(&read_bounded(&path)?).map_err(|e|e.to_string())?;b.shape()?;Ok(Some(b))
}
pub fn save(p:&Project,b:&Board)->R<()>{
 b.shape()?;if b.target!=p.manifest.target{return Err("Hardware target differs from project".into());}
 let path=safe_dir(p,true)?.join("schematic.json");
 if fs::symlink_metadata(&path).is_ok(){read_bounded(&path)?;}
 let json=serde_json::to_string_pretty(b).map_err(|e|e.to_string())?;
 let mut temp=tempfile::NamedTempFile::new_in(path.parent().unwrap()).map_err(|e|e.to_string())?;
 temp.write_all(json.as_bytes()).map_err(|e|e.to_string())?;temp.as_file().sync_all().map_err(|e|e.to_string())?;temp.persist(&path).map_err(|e|e.to_string())?;Ok(())
}
pub fn attach_reference(p:&Project,source:&Path)->R<PathBuf>{
 let ext=source.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
 if !["pdsprj","dsn","pdf","png","jpg","jpeg"].contains(&ext.as_str()){return Err("Reference must be Proteus .pdsprj/.dsn, PDF or image".into());}
 let m=fs::symlink_metadata(source).map_err(|e|e.to_string())?;if !m.is_file()||m.file_type().is_symlink()||m.len()>32*1024*1024{return Err("Reference must be regular file <=32 MiB".into());}
 let dir=safe_dir(p,true)?;let dest=dir.join(format!("reference.{ext}"));
 let mut input=fs::File::open(source).map_err(|e|e.to_string())?.take(32*1024*1024+1);
 let mut temp=tempfile::NamedTempFile::new_in(&dir).map_err(|e|e.to_string())?;
 if std::io::copy(&mut input,&mut temp).map_err(|e|e.to_string())?>32*1024*1024{return Err("Reference too large".into());}
 temp.persist_noclobber(&dest).map_err(|e|format!("Reference already exists or cannot be saved: {e}"))?;
 Ok(dest)
}
pub fn import(path:&Path)->R<Board>{let b:Board=serde_json::from_str(&read_bounded(path)?).map_err(|e|e.to_string())?;b.shape()?;Ok(b)}
pub fn build_check(p:&Project,source:&str)->R<Option<Board>>{
 let Some(b)=load(p)? else{return Ok(None);};
 let errors=b.findings(&p.manifest.target).into_iter().filter(|f|f.error).map(|f|format!("{}: {}",f.code,f.detail)).collect::<Vec<_>>();
 if !errors.is_empty(){return Err(format!("Hardware ERC failed:\n{}",errors.join("\n")));}
 b.source_check(source)?;Ok(Some(b))
}
#[derive(Default)]
pub struct View{pub open:bool,pub proteus_requested:bool,pub project:Option<PathBuf>,pub board:Option<Board>,pub saved:Option<Board>,pub status:String,pub confirm_replace:bool,pub virtual_log:String,pub scene:crate::assembly_scene::View,pub scene_tab:usize,pub new_kind:crate::custom_circuit::Kind,pub component_query:String}
impl View{
 pub fn attach(&mut self,p:&Project){
  if self.project.as_ref()==Some(&p.path){return;}
  *self=Self{open:true,project:Some(p.path.clone()),..Default::default()};
  match load(p){Ok(b)=>{self.saved=b.clone();self.board=b;},Err(e)=>self.status=e}
 }
 pub fn dirty(&self)->bool{self.board!=self.saved}
}
// Visual pin/net diagram plus editable table; no implicit net inference from geometry.
fn diagram(ui:&mut egui::Ui,b:&Board){
 let w=ui.available_width().max(320.0);let (rect,_)=ui.allocate_exact_size(egui::vec2(w,410.0),egui::Sense::hover());
 let p=ui.painter_at(rect);let mid=rect.center().x;let top=rect.top()+18.;let body=egui::Rect::from_min_max(egui::pos2(mid-48.,top),egui::pos2(mid+48.,top+374.));
 let fg=ui.visuals().text_color();p.rect_filled(body,5.,Color32::from_rgb(36,49,65));p.text(egui::pos2(mid,top+7.),egui::Align2::CENTER_TOP,"PIC16F887",egui::FontId::proportional(10.),Color32::WHITE);
 for i in 0..20{for side in 0..2{let pin=if side==0{i+1}else{40-i};let y=top+26.+i as f32*17.;let sign=if side==0{-1.}else{1.};let x=mid+sign*48.;
  let net=b.pins.get(&(pin as u8)).map(String::as_str).unwrap_or("");let color=match net{"+5V"=>Color32::LIGHT_RED,"GND"=>Color32::GRAY,""=>fg,_=>Color32::from_rgb(76,174,151)};
  p.line_segment([egui::pos2(x,y),egui::pos2(x+sign*22.,y)],egui::Stroke::new(1.5,color));
  p.text(egui::pos2(x-sign*5.,y),if side==0{egui::Align2::LEFT_CENTER}else{egui::Align2::RIGHT_CENTER},format!("{pin} {}",PINS[pin-1]),egui::FontId::monospace(8.),Color32::WHITE);
  p.text(egui::pos2(x+sign*26.,y),if side==0{egui::Align2::RIGHT_CENTER}else{egui::Align2::LEFT_CENTER},net,egui::FontId::monospace(10.),color);
 }}
}
pub enum Effect{None,Saved,Source(String)}
pub fn window(ctx:&egui::Context,view:&mut View,p:&Project,tr:bool)->Effect{
 let t=|en,tr_text|crate::loc(tr,en,tr_text);let mut effect=Effect::None;let mut open=view.open;
 let mut save_now=false;let mut reload=false;let mut imported=false;let mut export=false;let mut generate=false;let mut test=false;let mut reference=false;let mut report=false;let mut export_components=false;
 egui::Window::new(t("RS Hardware Designer","RS Donanım Tasarımcısı")).open(&mut open).default_width(760.).max_height((ctx.screen_rect().height()-60.).max(200.)).vscroll(true).show(ctx,|ui|{
  ui.horizontal_wrapped(|ui|{ui.heading(&p.manifest.name);if ui.button(t("Open Proteus Bridge","Proteus Köprüsünü aç")).clicked(){view.proteus_requested=true;}});ui.small(t("PIC16F887 DIP-40 design intent · no physical wiring detection or SPICE claim","PIC16F887 DIP-40 tasarım verisi · fiziksel kablo tespiti veya SPICE değildir"));
  if p.manifest.target!="pic16f887"{ui.colored_label(Color32::YELLOW,t("This first designer profile supports PIC16F887 only.","İlk tasarım profili yalnız PIC16F887 destekler."));return;}
  ui.horizontal_wrapped(|ui|{
   if ui.button(t("Reload saved","Kayıtlı şemayı aç")).clicked(){reload=true;}
   if ui.button(t("Import open JSON","Açık JSON içe aktar")).clicked(){imported=true;}
   for (label,profile) in [(t("Blink template","LED şablonu"),Profile::Blink),(t("Calculator template","Hesap makinesi şablonu"),Profile::Calculator),(t("Custom template","Özel şablon"),Profile::Custom)]{if ui.button(label).clicked(){view.board=Some(Board::new(profile));view.confirm_replace=false;view.virtual_log.clear();}}
  });
  ui.small(t("Template/load actions replace the draft, not saved files. Save is explicit.","Şablon/yükleme taslağı değiştirir, kayıtlı dosyayı değil. Kaydetme açık onaylıdır."));
  let Some(b)=&mut view.board else{ui.label(t("Select a template or import a schematic.","Bir şablon seç veya şema içe aktar."));ui.label(&view.status);return;};
  ui.separator();
  ui.horizontal_wrapped(|ui|{ui.label(format!("{:?} · XT {} MHz",b.profile,b.clock_hz/1_000_000));if ui.button(t("Save schematic","Şemayı kaydet")).clicked(){save_now=true;}if ui.button(t("Export pin netlist CSV","Pin netlist CSV dışa aktar")).clicked(){export=true;}if ui.button(t("Assembly report / BOM","Montaj raporu / BOM")).clicked(){report=true;}});
  let findings=b.findings(&p.manifest.target);let errors=findings.iter().filter(|x|x.error).count();
  ui.horizontal_wrapped(|ui|{ui.group(|ui|{ui.small(t("Connected pins","Bağlı pinler"));ui.heading(b.pins.values().filter(|n|!n.is_empty()).count().to_string());});ui.group(|ui|{ui.small(t("ERC errors","ERC hataları"));ui.colored_label(if errors==0{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},errors.to_string());});ui.group(|ui|{ui.small(t("Load estimate","Yük tahmini"));ui.heading(b.total_ma().map(|v|format!("{v:.1} mA")).unwrap_or_else(||t("Unknown","Bilinmiyor").into()));});});
  ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut view.scene_tab,0,t("3D assembly","3D montaj"));ui.selectable_value(&mut view.scene_tab,1,t("Pin diagram","Pin şeması"));});
  if view.scene_tab==0{if let Some(edit)=view.scene.show(ui,b,None,true,tr){use crate::assembly_scene::Edit;match edit{Edit::Move(id,xy)=>{b.layout.insert(id,xy);},Edit::Connect(a,z)=>{view.status=match crate::custom_circuit::connect(b,&a,&z){Ok(net)=>format!("{}: {net}",t("Connected","Bağlandı")),Err(e)=>e};},Edit::Disconnect(a)=>{view.status=match crate::custom_circuit::disconnect(b,&a){Ok(())=>t("Terminal disconnected","Terminal bağlantısı kaldırıldı").into(),Err(e)=>e};}}}if ui.button(t("Reset component positions","Bileşen konumlarını sıfırla")).clicked(){b.layout.clear();}}else{diagram(ui,b);}
  if b.profile==Profile::Custom{
   ui.group(|ui|{ui.strong(t("Component library","Bileşen kütüphanesi"));ui.add(egui::TextEdit::singleline(&mut view.component_query).hint_text(t("Search components","Bileşen ara")));let q=view.component_query.to_lowercase();
    egui::ComboBox::from_id_salt("custom_component_kind").selected_text(view.new_kind.label(tr)).show_ui(ui,|ui|{for k in crate::custom_circuit::Kind::ALL{if k.label(true).to_lowercase().contains(&q)||k.label(false).to_lowercase().contains(&q){ui.selectable_value(&mut view.new_kind,k,k.label(tr));}}});
    ui.horizontal_wrapped(|ui|{if ui.add_enabled(b.extra_components.len()<24,egui::Button::new(t("Add component","Bileşen ekle"))).clicked(){view.status=match crate::custom_circuit::add(b,view.new_kind){Ok(id)=>{view.scene.select(&id);format!("{} {id}",t("Added","Eklendi"))},Err(e)=>e};}
    if ui.button(t("Export component netlist CSV","Bileşen netlist CSV dışa aktar")).clicked(){export_components=true;}});
    ui.small(t("Reference catalog only; verify real pinouts and ratings. New components are unconnected.","Referans katalog; gerçek pin dizilimini ve sınırları doğrula. Yeni bileşenler bağlantısızdır."));
    let mut remove=None;for c in &mut b.extra_components{ui.horizontal_wrapped(|ui|{if ui.small_button(&c.id).clicked(){view.scene.select(&c.id);}ui.label(c.kind.label(tr));ui.add(egui::TextEdit::singleline(&mut c.value).desired_width(100.).char_limit(48));if ui.small_button(t("Remove","Kaldır")).clicked(){remove=Some(c.id.clone());}});}
    if let Some(id)=remove{view.status=match crate::custom_circuit::remove(b,&id){Ok(())=>t("Component and its terminal assignments removed","Bileşen ve uç eşlemeleri kaldırıldı").into(),Err(e)=>e};view.scene.clear_wire();}
   });
  }else{ui.small(t("Use Custom profile for free component placement and wiring. Managed profiles preserve generated firmware mapping.","Serbest bileşen ekleme ve kablolama için Özel profil kullan. Yönetilen şablonlar üretilen firmware eşlemesini korur."));}

  if b.profile==Profile::Calculator{
   ui.collapsing(t("Keypad & LCD mapping","Keypad ve LCD eşleme"),|ui|{
    let mut changed=false;
    ui.horizontal_wrapped(|ui|{for i in 0..4{egui::ComboBox::from_id_salt(("col",i)).selected_text(format!("C{} → {}",i+1,b.columns[i])).show_ui(ui,|ui|{for pin in 19..=22{changed|=ui.selectable_value(&mut b.columns[i],pin,pin.to_string()).changed();}});}});
    ui.horizontal_wrapped(|ui|{for i in 0..4{egui::ComboBox::from_id_salt(("row",i)).selected_text(format!("R{} → {}",i+1,b.rows[i])).show_ui(ui,|ui|{for pin in 27..=30{changed|=ui.selectable_value(&mut b.rows[i],pin,pin.to_string()).changed();}});}});
    if ui.button(t("Reverse columns","Sütunları ters çevir")).clicked(){b.columns.reverse();changed=true;}
    if ui.button(t("Reverse rows","Satırları ters çevir")).clicked(){b.rows.reverse();changed=true;}
    if changed{b.sync_keypad();view.virtual_log.clear();}
    let old=b.lcd;ui.radio_value(&mut b.lcd,Lcd::JhdNative,"Native JHD I2C");ui.radio_value(&mut b.lcd,Lcd::Pcf8574,"PCF8574 / HD44780 (P0 RS, P1 RW, P2 E, P3 BL)");
    if old!=b.lcd{b.lcd_address=if b.lcd==Lcd::JhdNative{0x3e}else{0x27};}
    ui.add(egui::DragValue::new(&mut b.lcd_address).range(0..=127).prefix("7-bit address (decimal): "));ui.label(format!("0x{:02X}",b.lcd_address));
    if ui.button(t("Test 16 keys in CPU simulator","CPU simülatöründe 16 tuşu test et")).clicked(){test=true;}
    ui.monospace(&view.virtual_log);
   });
  }
  ui.collapsing(t("Editable pin netlist","Düzenlenebilir pin netlist"),|ui|{
   egui::Grid::new("hardware_pin_grid").striped(true).show(ui,|ui|{ui.strong("Pin");ui.strong("Signal");ui.strong("Net");ui.end_row();for pin in 1..=40u8{ui.label(pin.to_string());ui.label(PINS[pin as usize-1]);let mut net=b.pins.get(&pin).cloned().unwrap_or_default();if ui.text_edit_singleline(&mut net).changed(){if net.is_empty(){b.pins.remove(&pin);}else{b.pins.insert(pin,net);}}ui.end_row();}});
  });
  ui.collapsing(t("Electrical rules / assembly checklist","Elektrik kuralları / montaj kontrolü"),|ui|{
   ui.checkbox(&mut b.decoupling,t("100 nF decoupling at both supply pairs","Her iki besleme çiftinde 100 nF"));
   ui.checkbox(&mut b.mclr_pullup,t("MCLR pull-up, VPP-compatible","MCLR pull-up, VPP uyumlu"));
   ui.checkbox(&mut b.crystal_caps,t("4 MHz XT crystal, load capacitors","4 MHz XT kristal, yük kapasitörleri"));
   if b.profile==Profile::Calculator{ui.checkbox(&mut b.i2c_pullups,"I2C pull-ups");ui.small(t("Typical 4.7 kΩ each; 2×10 kΩ parallel per line gives 5 kΩ. Check existing module pull-ups and rise time.","Her hat için tipik 4,7 kΩ; ikişer 10 kΩ paralel ile 5 kΩ. Modülün mevcut pull-up dirençlerini ve yükselme süresini kontrol et."));ui.checkbox(&mut b.row_pulldowns,"Keypad row pull-downs");}
   ui.small(t("Design declarations; not proof of physical assembly.","Tasarım beyanları; fiziksel montaj kanıtı değildir."));
  });
  ui.collapsing(t("Power budget — worst case mA","Güç bütçesi — en kötü durum mA"),|ui|{
   let mut remove=None;
   for (i,l) in b.loads.iter_mut().enumerate(){ui.horizontal_wrapped(|ui|{ui.text_edit_singleline(&mut l.name);let mut known=l.max_ma.is_some();if ui.checkbox(&mut known,t("Known","Biliniyor")).changed(){l.max_ma=if known{Some(0.)}else{None};}if let Some(v)=&mut l.max_ma{ui.add(egui::DragValue::new(v).range(0.0..=10000.0).suffix(" mA"));}if ui.small_button("×").clicked(){remove=Some(i);}});}
   if let Some(i)=remove{b.loads.remove(i);}
   if b.loads.len()<64&&ui.button(t("Add load","Yük ekle")).clicked(){b.loads.push(Load{name:"Component".into(),max_ma:None});}
   let mut known=b.external_limit_ma.is_some();if ui.checkbox(&mut known,t("External supply rating known","Harici kaynak kapasitesi biliniyor")).changed(){b.external_limit_ma=if known{Some(100.)}else{None};}
   if let Some(v)=&mut b.external_limit_ma{ui.add(egui::DragValue::new(v).range(0.1..=10000.).suffix(" mA"));}
   ui.label(format!("Worst-case estimate: {}",b.total_ma().map(|v|format!("{v:.1} mA")).unwrap_or("unknown".into())));
   ui.label(if b.probe_allowed(){t("Eligible for probe-power policy; physical checks still required.","PICkit güç politikasına uygun; fiziksel kontrol yine gerekli.")}else{t("Use external power; probe-power eligibility not established.","Harici besleme kullan; PICkit besleme uygunluğu doğrulanmadı.")});
  });
  ui.collapsing(t("Assembly notes / external schematic reference","Montaj notları / harici şema referansı"),|ui|{ui.text_edit_multiline(&mut b.notes);if ui.button(t("Attach Proteus / PDF / image reference","Proteus / PDF / görsel referansı ekle")).clicked(){reference=true;}ui.small(t("Copies reference into hardware/ without parsing or overwriting. Native Proteus parsing is not implemented.","Referansı hardware/ içine kopyalar; ayrıştırmaz, üzerine yazmaz. Proteus yerel ayrıştırması henüz yok."));});
  ui.separator();ui.strong("ERC / design checks");
  let findings=b.findings(&p.manifest.target);
  if findings.is_empty(){ui.label(t("No modeled rule violations; physical verification still required.","Modellenen kural ihlali yok; fiziksel doğrulama yine gerekli."));}
  for f in findings{ui.colored_label(if f.error{Color32::LIGHT_RED}else{Color32::YELLOW},format!("{} · {}",f.code,f.detail));}
  if b.profile!=Profile::Custom{
   ui.checkbox(&mut view.confirm_replace,t("Replace project entry editor with generated firmware (not saved automatically)","Proje giriş editörünü üretilen firmware ile değiştir (otomatik kaydedilmez)"));
   if ui.add_enabled(view.confirm_replace,egui::Button::new(t("Generate matching firmware","Eşleşen firmware üret"))).clicked(){generate=true;}
  }else{ui.small(t("Custom profile: no source equivalence guarantee.","Özel profil: kod eşdeğerliği garantisi yok."));}
  ui.label(&view.status);
 });
 view.open=open;
 if reload{match load(p){Ok(b)=>{view.board=b.clone();view.saved=b;view.status="Reloaded".into();view.virtual_log.clear();view.confirm_replace=false;},Err(e)=>view.status=e}}
 if imported{if let Some(path)=rfd::FileDialog::new().add_filter("Open schematic JSON",&["json"]).pick_file(){match import(&path){Ok(b)=>{view.board=Some(b);view.status="Imported draft; save explicitly".into();view.virtual_log.clear();view.confirm_replace=false;},Err(e)=>view.status=e}}}
 if save_now{if let Some(b)=&view.board{match save(p,b){Ok(())=>{view.saved=Some(b.clone());view.status=format!("Saved {FILE}");effect=Effect::Saved;},Err(e)=>view.status=e}}}
 if export_components{if let Some(b)=&view.board{if let Some(path)=rfd::FileDialog::new().set_file_name("component-netlist.csv").save_file(){view.status=match fs::write(path,crate::custom_circuit::csv(b)){Ok(())=>t("Component netlist exported","Bileşen netlist dışa aktarıldı").into(),Err(e)=>e.to_string()};}}}
 if export{if let Some(b)=&view.board{if let Some(path)=rfd::FileDialog::new().set_file_name("pin-netlist.csv").save_file(){view.status=match fs::write(path,b.net_csv()){Ok(())=>"CSV exported".into(),Err(e)=>e.to_string()};}}}
 if reference{if let Some(path)=rfd::FileDialog::new().add_filter("Schematic reference",&["pdsprj","dsn","pdf","png","jpg","jpeg"]).pick_file(){view.status=match attach_reference(p,&path){Ok(p)=>format!("Reference copied to {} (not parsed)",p.display()),Err(e)=>e};}}
 if report{if let Some(b)=&view.board{if let Some(path)=rfd::FileDialog::new().set_file_name("assembly-report.md").save_file(){view.status=match fs::write(path,b.assembly_report()){Ok(())=>"Assembly report exported".into(),Err(e)=>e.to_string()};}}}
 if generate{if let Some(b)=&view.board{match b.source(){Ok(source)=>{effect=Effect::Source(source);view.confirm_replace=false;view.status="Generated source sent to editor; save and build F5".into();},Err(e)=>view.status=e}}}
 if test{if let Some(b)=&view.board{view.virtual_log=match b.virtual_keypad(){Ok(s)=>s,Err(e)=>format!("FAIL: {e}")};}}
 effect
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn reversed_mapping_and_generation(){let mut b=Board::new(Profile::Calculator);b.columns.reverse();b.sync_keypad();let src=b.source().unwrap();assert!(src.contains("if raw == 24 { key = 49; }"));assert!(src.contains("if raw == 130 { key = 35; }"));assert!(b.source_check(JHD).is_err());assert!(b.source_check(&src).is_ok());assert!(rustpic::build(&src,"pic16f887",4_000_000).is_ok());b.lcd=Lcd::Pcf8574;b.lcd_address=0x27;let src=b.source().unwrap();assert!(src.contains("send_byte(78);"));assert!(rustpic::build(&src,"pic16f887",4_000_000).is_ok());}
 #[test]fn electrical_errors_and_power(){let mut b=Board::new(Profile::Calculator);assert!(!b.findings("pic16f887").iter().any(|f|f.error));assert_eq!(b.total_ma(),None);assert!(!b.probe_allowed());b.pins.insert(11,"GND".into());b.columns=[19,19,21,22];b.sync_keypad();b.i2c_pullups=false;assert!(b.findings("pic16f887").iter().filter(|f|f.error).count()>=3);let mut b=Board::new(Profile::Blink);for l in &mut b.loads{l.max_ma=Some(5.);}assert!(b.probe_allowed());assert!(b.assembly_report().contains("ICSP"));b.loads.remove(0);assert!(!b.probe_allowed());b.loads.push(Load{name:"PIC16F887".into(),max_ma:Some(5.)});b.external_limit_ma=Some(9.);assert!(b.findings("pic16f887").iter().any(|f|f.code=="POWER_OVER_BUDGET"));}
 #[test]fn old_project_and_roundtrip(){let d=tempfile::tempdir().unwrap();let p=Project::create(d.path(),"hwtest",BLINK).unwrap();assert!(build_check(&p,BLINK).unwrap().is_none());let b=Board::new(Profile::Blink);save(&p,&b).unwrap();assert_eq!(load(&p).unwrap(),Some(b.clone()));assert_eq!(build_check(&p,BLINK).unwrap(),Some(b.clone()));assert!(build_check(&p,"fn main(){}").is_err());save(&p,&b).unwrap();fs::write(p.root().join(FILE),"bad json").unwrap();assert!(build_check(&p,BLINK).is_err());}
 #[test]fn isolated_keypad_machine(){let mut b=Board::new(Profile::Calculator);assert!(b.virtual_keypad().unwrap().contains("16/16"));b.columns.reverse();b.rows.reverse();b.sync_keypad();assert!(b.virtual_keypad().unwrap().contains("16/16"));}
 #[test]fn reference_copy_no_overwrite(){let d=tempfile::tempdir().unwrap();let p=Project::create(d.path(),"hwtest",BLINK).unwrap();let source=d.path().join("reference.pdsprj");fs::write(&source,b"opaque").unwrap();let dest=attach_reference(&p,&source).unwrap();assert_eq!(fs::read(dest).unwrap(),b"opaque");assert!(attach_reference(&p,&source).is_err());}
 #[cfg(unix)]#[test]fn symlink_rejected(){let d=tempfile::tempdir().unwrap();let p=Project::create(d.path(),"hwtest",BLINK).unwrap();let outside=tempfile::tempdir().unwrap();fs::remove_dir_all(p.root().join("hardware")).unwrap();std::os::unix::fs::symlink(outside.path(),p.root().join("hardware")).unwrap();assert!(save(&p,&Board::new(Profile::Blink)).is_err());assert!(load(&p).is_err());}
}
