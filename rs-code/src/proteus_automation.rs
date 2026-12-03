//! Windows-only, explicit UI automation. No native binary mutation.
use eframe::egui::{self,Color32};
use std::{path::{Path,PathBuf},sync::mpsc::{self,Receiver}};
#[derive(Default)]
pub struct View{exe:Option<PathBuf>,title:String,dialog:String,field:String,clock_id:String,clock_value:String,approved:bool,output:String,job:Option<Receiver<String>>}
fn project_path(p:&Path)->Result<PathBuf,String>{
 let p=p.canonicalize().map_err(|e|e.to_string())?;
 if !p.is_file()||!p.extension().is_some_and(|x|x.to_string_lossy().eq_ignore_ascii_case("pdsprj")){return Err("Select an existing .pdsprj project.".into());}Ok(p)
}
fn backup(p:&Path)->Result<PathBuf,String>{
 use std::io::{Read,Write};
 let p=project_path(p)?;let parent=p.parent().ok_or("No project parent")?;
 let name=p.file_name().unwrap_or_default().to_string_lossy();
 let mut input=std::fs::File::open(&p).map_err(|e|e.to_string())?;
 if input.metadata().map_err(|e|e.to_string())?.len()>256*1024*1024{return Err("Project exceeds backup limit (256 MiB).".into());}
 let mut out=tempfile::Builder::new().prefix(&format!("{name}.rs-backup-")).suffix(".pdsbak").tempfile_in(parent).map_err(|e|e.to_string())?;
 let n=std::io::copy(&mut Read::by_ref(&mut input).take(256*1024*1024+1),&mut out).map_err(|e|e.to_string())?;
 if n>256*1024*1024{return Err("Project changed or exceeds backup limit.".into());}
 out.flush().map_err(|e|e.to_string())?;out.as_file().sync_all().map_err(|e|e.to_string())?;
 let (_,path)=out.keep().map_err(|e|e.to_string())?;Ok(path)
}
#[cfg(windows)]
fn launch(exe:&Path,project:&Path)->Result<(),String>{
 let exe=exe.canonicalize().map_err(|e|e.to_string())?;
 if !exe.is_file()||!exe.file_name().is_some_and(|s|s.to_string_lossy().eq_ignore_ascii_case("PDS.exe")){return Err("Select the installed PDS.exe.".into());}
 std::process::Command::new(exe).arg(project_path(project)?).spawn().map_err(|e|e.to_string())?;Ok(())
}
#[cfg(windows)]
fn execute(env:Vec<(&'static str,String)>)->String{
 use std::{io::{Read,Write},process::{Command,Stdio},time::{Duration,Instant}};
 let run=(||->Result<String,String>{
 let dir=tempfile::tempdir().map_err(|e|e.to_string())?;
 let script=dir.path().join("proteus-automation.ps1");std::fs::write(&script,include_str!("../tools/proteus-automation.ps1")).map_err(|e|e.to_string())?;
 let stdout=dir.path().join("stdout.txt");let stderr=dir.path().join("stderr.txt");
 let root=std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?;
 let ps=PathBuf::from(root).join("System32/WindowsPowerShell/v1.0/powershell.exe");
 let mut child=Command::new(ps).args(["-NoProfile","-NonInteractive","-STA","-File"]).arg(script).envs(env).stdin(Stdio::null()).stdout(std::fs::File::create(&stdout).map_err(|e|e.to_string())?).stderr(std::fs::File::create(&stderr).map_err(|e|e.to_string())?).spawn().map_err(|e|e.to_string())?;
 let start=Instant::now();let status=loop{match child.try_wait(){Ok(Some(s))=>break s,Ok(None) if start.elapsed()<Duration::from_secs(20)=>std::thread::sleep(Duration::from_millis(100)),_=>{let _=child.kill();let _=child.wait();return Err("Automation timeout/wait failure; Proteus state unknown. Inspect manually.".into());}}};
 let read=|p:&Path|->Result<String,String>{let mut b=Vec::new();std::fs::File::open(p).map_err(|e|e.to_string())?.take(65537).read_to_end(&mut b).map_err(|e|e.to_string())?;Ok(String::from_utf8_lossy(&b).into_owned())};
 Ok(format!("Automation process: {status}\n{}\n{}",read(&stdout)?,read(&stderr)?))
 })();run.unwrap_or_else(|e|e)
}
impl View{
 pub fn busy(&self)->bool{self.job.is_some()}
 pub fn poll(&mut self,ctx:&egui::Context){if let Some(rx)=&self.job{match rx.try_recv(){Ok(result)=>{self.output.push_str(&result);self.job=None;},Err(mpsc::TryRecvError::Disconnected)=>{self.output.push_str("\nAutomation worker disconnected; inspect Proteus.");self.job=None;},Err(_)=>ctx.request_repaint_after(std::time::Duration::from_millis(100))}}}
 pub fn invalidate_selection(&mut self){self.approved=false;self.title.clear();self.dialog.clear();self.field.clear();self.clock_id.clear();}
 #[cfg(windows)]
 fn start(&mut self,op:&str,project:Option<&Path>,hex:Option<&Path>,clock_hz:Option<u32>)->Result<(),String>{
 if self.job.is_some(){return Err("Automation already active.".into());}
 let mut env=vec![("RS_OP",op.to_owned())];
 if op!="list"{
 let exe=self.exe.as_ref().ok_or("Select installed PDS.exe")?.canonicalize().map_err(|e|e.to_string())?;
 if !exe.is_file()||!exe.file_name().is_some_and(|s|s.to_string_lossy().eq_ignore_ascii_case("PDS.exe")){return Err("Select installed PDS.exe".into());}
 let p=project_path(project.ok_or("Select Proteus project")?)?;
 let stem=p.file_stem().and_then(|s|s.to_str()).ok_or("Invalid project name")?;
 if !self.approved||self.title.trim().is_empty()||!self.title.to_lowercase().contains(&stem.to_lowercase()){return Err("Confirm exact project window and selected file before automation.".into());}
 env.extend([("RS_EXE",exe.to_string_lossy().into_owned()),("RS_TITLE",self.title.clone()),("RS_DIALOG",self.dialog.clone()),("RS_FIELD",self.field.clone()),("RS_CLOCK_ID",self.clock_id.clone()),("RS_CLOCK",self.clock_value.clone())]);
 if op=="edit"{
 let hex=hex.ok_or("Build and export current HEX first")?.canonicalize().map_err(|e|e.to_string())?;
 if !hex.is_file()||!hex.extension().is_some_and(|s|s.to_string_lossy().eq_ignore_ascii_case("hex")){return Err("Current HEX unavailable".into());}
 if !self.clock_id.trim().is_empty(){let hz=clock_hz.ok_or("Project clock unavailable")?;if self.clock_value.trim()!=hz.to_string(){return Err(format!("Clock draft must be the TRS clock in Hz: {hz}"));}}
 env.push(("RS_HEX",hex.to_string_lossy().into_owned()));
 }
 if op=="save"{let path=backup(&p)?;self.output=format!("Backup: {}\n",path.display());}
 }
 if op!="save"{self.output.clear();}
 let(tx,rx)=mpsc::channel();self.job=Some(rx);std::thread::spawn(move||{let _=tx.send(execute(env));});Ok(())
 }
 pub fn show(&mut self,ui:&mut egui::Ui,project:Option<&Path>,hex:Option<&Path>,clock:Option<u32>,tr:bool){
 let t=|en,translation|crate::loc(tr,en,translation);
 ui.group(|ui|{
 ui.heading(t("Proteus automation (experimental)","Proteus otomasyonu (deneysel)"));
 ui.small(t("Windows UI automation, not a native file API. Requires a licensed local Proteus installation. Commands sent are not confirmed simulation outcomes.","Windows arayüz otomasyonu; yerel dosya API'si değildir. Lisanslı yerel Proteus gerekir. Gönderilen komut, simülasyon sonucunun doğrulandığı anlamına gelmez."));
 #[cfg(not(windows))]{let _=(project,hex,clock);ui.colored_label(Color32::YELLOW,t("Windows only","Yalnız Windows"));}
 #[cfg(windows)]{
 self.poll(ui.ctx());if self.busy(){ui.spinner();}
 let idle=self.job.is_none();let mut op=None;
 ui.add_enabled_ui(idle,|ui|{
 ui.horizontal_wrapped(|ui|{if ui.button(t("Select PDS.exe","PDS.exe seç")).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Executable",&["exe"]).pick_file(){self.exe=Some(p);self.approved=false;}}
 if let Some(p)=&self.exe{ui.small(p.display().to_string());}
 if ui.add_enabled(self.exe.is_some()&&project.is_some(),egui::Button::new(t("Open selected project in Proteus","Seçilen projeyi Proteus'ta aç"))).clicked(){if let (Some(exe),Some(p))=(&self.exe,project){self.output=match launch(exe,p){Ok(())=>t("Launch requested","Açma istendi").into(),Err(e)=>e};}}});
 if ui.button(t("List open Proteus windows","Açık Proteus pencerelerini tara")).clicked(){op=Some("list");}
 let scanned:Vec<(String,String)>=self.output.lines().filter_map(|l|{let (_,rest)=l.strip_prefix("PID ")?.split_once(" | TITLE ")?;let (title,exe)=rest.rsplit_once(" | EXE ")?;Some((title.to_owned(),exe.to_owned()))}).collect();
 if !scanned.is_empty(){ui.strong(t("Detected windows (select, then confirm)","Tespit edilen pencereler (seç ve doğrula)"));for (title,exe) in scanned{if ui.button(&title).on_hover_text(&exe).clicked(){self.title=title;self.exe=Some(PathBuf::from(exe));self.approved=false;}}}
 ui.label(t("Exact main window title from scan","Taramadan tam ana pencere başlığı"));if ui.text_edit_singleline(&mut self.title).changed(){self.approved=false;}
 ui.checkbox(&mut self.approved,t("I confirmed this window is the selected project, with the intended component; no other automation.","Bu pencerenin seçili proje ve doğru bileşene ait olduğunu, başka otomasyon olmadığını doğruladım."));
 let enabled=self.approved&&self.exe.is_some()&&project.is_some();
 ui.horizontal_wrapped(|ui|{for (cmd,label) in [("run",t("Run F12","Çalıştır F12")),("pause",t("Pause","Duraklat")),("stop",t("Stop","Durdur"))]{if ui.add_enabled(enabled,egui::Button::new(label)).clicked(){op=Some(cmd);}}});
 ui.separator();ui.strong(t("Component property editor","Bileşen özellik düzenleyicisi"));
 ui.small(t("Stop simulation, manually open the intended MCU Edit Component dialog. Enter its exact title, inspect fields, then choose the correct AutomationIds. No blind clicks.","Simülasyonu durdur, doğru MCU'nun özellik penceresini aç. Tam başlığı gir, alanları tara ve doğru AutomationId değerlerini seç. Kör tıklama yapılmaz."));
 ui.label(t("Dialog title","Özellik penceresi başlığı"));ui.text_edit_singleline(&mut self.dialog);
 if ui.add_enabled(enabled,egui::Button::new(t("Inspect editable fields","Düzenlenebilir alanları tara"))).clicked(){op=Some("inspect");}
 ui.label(t("Program File AutomationId","Program File AutomationId"));ui.text_edit_singleline(&mut self.field);
 ui.label(t("Optional clock field AutomationId","İsteğe bağlı saat alanı AutomationId"));ui.text_edit_singleline(&mut self.clock_id);
 if let Some(hz)=clock{ui.small(format!("TRS: {hz} Hz"));if ui.button(t("Use TRS clock in Hz","TRS saatini Hz olarak kullan")).clicked(){self.clock_value=hz.to_string();}}
 if !self.clock_id.is_empty(){ui.text_edit_singleline(&mut self.clock_value);}
 if ui.add_enabled(enabled&&hex.is_some()&&!self.field.is_empty(),egui::Button::new(t("Set and read back properties","Özellikleri otomatik yaz ve geri oku"))).clicked(){op=Some("edit");}
 ui.small(t("Review and accept the dialog in Proteus. Then save from RS Code with a backup. The save result must be verified in Proteus.","Proteus'ta alanları incele ve pencereyi onayla. Ardından RS Code'dan yedekli kaydet. Kaydetme sonucu Proteus'ta doğrulanmalı."));
 if ui.add_enabled(enabled,egui::Button::new(t("Backup selected project & send Save","Seçili projeyi yedekle ve Kaydet gönder"))).clicked(){op=Some("save");}
 });
 if let Some(op)=op{if let Err(e)=self.start(op,project,hex,clock){self.output=e;}}
 }
 if !self.output.is_empty(){ui.horizontal(|ui|{if ui.button(t("Copy automation log","Otomasyon kaydını kopyala")).clicked(){ui.ctx().copy_text(self.output.clone());}});egui::ScrollArea::vertical().id_salt("proteus_automation_output").max_height(200.).show(ui,|ui|{ui.monospace(&self.output);});}
 });
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn backup_preserves_project(){let d=tempfile::tempdir().unwrap();let p=d.path().join("lab.pdsprj");std::fs::write(&p,b"native project fixture").unwrap();let a=backup(&p).unwrap();let b=backup(&p).unwrap();assert_ne!(a,b);assert_eq!(std::fs::read(a).unwrap(),std::fs::read(&p).unwrap());assert_eq!(std::fs::read(b).unwrap(),b"native project fixture");assert!(backup(&d.path().join("missing.pdsprj")).is_err());}}
