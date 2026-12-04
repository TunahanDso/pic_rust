//! Presentation of explicit worker evidence; never infers success from raw text.
use crate::{localization,programmer::{Mode,Phase,Evidence,Report,Request}};
use eframe::egui::{self,Color32,RichText};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Status { Pending, Running, Passed, Failed, NotReported }
const PHASES:[Phase;10]=[Phase::Hex,Phase::Power,Phase::Cli,Phase::Usb,Phase::Identity,Phase::Erase,Phase::Program,Phase::Verify,Phase::Read,Phase::BlankCheck];
fn ix(p:Phase)->usize{PHASES.iter().position(|x|*x==p).unwrap()}
fn t<'a>(tr:bool,en:&'a str,turkish:&'a str)->&'a str{if tr{turkish}else{en}}
fn label(p:Phase,tr:bool)->&'static str{match p{
 Phase::Hex=>t(tr,"HEX integrity & configuration","HEX bütünlüğü ve yapılandırma"),
 Phase::Power=>t(tr,"Power setup / operator checks","Besleme ayarı / kullanıcı kontrolü"),
 Phase::Cli=>t(tr,"IPECMD compatibility","IPECMD uyumluluğu"),
 Phase::Usb=>t(tr,"USB programmer detection","USB programlayıcı tespiti"),
 Phase::Identity=>t(tr,"Physical target identification","Fiziksel cihaz tanıma"),
 Phase::Erase=>t(tr,"Memory erase reported","Bellek silme bildirimi"),
 Phase::Program=>t(tr,"Flash programming","Flash programlama"),
 Phase::Verify=>t(tr,"Independent memory verification","Bağımsız bellek doğrulaması"),
 Phase::Read=>t(tr,"Memory readback","Bellek okuma"),
 Phase::BlankCheck=>t(tr,"Blank check","Boş bellek kontrolü"),
}}
fn status_label(s:Status,tr:bool)->&'static str{match s{
 Status::Pending=>t(tr,"Not started","Başlatılmadı"),
 Status::Running=>t(tr,"In progress","İşleniyor"),
 Status::Passed=>t(tr,"Passed","Başarılı"),
 Status::Failed=>t(tr,"Failed / uncertain","Başarısız / belirsiz"),
 Status::NotReported=>t(tr,"Not reported","Bildirilmedi"),
}}
pub struct Session {
 mode:Mode,target:String,tool:String,tool_power:bool,setpoint:String,manual:String,
 capacity:Option<usize>,words:Option<usize>,serial:Option<String>,identity:Option<String>,
 config_verified:bool,reset_requested:bool,stages:[Status;10],
}
impl Session{
 pub fn new(r:&Request)->Self{Self{mode:r.mode,target:r.target.clone(),tool:r.tool.clone(),tool_power:r.tool_power,setpoint:r.setpoint.clone(),manual:r.voltage.clone(),capacity:rustpic::device_info(&r.target).map(|d|d.flash_words),words:None,serial:None,identity:None,config_verified:false,reset_requested:false,stages:[Status::Pending;10]}}
 pub fn phase(&mut self,p:Phase,passed:bool){self.stages[ix(p)]=if passed{Status::Passed}else{Status::Running};}
 pub fn evidence(&mut self,e:Evidence){match e{
  Evidence::HexWords(n)=>self.words=Some(n),
  Evidence::Programmer(s)=>self.serial=Some(s),
  Evidence::Identity(s)=>self.identity=Some(s),
  Evidence::ConfigVerified=>self.config_verified=true,
  Evidence::ResetRequested=>self.reset_requested=true,
  Evidence::MemoryRead(_)=>{},
 }}
 pub fn finish(&mut self,r:&Report){if !r.ok{for status in &mut self.stages{if *status==Status::Running{*status=Status::Failed;}}}
  if self.mode==Mode::Program&&self.stages[ix(Phase::Erase)]==Status::Pending{self.stages[ix(Phase::Erase)]=Status::NotReported;}
 }
 fn relevant(&self,p:Phase)->bool{match p{
  Phase::Hex=>matches!(self.mode,Mode::Program|Mode::Verify),
  Phase::Power|Phase::Identity=>self.mode!=Mode::Discover,
  Phase::Cli|Phase::Usb=>true,
  Phase::Erase=>self.mode==Mode::Erase||self.mode==Mode::Program&&self.stages[ix(p)]!=Status::Pending,
  Phase::Program=>self.mode==Mode::Program,
  Phase::Verify=>matches!(self.mode,Mode::Program|Mode::Verify),
  Phase::Read=>self.mode==Mode::Read,
  Phase::BlankCheck=>self.mode==Mode::BlankCheck,
 }}
 fn flash(&self)->Option<(usize,usize,f32)>{let w=self.words?;let c=self.capacity?;if c==0||w>c{return None;}Some((w,c,w as f32/c as f32))}
 fn title(&self,report:Option<&Report>,tr:bool)->&'static str{match report{
  None=>t(tr,"Hardware session in progress","Donanım oturumu devam ediyor"),
  Some(r) if !r.ok=>t(tr,"Session unsuccessful or incomplete","Oturum başarısız veya tamamlanmadı"),
  Some(_)=>match self.mode{
   Mode::Program=>t(tr,"Programming & verification successful","Programlama ve doğrulama başarılı"),
   Mode::Verify=>t(tr,"Verification successful","Doğrulama başarılı"),
   Mode::Erase=>t(tr,"Erase reported successful","Silme başarılı bildirildi"),
   Mode::Discover=>t(tr,"Programmer detected","Programlayıcı bulundu"),
   Mode::Diagnose=>t(tr,"Target identified","Hedef cihaz tanındı"),
   Mode::Read=>t(tr,"Readback received","Bellek okuma tamamlandı"),
   Mode::BlankCheck=>t(tr,"Blank check successful","Boş bellek kontrolü başarılı"),
  }
 }}
 pub fn summary(&self,r:Option<&Report>,runtime:bool,tr:bool)->String{
  let mut out=vec![self.title(r,tr).to_owned(),format!("Tunix RS Code {}",crate::project::IDE_VERSION),format!("{}: {}",t(tr,"Target","Hedef"),self.target.to_uppercase()),format!("{}: {}",t(tr,"Programmer","Programlayıcı"),self.tool)];
  if let Some(s)=&self.serial{out.push(format!("{}: {}",t(tr,"Tool identity","Araç kimliği"),s));}
  if let Some((w,c,f))=self.flash(){out.push(format!("{}: {w}/{c} ({:.2}%)",t(tr,"Image flash footprint","Firmware Flash kullanımı"),100.0*f));}
  if self.mode!=Mode::Discover{out.push(format!("{}: {}",t(tr,"Supply","Besleme"),if self.tool_power{format!("PICkit / {} V ({})",self.setpoint,t(tr,"setpoint","ayar"))}else{t(tr,"External","Harici").to_owned()}));if !self.manual.trim().is_empty(){out.push(format!("{}: {} V",t(tr,"Operator measurement","Kullanıcı ölçümü"),self.manual));}}
  for p in PHASES{if self.relevant(p){out.push(format!("{}: {}",label(p,tr),status_label(self.stages[ix(p)],tr)));}}
  if self.config_verified{out.push(t(tr,"Configuration memory included in successful verify.","Yapılandırma belleği başarılı doğrulamaya dahil.").into());}
  if self.reset_requested{out.push(t(tr,"Reset release requested; execution not proven.","Resetten çıkarma istendi; çalışma kanıtlanmadı.").into());}
  if matches!(self.mode,Mode::Program|Mode::Verify){out.push(if runtime{t(tr,"Runtime: operator observed","Çalışma: kullanıcı gözlemledi")}else{t(tr,"Runtime: not observed","Çalışma: gözlemlenmedi")}.into());}
  if let Some(r)=r{out.push(format!("{}: {:.2} s",t(tr,"Elapsed","Süre"),r.elapsed_ms as f64/1000.0));out.push(localization::message(&r.summary,tr));}
  out.join("\n")
 }
}
/// Extract only an explicit tool timestamp, not a guessed timezone.
fn tool_timestamp(log:&str)->Option<&str>{log.lines().filter(|s|{let b=s.as_bytes();b.len()==20&&b[4]==b'-'&&b[7]==b'-'&&b[10]==b','&&b[11]==b' '&&b[14]==b':'&&b[17]==b':'&&b.iter().enumerate().all(|(i,x)|matches!(i,4|7|10|11|14|17)||x.is_ascii_digit())}).last()}
fn metric(ui:&mut egui::Ui,title:&str,value:&str,detail:&str){
 ui.group(|ui|{ui.set_min_width(105.);ui.small(title);ui.label(RichText::new(value).size(22.).strong());ui.small(detail);});
}
pub fn show(ui:&mut egui::Ui,s:&Session,r:Option<&Report>,runtime:bool,tr:bool){
 let success=Color32::from_rgb(45,166,116);let warning=Color32::from_rgb(216,145,40);let bad=Color32::from_rgb(220,81,81);
 ui.group(|ui|{
  let color=match r{Some(r) if r.ok=>success,Some(_)=>bad,None=>ui.visuals().selection.bg_fill};
  ui.horizontal_wrapped(|ui|{if r.is_none(){ui.spinner();}else{ui.label(RichText::new(if r.is_some_and(|x|x.ok){"✓"}else{"!"}).size(26.).color(color).strong());}ui.label(RichText::new(s.title(r,tr)).size(21.).color(color).strong());});
  ui.horizontal_wrapped(|ui|{ui.small(format!("Tunix RS Code {}",crate::project::IDE_VERSION));if let Some(r)=r{ui.small(format!("{:.2} s",r.elapsed_ms as f64/1000.0));if let Some(ts)=tool_timestamp(&r.log){ui.small(format!("{}: {ts}",t(tr,"Tool time","Araç zamanı")));}}});
  ui.separator();
  ui.horizontal_wrapped(|ui|{
   metric(ui,t(tr,"Target","Hedef cihaz"),&s.target.to_uppercase(),t(tr,"Selected model","Seçili model"));
   let tool=match s.tool.as_str(){"PK3"=>"PICkit 3","PK4"=>"PICkit 4","PK5"=>"PICkit 5",_=>&s.tool};
   metric(ui,t(tr,"Programmer","Programlayıcı"),tool,s.serial.as_deref().unwrap_or(t(tr,"Not identified","Henüz tanınmadı")));
   if let Some((w,_,_))=s.flash(){metric(ui,t(tr,"Firmware","Firmware"),&w.to_string(),t(tr,"14-bit program words","14 bit program sözcüğü"));}
   if s.mode!=Mode::Discover{let supply=if s.tool_power{format!("{} V",s.setpoint)}else{t(tr,"External","Harici").into()};metric(ui,t(tr,"Power","Besleme"),&supply,if s.tool_power{t(tr,"PICkit setpoint","PICkit ayarı")}else{t(tr,"Operator supplied","Kullanıcı beslemesi")});}
  });
  if let Some((w,c,f))=s.flash(){ui.add_space(6.);ui.horizontal_wrapped(|ui|{ui.strong(t(tr,"Firmware flash footprint","Firmware Flash kullanımı"));ui.label(format!("{:.2}% · {w} / {c}",f*100.0));});ui.add(egui::ProgressBar::new(f).fill(success).desired_width(ui.available_width()).show_percentage());ui.small(format!("{}: {}",t(tr,"Unused program words in image","Görüntüde kullanılmayan program sözcüğü"),c-w));}
  ui.separator();ui.strong(t(tr,"Session stages","Oturum aşamaları"));
  egui::Grid::new("program_stage_summary").num_columns(2).spacing([12.,7.]).striped(true).show(ui,|ui|{
   for p in PHASES{if !s.relevant(p){continue;}let status=s.stages[ix(p)];
    ui.label(label(p,tr));
    ui.horizontal(|ui|{if status==Status::Running{ui.spinner();}let color=match status{Status::Passed=>success,Status::Failed=>bad,Status::Running=>warning,_=>ui.visuals().weak_text_color()};ui.colored_label(color,status_label(status,tr));});ui.end_row();
   }
   if s.config_verified{ui.label(t(tr,"Configuration memory","Yapılandırma belleği"));ui.colored_label(success,t(tr,"Verified","Doğrulandı"));ui.end_row();}
   if s.reset_requested{ui.label(t(tr,"Reset release","Resetten çıkarma"));ui.colored_label(warning,t(tr,"Requested only","Yalnızca istendi"));ui.end_row();}
   if matches!(s.mode,Mode::Program|Mode::Verify){ui.label(t(tr,"Physical runtime test","Fiziksel çalışma testi"));ui.colored_label(if runtime{success}else{warning},if runtime{t(tr,"Operator observed","Kullanıcı gözlemledi")}else{t(tr,"Not observed","Gözlemlenmedi")});ui.end_row();}
  });
  if let Some(id)=&s.identity{ui.small(localization::message(id,tr));}
  if s.mode!=Mode::Discover{ui.small(t(tr,"Power settings and connection success do not constitute a measured VDD.","Besleme ayarı ve bağlantı başarısı ölçülmüş VDD anlamına gelmez."));}
  if let Some(r)=r{ui.add_space(4.);ui.label(localization::message(&r.summary,tr));if ui.button(t(tr,"Copy session summary","Oturum özetini kopyala")).clicked(){ui.ctx().copy_text(s.summary(Some(r),runtime,tr));}}
 });
}
#[cfg(test)]mod tests{
 use super::*;use std::path::PathBuf;
 fn request()->Request{Request{exe:PathBuf::new(),tool:"PK3".into(),target:"pic16f887".into(),mode:Mode::Program,hex:None,voltage:String::new(),tool_power:true,setpoint:"4.75".into(),low_load:true,wiring:true,confirmed:true,release:true,experimental_id:false}}
 #[test]fn partial_failure_does_not_hide_program_success(){let mut s=Session::new(&request());s.evidence(Evidence::HexWords(992));s.phase(Phase::Program,true);s.phase(Phase::Verify,false);let r=Report{mode:Mode::Program,ok:false,summary:"Verify failed".into(),log:String::new(),elapsed_ms:1000};s.finish(&r);assert_eq!(s.stages[ix(Phase::Program)],Status::Passed);assert_eq!(s.stages[ix(Phase::Verify)],Status::Failed);assert_eq!(s.flash().unwrap().0,992);assert_eq!(s.flash().unwrap().1,8192);assert!(s.summary(Some(&r),false,true).contains("Gözlemlenmedi")||s.summary(Some(&r),false,true).contains("gözlemlenmedi"));assert!(!s.config_verified);}
 #[test]fn evidence_and_timestamp(){let mut s=Session::new(&request());assert!(s.flash().is_none());s.evidence(Evidence::HexWords(992));s.evidence(Evidence::ResetRequested);assert!(s.summary(None,false,false).contains("execution not proven"));assert_eq!(tool_timestamp("2026-12-03, 18:37:12\n2026-12-03, 18:37:30"),Some("2026-12-03, 18:37:30"));assert!(tool_timestamp("not a date").is_none());}
}
