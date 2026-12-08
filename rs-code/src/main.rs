#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Key, Modifiers};
use rfd::FileDialog;
use serde::{Deserialize,Serialize};
use std::{fs,path::{Path,PathBuf},time::Instant};
mod project;
mod highlight;
mod learn;
mod package_view;
mod signal_studio;
mod proteus_bridge;
mod proteus_automation;
mod external_trace;
mod proteus_link;
mod lab;
mod recovery;
mod safe_io;
mod icons;
#[cfg(test)] mod inspector_tests;
use icons::{button as tool, Icon};
mod start_center;
mod intelligence;
mod suite;
mod programmer;
mod programmer_dashboard;
mod memory_tools;
mod localization;
mod hardware;
mod assembly_scene;
mod custom_circuit;
mod virtual_circuit;
mod virtual_instruments;
mod avr;
mod updates;
mod doctor;
mod release_archive;
mod bench;
mod guided_lab;
mod workbench_style;
mod feedback;
mod adc_studio;
mod uart_studio;
use rustpic::simulator::Machine;
use intelligence::{Extension,Check};
use learn::Book;
use project::{Project,Manifest,R,io,IDE_VERSION};

const BLINK:&str=include_str!("../../examples/blink/main.rs");
const ARITH:&str=include_str!("../../examples/arithmetic/main.rs");
const JHD:&str=include_str!("../../examples/calculator_jhd/main.rs");
const PCF:&str=include_str!("../../examples/calculator/main.rs");
const EMPTY:&str="fn main() {\n    loop {\n        // Your code here\n    }\n}\n";
const TEMPLATES:[(&str,&str);6]=[("Empty",EMPTY),("GPIO Blink",BLINK),("Arithmetic",ARITH),("Calculator - JHD I2C",JHD),("Calculator - PCF8574 I2C",PCF),("Experiment 6 · PWM motor",include_str!("../../examples/experiment6/main.rs"))];
fn template_name(i:usize,tr:bool)->&'static str{
    if tr{["Boş proje","GPIO LED yakıp söndürme","Aritmetik","Hesap makinesi - JHD I2C","Hesap makinesi - PCF8574 I2C","Deney 6 · PWM motor"][i]}else{TEMPLATES[i].0}
}
const ACCENT:Color32=Color32::from_rgb(74,169,224);
fn loc<'a>(turkish:bool,en:&'a str,tr:&'a str)->&'a str { if turkish {tr}else{en} }
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
enum Theme { Tunix,Dark,Light,Graphite,Ocean,Forest,Paper,HighContrast }
impl Theme {fn light(self)->bool{matches!(self,Self::Light|Self::Paper)}fn name(self)->&'static str{match self{Self::Tunix=>"Tunix Midnight",Self::Dark=>"Dark",Self::Light=>"Light",Self::Graphite=>"Graphite",Self::Ocean=>"Ocean",Self::Forest=>"Forest",Self::Paper=>"Paper",Self::HighContrast=>"High Contrast"}}}
const THEMES:[Theme;8]=[Theme::Tunix,Theme::Dark,Theme::Light,Theme::Graphite,Theme::Ocean,Theme::Forest,Theme::Paper,Theme::HighContrast];
#[derive(Serialize,Deserialize)]
#[serde(default)]
struct Settings { theme:Theme,font_size:f32,recent:Vec<PathBuf>,highlight:bool,turkish:bool,focus:bool,live_check:bool,completion:bool,extensions:Vec<Extension>,disabled_extensions:Vec<String>,show_explorer:bool,show_console:bool,preview_updates:bool,program_history:Vec<memory_tools::History>,ui_font_size:f32 }
impl Default for Settings {
    fn default()->Self{Self{theme:Theme::Tunix,font_size:15.0,recent:Vec::new(),highlight:true,turkish:true,focus:false,live_check:true,completion:true,extensions:Vec::new(),disabled_extensions:Vec::new(),show_explorer:true,show_console:true,preview_updates:true,program_history:Vec::new(),ui_font_size:14.0}}
}
struct Doc { id:u64,path:Option<PathBuf>,text:String,saved:String,recovered:bool }
impl Doc {
    fn dirty(&self)->bool{self.recovered || self.text!=self.saved || self.path.is_none()&&!self.text.is_empty()}
    fn name(&self)->String{self.path.as_ref().and_then(|p|p.file_name()).map(|x|x.to_string_lossy().into_owned()).unwrap_or_else(||format!("untitled-{}.rs",self.id))}
}
struct Artifact { build:rustpic::Build, name:String, elapsed_ms:u128, output:Option<PathBuf>, hardware:Option<hardware::Board>, project_path:Option<PathBuf> }
#[derive(Clone,Copy)]
enum Action { NewFile,NewProject,OpenFile,OpenProject,CloseProject,Save,SaveAs,SaveAll,CloseTab,Build,BuildProject,Export,Refresh,ProjectSettings,Find,About,Guide,Course,Home,Focus,ToggleLanguage,OpenOutput,Extensions,Devices,Check,Format,Debug,Programmer,Market,Assistant,Preferences,Updates,Toolchains,Doctor,Archive,Bench,GuidedLab,Feedback,GettingStarted,GoTo,AvrUpload,Hardware,Proteus }
#[derive(Clone,Copy)]
enum CloseAction { Tab(usize), Exit }
struct Suite {
 uart_studio:uart_studio::View,
 wiring_guide:assembly_scene::View,instruments:virtual_instruments::View,circuit_lab:virtual_circuit::View,assembly_preview:assembly_scene::View,proteus:proteus_bridge::View,package_view:package_view::View,signal_view:signal_studio::View,sim_budget:usize,
 debug:bool,machine:Option<Machine>,running:bool,breakpoint:String,ram_bank:usize,momentary:bool,inspector:usize,input_port:usize,inputs:[u8;4],sim_message:String,
 firmware_only:bool,programmer:bool,ipe_path:String,tool:String,confirm_program:bool,experimental_id:bool,program_log:String,program_job:Option<programmer::Job>,program_report:Option<programmer::Report>,program_dashboard:Option<programmer_dashboard::Session>,program_live:String,program_readback:Option<memory_tools::Image>,program_memory_page:usize,program_config_draft:String,program_paths:Vec<PathBuf>,program_voltage:String,program_tool_power:bool,program_setpoint:String,program_low_load:bool,program_pasted_log:String,program_wiring:bool,program_release:bool,program_runtime:bool,
 market:bool,market_query:String,assistant:bool,model:String,prompt:String,answer:String,include_source:bool,ai_job:Option<suite::Job>,
}
impl Default for Suite{fn default()->Self{Self{uart_studio:Default::default(),wiring_guide:Default::default(),instruments:Default::default(),circuit_lab:Default::default(),assembly_preview:Default::default(),proteus:Default::default(),package_view:Default::default(),signal_view:Default::default(),sim_budget:20000,debug:false,machine:None,running:false,breakpoint:"0000".into(),ram_bank:0,momentary:false,inspector:0,input_port:0,inputs:[0;4],sim_message:String::new(),firmware_only:false,programmer:false,ipe_path:String::new(),tool:"PK3".into(),confirm_program:false,experimental_id:false,program_log:String::new(),program_job:None,program_report:None,program_dashboard:None,program_live:String::new(),program_readback:None,program_memory_page:0,program_config_draft:String::new(),program_paths:Vec::new(),program_voltage:String::new(),program_tool_power:false,program_setpoint:"4.75".into(),program_low_load:false,program_pasted_log:String::new(),program_wiring:false,program_release:false,program_runtime:false,market:false,market_query:String::new(),assistant:false,model:"qwen2.5-coder:3b".into(),prompt:String::new(),answer:String::new(),include_source:false,ai_job:None}}}
#[derive(Clone,Copy,PartialEq,Eq)]enum Panel{Workspace,Settings,Updates,Toolchains,Doctor,Archive,Bench,GuidedLab,Feedback}
struct Shell {
 panel:Panel,errors_only:bool,doctor:doctor::View,archive:release_archive::View,bench:bench::View,guided:guided_lab::View,feedback:feedback::View,
 update_job:Option<std::sync::mpsc::Receiver<Result<Option<updates::Info>,String>>>,update_info:Option<updates::Info>,update_status:String,
 avr_job:Option<avr::Job>,avr_hex:Option<PathBuf>,avr_content:Option<String>,avr_stale:bool,trust_open:bool,
 upload_open:bool,upload_confirm:bool,serial_port:String,old_bootloader:bool,upload_job:Option<suite::Job>,upload_log:String,
 tool_job:Option<suite::Job>,tool_log:String,
}
impl Default for Shell{fn default()->Self{Self{panel:Panel::Workspace,errors_only:false,doctor:Default::default(),archive:Default::default(),bench:Default::default(),guided:Default::default(),feedback:Default::default(),update_job:None,update_info:None,update_status:String::new(),avr_job:None,avr_hex:None,avr_content:None,avr_stale:false,trust_open:false,upload_open:false,upload_confirm:false,serial_port:"COM3".into(),old_bootloader:false,upload_job:None,upload_log:String::new(),tool_job:None,tool_log:String::new()}}}

struct Ide {
    recovery:Option<recovery::Recovery>, recovery_choices:Vec<PathBuf>,
    pages:Vec<learn::Lesson>, page_errors:Vec<String>, lab:lab::Lab, start:start_center::Start,
    settings:Settings, docs:Vec<Doc>, active:usize, next_id:u64,
    project:Option<Project>, files:Vec<PathBuf>, artifact:Option<Artifact>,
    logs:Vec<(String,bool)>, last_status:String,
    new_project:bool, project_name:String, template:usize, new_target:String, new_project_parent:Option<PathBuf>, new_project_error:Option<String>,
    editing_manifest:Option<Manifest>,
    close:Option<CloseAction>, allow_exit:bool,
    about:bool, search:bool, find:String, replacement:String, show_hex:bool,show_listing:bool,
    selected_target:String,
    suite:Suite,
    hardware:hardware::View,
    shell:Shell,
    outline:Vec<(String,usize)>, jump_line:Option<usize>, jump_col:usize, go_to:Option<String>, register_query:String, fix_notice:String, pending_fix:Option<intelligence::FixProposal>,extensions_open:bool, devices_open:bool, device_query:String, check:Option<Check>, check_key:Option<(u64,String,String)>, last_edit:Instant, caret:usize, complete:bool,
    book:Option<Book>, lesson:usize, lesson_query:String, home:bool, palette:bool, command_query:String,
}
impl Ide {
    fn new(cc:&eframe::CreationContext<'_>)->Self{
        let stored=cc.storage.and_then(|s|s.get_string("rs-code-settings"));
        let first_run=stored.is_none();
        let mut settings:Settings=stored.and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        settings.ui_font_size=settings.ui_font_size.clamp(12.0,22.0);
        settings.font_size=settings.font_size.clamp(10.0,26.0);
        settings.extensions.retain(|e|e.id!="tunix-core"&&e.validate().is_ok());
        let turkish=settings.turkish;
        let (pages,page_errors)=learn::load();
        let (recovery,recovery_error)=match recovery::Recovery::open(){Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e.to_string()))};
        let recovery_choices=recovery.as_ref().map(|r|r.available()).unwrap_or_default();
        let mut app=Self{recovery,recovery_choices,pages,page_errors,lab:Default::default(),start:Default::default(),settings,docs:Vec::new(),active:0,next_id:1,project:None,files:Vec::new(),artifact:None,
            logs:vec![(loc(turkish,"Tunix RS Code ready. Native RustPIC compiler loaded.","Tunix RS Code hazır. Yerleşik RustPIC derleyicisi yüklendi.").into(),false)],
            last_status:loc(turkish,"Ready","Hazır").into(),new_project:false,project_name:"my_pic_project".into(),template:1,new_target:rustpic::TARGET.into(),new_project_parent:None,new_project_error:None,
            editing_manifest:None,close:None,allow_exit:false,about:false,search:false,find:String::new(),replacement:String::new(),show_hex:false,show_listing:false,selected_target:rustpic::TARGET.into(),suite:Suite::default(),hardware:hardware::View::default(),shell:Shell::default(),outline:Vec::new(),jump_line:None,jump_col:1,go_to:None,register_query:String::new(),fix_notice:String::new(),pending_fix:None,extensions_open:false,devices_open:false,device_query:String::new(),check:None,check_key:None,last_edit:Instant::now(),caret:0,complete:false,book:None,lesson:0,lesson_query:String::new(),home:true,palette:false,command_query:String::new()};
        if first_run&&app.recovery_choices.is_empty(){app.start.page=start_center::Page::Welcome;}
        app.apply_theme(&cc.egui_ctx);
        if let Some(e)=recovery_error{app.log(format!("{}: {e}",loc(turkish,"Crash recovery unavailable","Çökme kurtarması kullanılamıyor")),true);}
        if let Some(arg)=std::env::args_os().nth(1){
            let path=PathBuf::from(arg);
            let result=if path.extension().and_then(|e|e.to_str())==Some("trs"){app.load_project(&path)}else{app.open_doc(&path).map(|_|())};
            if let Err(e)=result{app.log(e,true);}
        }
        app
    }
    fn apply_theme(&self,ctx:&egui::Context){
        let mut v=if self.settings.theme.light(){egui::Visuals::light()}else{egui::Visuals::dark()};
        let palette=match self.settings.theme {
            Theme::Graphite=>Some(([27,29,33],[34,37,43],[18,20,24],[53,57,65])),
            Theme::Ocean=>Some(([13,28,42],[19,42,60],[9,20,32],[28,65,88])),
            Theme::Forest=>Some(([19,34,30],[27,47,39],[12,25,21],[42,72,58])),
            Theme::Paper=>Some(([245,242,234],[252,249,242],[255,253,248],[228,221,207])),
            Theme::HighContrast=>Some(([0,0,0],[12,12,12],[0,0,0],[45,45,45])),
            _=>None,
        };
        if let Some((panel,window,editor,button))=palette {
            let rgb=|v:[u8;3]|Color32::from_rgb(v[0],v[1],v[2]);
            v.panel_fill=rgb(panel);v.window_fill=rgb(window);v.extreme_bg_color=rgb(editor);
            v.widgets.inactive.bg_fill=rgb(button);v.widgets.inactive.weak_bg_fill=rgb(button);
        }
        if self.settings.theme==Theme::HighContrast{v.override_text_color=Some(Color32::WHITE);v.selection.bg_fill=Color32::from_rgb(0,80,170);}
        workbench_style::chrome(&mut v,self.settings.theme==Theme::Tunix,self.settings.theme==Theme::HighContrast);
        ctx.set_visuals(v);
        let mut style=(*ctx.style()).clone();
        style.spacing.item_spacing=egui::vec2(8.0,5.0);
        style.spacing.button_padding=egui::vec2(8.0,4.0);
        style.spacing.interact_size.y=27.0;
        let size=self.settings.ui_font_size;
        style.spacing.interact_size.y=(size+9.0).max(24.0);
        style.text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(size));
        style.text_styles.insert(egui::TextStyle::Button,egui::FontId::proportional(size-1.0));
        style.text_styles.insert(egui::TextStyle::Heading,egui::FontId::proportional(size+7.0));
        style.text_styles.insert(egui::TextStyle::Small,egui::FontId::proportional((size-2.0).max(11.0)));
        style.text_styles.insert(egui::TextStyle::Monospace,egui::FontId::monospace(self.settings.font_size));
        ctx.set_style(style);
    }
    fn log(&mut self,msg:impl Into<String>,error:bool){
        let msg=msg.into();self.last_status=msg.clone();self.logs.push((msg,error));
        if self.logs.len()>300{self.logs.drain(..100);}
    }
    fn invalidate(&mut self){self.suite.uart_studio=Default::default();self.suite.wiring_guide.reset_confirmations();self.suite.program_runtime=false;self.suite.program_report=None;self.lab.erase_confirm=false;self.shell.avr_content=None;self.shell.avr_hex=None;self.shell.avr_stale=true;self.shell.upload_confirm=false;self.suite.running=false;self.suite.machine=None;self.suite.confirm_program=false;self.suite.experimental_id=false;self.artifact=None;self.show_hex=false;self.show_listing=false;self.check=None;self.check_key=None;self.outline.clear();self.fix_notice.clear();self.pending_fix=None;self.jump_line=None;self.last_edit=Instant::now();}
    fn add_doc(&mut self,path:Option<PathBuf>,text:String,saved:String)->usize{
        let id=self.next_id;self.next_id+=1;
        self.shell.panel=Panel::Workspace;self.home=false;self.book=None;self.caret=0;self.complete=false;self.docs.push(Doc{id,path,text,saved,recovered:false});self.active=self.docs.len()-1;self.active
    }
    fn active_doc(&self)->Option<&Doc>{self.docs.get(self.active)}
    fn read_source(path:&Path)->R<String>{
        if path.extension().and_then(|x|x.to_str())!=Some("rs"){return Err("Select a .rs source file".into());}
        io(safe_io::read_text(path,safe_io::SOURCE_LIMIT))
    }
    fn open_doc(&mut self,path:&Path)->R<usize>{
        let path=io(path.canonicalize())?;
        if let Some(i)=self.docs.iter().position(|d|d.path.as_ref()==Some(&path)){self.active=i;self.home=false;self.book=None;self.caret=0;self.complete=false;return Ok(i);}
        let source=Self::read_source(&path)?;
        let i=self.add_doc(Some(path),source.clone(),source);
        self.log(format!("{}: {}",loc(self.settings.turkish,"Opened","Açıldı"),self.docs[i].name()),false);Ok(i)
    }
    fn refresh(&mut self){self.files=self.project.as_ref().map(Project::sources).unwrap_or_default();}
    fn attach_project(&mut self,p:Project)->R<()>{
        if self.hardware.dirty(){self.hardware.open=true;return Err("Save or reload hardware draft before changing project".into());}
        self.lab.stream=None;
        let entry=p.entry()?;self.open_doc(&entry)?;
        self.selected_target=p.manifest.target.clone();
        self.settings.recent.retain(|x|x!=&p.path);
        self.settings.recent.insert(0,p.path.clone());self.settings.recent.truncate(10);
        self.log(format!("Project {} v{}",p.manifest.name,p.manifest.version),false);
        self.hardware=hardware::View::default();self.suite.firmware_only=false;self.project=Some(p);self.refresh();self.invalidate();Ok(())
    }
    fn load_project(&mut self,path:&Path)->R<()>{self.attach_project(Project::open(path)?)}
    fn file_dialog(&self)->FileDialog{
        let d=FileDialog::new();
        if let Some(p)=&self.project{d.set_directory(p.root())}else{d}
    }
    fn save_doc(&mut self,i:usize,as_new:bool)->R<bool>{
        if i>=self.docs.len(){return Ok(false);}
        let current=self.docs[i].path.clone();
        let path=if as_new||current.is_none(){
            let Some(mut p)=self.file_dialog().add_filter("Rust source",&["rs"]).set_file_name(self.docs[i].name()).save_file() else{return Ok(false);};
            if p.extension().is_none(){p.set_extension("rs");}
            if p.extension().and_then(|e|e.to_str())!=Some("rs"){return Err("Save source as .rs".into());}
            p
        }else{current.unwrap()};
        if path.exists(){
            let actual=io(path.canonicalize())?;
            if self.docs.iter().enumerate().any(|(j,d)|j!=i&&d.path.as_ref()==Some(&actual)){return Err("That file is already open in another tab".into());}
        }
        let same_path=self.docs[i].path.as_ref().is_some_and(|old|old==&path||path.canonicalize().ok().as_ref()==Some(old));
        let expected=if same_path{Some(self.docs[i].saved.as_bytes())}else{None};
        io(safe_io::write(&path,self.docs[i].text.as_bytes(),expected,safe_io::SOURCE_LIMIT))?;
        let actual=io(path.canonicalize())?;
        self.docs[i].path=Some(actual.clone());self.docs[i].saved=self.docs[i].text.clone();self.docs[i].recovered=false;
        self.log(format!("{}: {}",loc(self.settings.turkish,"Saved","Kaydedildi"),actual.display()),false);self.refresh();Ok(true)
    }
    fn save_all(&mut self)->R<bool>{
        for i in 0..self.docs.len(){if self.docs[i].dirty()&&!self.save_doc(i,false)?{return Ok(false);}}
        Ok(true)
    }
    fn remove_doc(&mut self,i:usize){
        if i>=self.docs.len(){return;}
        self.docs.remove(i);
        self.active=if self.docs.is_empty(){0}else if self.active>i{self.active-1}else{self.active.min(self.docs.len()-1)};
        self.invalidate();
    }
    fn request_close(&mut self,i:usize){
        if self.docs.get(i).is_some_and(Doc::dirty){self.close=Some(CloseAction::Tab(i));}else{self.remove_doc(i);}
    }
    // Explicit, session-local choice. Never change policy merely by closing the designer.
    fn set_firmware_only(&mut self,enabled:bool){
        if self.suite.firmware_only==enabled{return;}
        self.suite.firmware_only=enabled;
        // Preserve the selected supply; require renewed physical confirmation.
        self.suite.program_voltage.clear();self.suite.program_wiring=false;self.suite.program_low_load=false;
        self.invalidate();
    }
    fn firmware_only_active(&self)->bool{self.project.is_some()&&self.suite.firmware_only}
    fn firmware_only_ready(&self)->bool{
        self.firmware_only_active()&&self.project.as_ref().is_some_and(|p|
            self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.is_none()))
    }
    fn build(&mut self,project_build:bool)->R<()>{
        if avr::is_avr(&self.selected_target){return self.request_avr_build(project_build);}
        self.invalidate();
        let (source,name,target,clock,project)=if project_build {
            let p=self.project.clone().ok_or("Open a .trs project first")?;
            let mut parts=Vec::new();
            let mut total=0usize;
            for file in p.compilation_files()?{
                let text=if let Some(d)=self.docs.iter().find(|d|d.path.as_ref()==Some(&file)){d.text.clone()}else{Self::read_source(&file)?};
                total+=text.len();if total>1_000_000{return Err("Combined source exceeds 1 MB".into());}
                parts.push(text);
            }
            let text=parts.join("\n");
            (text,p.manifest.name.clone(),p.manifest.target.clone(),p.manifest.clock_hz,Some(p))
        }else{
            let d=self.active_doc().ok_or("Open or create a source file first")?;
            (d.text.clone(),Path::new(&d.name()).file_stem().unwrap_or_default().to_string_lossy().into_owned(),self.selected_target.clone(),rustpic::CLOCK_HZ,None)
        };
        self.log(format!("{} {name} | {target} | 4 MHz | RustPIC {}",loc(self.settings.turkish,"Building","Derleniyor"),rustpic::VERSION),false);
        self.log(loc(self.settings.turkish,"Compiling current editor buffer (unsaved changes included).","Editördeki güncel içerik derleniyor (kaydedilmemiş değişiklikler dahil)."),false);
        if source.len()>1_000_000{return Err("Source exceeds 1 MB build limit".into());}
        let independent=project_build&&self.firmware_only_active();
        if project_build&&!independent&&self.hardware.dirty(){return Err("Save or reload the hardware draft before F5".into());}
        let hw=if independent{
            self.log(loc(self.settings.turkish,"Firmware-only build: hardware model not checked; standard programmer electrical checks and physical review required.","Yalnız firmware derlemesi: donanım modeli denetlenmedi; standart programlayıcı elektrik kontrolleri ve fiziksel kontrol zorunlu."),false);
            None
        }else if let Some(p)=&project{hardware::build_check(p,&source)?}else{None};
        let project_path=project.as_ref().map(|p|p.path.clone());
        if let Some(b)=&hw{for f in b.findings(&target){self.log(format!("Hardware {}: {}",f.code,f.detail),false);}self.log("Saved hardware model and source passed modeled checks (not physical validation)",false);}
        let now=Instant::now();
        let build=rustpic::build(&source,&target,clock)?;
        let elapsed_ms=now.elapsed().as_millis();
        let output=if let Some(p)=project{
            let output=p.output()?;io(safe_io::write(&output,build.hex.as_bytes(),None,1_000_000))?;Some(output)
        }else{None};
        self.log(format!("{}: {} / {} {} | {} ms | {} HEX B",loc(self.settings.turkish,"SUCCESS","BAŞARILI"),build.words,build.page_limit,loc(self.settings.turkish,"words","sözcük"),elapsed_ms,build.hex.len()),false);
        if let Some(p)=&output{self.log(format!("HEX: {}",p.display()),false);}
        self.artifact=Some(Artifact{build,name,elapsed_ms,output,hardware:hw,project_path});Ok(())
    }
    fn export(&mut self)->R<()>{
        if avr::is_avr(&self.selected_target){
            let p=self.shell.avr_hex.clone().ok_or("Build Arduino project successfully first")?;
            let Some(mut dest)=self.file_dialog().add_filter("Intel HEX",&["hex"]).set_file_name("firmware.hex").save_file()else{return Ok(());};
            if dest.extension().is_none(){dest.set_extension("hex");}
            if dest.extension().and_then(|e|e.to_str())!=Some("hex"){return Err("Use .hex extension".into());}
            if self.shell.avr_content.is_none()||fs::read_to_string(&p).ok().as_ref()!=self.shell.avr_content.as_ref(){return Err("HEX changed on disk; rebuild".into());}
            if dest!=p{io(fs::copy(&p,&dest))?;}self.log(format!("HEX: {}",dest.display()),false);return Ok(());
        }
        let a=self.artifact.as_ref().ok_or("Build successfully before exporting HEX")?;
        let Some(mut path)=self.file_dialog().add_filter("Intel HEX",&["hex"]).set_file_name(format!("{}.hex",a.name)).save_file() else{return Ok(());};
        if path.extension().is_none(){path.set_extension("hex");}
        if path.extension().and_then(|e|e.to_str())!=Some("hex"){return Err("Export with .hex extension".into());}
        io(safe_io::write(&path,a.build.hex.as_bytes(),None,1_000_000))?;
        if let Some(a)=&mut self.artifact{a.output=Some(path.clone());}
        self.log(format!("{}: {}",loc(self.settings.turkish,"Exported","Dışa aktarıldı"),path.display()),false);Ok(())
    }
    fn show_book(&mut self,book:Book){
        self.shell.panel=Panel::Workspace;self.book=Some(book); self.home=false; self.lesson_query.clear();
        (self.pages,self.page_errors)=learn::load();
        self.lesson=self.pages.iter().position(|l|l.book==book).unwrap_or(0);
    }
    fn open_output(&self)->R<()>{
        let p=if avr::is_avr(&self.selected_target){self.shell.avr_hex.as_ref()}else{self.artifact.as_ref().and_then(|a|a.output.as_ref())}.ok_or("Export HEX first")?;
        if !p.is_file(){return Err("HEX file no longer exists".into());}
        #[cfg(target_os="windows")]
        {std::process::Command::new("explorer").arg(p.parent().ok_or("Missing directory")?).spawn().map_err(|e|e.to_string())?;}
        #[cfg(target_os="macos")]
        {std::process::Command::new("open").arg(p.parent().ok_or("Missing directory")?).spawn().map_err(|e|e.to_string())?;}
        #[cfg(all(unix,not(target_os="macos")))]
        {std::process::Command::new("xdg-open").arg(p.parent().ok_or("Missing directory")?).spawn().map_err(|e|e.to_string())?;}
        Ok(())
    }
    fn update_check(&mut self,force:bool){
        if !force && (!self.settings.live_check||self.home||self.book.is_some()){return;}
        let Some(d)=self.active_doc() else{return;};
        let key=(d.id,self.selected_target.clone(),d.text.clone());
        if self.check_key.as_ref()==Some(&key)&&!force{return;}
        if !force && self.last_edit.elapsed().as_millis()<400{return;}
        self.outline=rustpic::symbols(&key.2);self.check=if avr::is_avr(&key.1){None}else{Some(intelligence::check(&key.2,&key.1))};self.check_key=Some(key);
    }
    fn action(&mut self,a:Action){
        let tr=self.settings.turkish;
        let result:R<()>=match a{
            Action::NewFile=>{let code=if avr::is_avr(&self.selected_target){"// Rust module\n"}else{EMPTY};self.add_doc(None,code.into(),String::new());self.invalidate();Ok(())}
            Action::NewProject=>{self.new_target=self.selected_target.clone();self.new_project_error=None;self.new_project=true;Ok(())}
            Action::OpenFile=>{if let Some(p)=self.file_dialog().add_filter("Rust source",&["rs"]).pick_file(){self.open_doc(&p).map(|_|())}else{Ok(())}}
            Action::OpenProject=>{if let Some(p)=self.file_dialog().add_filter("Tunix Rust project",&["trs"]).pick_file(){self.load_project(&p)}else{Ok(())}}
            Action::CloseProject if self.hardware.dirty()=>{self.hardware.open=true;Err("Save or reload hardware draft before closing project".into())}
            Action::CloseProject=>{self.lab.stream=None;self.hardware=hardware::View::default();self.suite.firmware_only=false;self.project=None;self.selected_target=rustpic::TARGET.into();self.refresh();self.invalidate();self.log(loc(tr,"Project closed; editor tabs retained","Proje kapatıldı; editör sekmeleri korundu"),false);Ok(())}
            Action::Save=>self.save_doc(self.active,false).map(|_|()),
            Action::SaveAs=>self.save_doc(self.active,true).map(|_|()),
            Action::SaveAll=>self.save_all().map(|_|()),
            Action::CloseTab=>{self.request_close(self.active);Ok(())}
            Action::Build=>self.build(false),Action::BuildProject=>self.build(true),Action::Export=>self.export(),
            Action::Refresh=>{self.refresh();Ok(())}
            Action::ProjectSettings=>{self.editing_manifest=self.project.as_ref().map(|p|p.manifest.clone());Ok(())}
            Action::Find=>{self.search=!self.search;Ok(())}
            Action::About=>{self.about=true;Ok(())}
            Action::Guide=>{self.show_book(Book::Guide);Ok(())}
            Action::Course=>{self.show_book(Book::Pic);Ok(())}
            Action::Home=>{self.start.page=start_center::Page::Projects;self.shell.panel=Panel::Workspace;self.home=true;self.book=None;Ok(())}
            Action::Focus=>{self.settings.focus=!self.settings.focus;Ok(())}
            Action::ToggleLanguage=>{self.settings.turkish=!self.settings.turkish;Ok(())}
            Action::OpenOutput=>self.open_output(),
            Action::Extensions=>{self.extensions_open=true;Ok(())}
            Action::Devices=>{self.devices_open=true;Ok(())}
            Action::Debug=>{if avr::is_avr(&self.selected_target){self.lab.open=true;Ok(())}else{self.suite.debug=true;Ok(())}}
            Action::Proteus=>{self.suite.proteus.open=true;Ok(())}
            Action::Hardware=>{if let Some(p)=&self.project{self.hardware.attach(p);self.hardware.open=true;Ok(())}else{Err("Open a .trs project first".into())}}
            Action::Programmer=>{if avr::is_avr(&self.selected_target){self.shell.upload_open=true;}else{self.suite.programmer=true;}Ok(())}
            Action::Market=>{self.suite.market=true;Ok(())}
            Action::Assistant=>{if avr::is_avr(&self.selected_target){Err("The current RS Intelligence prompt is PIC-specific; AVR AI support is not enabled".into())}else{self.suite.assistant=true;Ok(())}}
            Action::Preferences=>{self.shell.panel=Panel::Settings;Ok(())}
            Action::Updates=>{self.shell.panel=Panel::Updates;Ok(())}
            Action::Toolchains=>{self.shell.panel=Panel::Toolchains;Ok(())}
            Action::Doctor=>{self.shell.panel=Panel::Doctor;Ok(())}
            Action::Archive=>{self.shell.panel=Panel::Archive;Ok(())}
            Action::Bench=>{self.shell.panel=Panel::Bench;Ok(())}
            Action::GuidedLab=>{self.shell.panel=Panel::GuidedLab;Ok(())}
            Action::Feedback=>{self.shell.panel=Panel::Feedback;Ok(())}
            Action::GettingStarted=>{self.shell.panel=Panel::Workspace;self.home=true;self.book=None;self.start.page=start_center::Page::Welcome;Ok(())}
            Action::GoTo=>{if self.active_doc().is_some(){self.shell.panel=Panel::Workspace;self.home=false;self.book=None;self.show_hex=false;self.show_listing=false;self.go_to=Some(String::new());Ok(())}else{Err(loc(tr,"Open a source first","Önce bir kaynak aç").into())}}
            Action::AvrUpload=>{self.shell.upload_open=true;Ok(())}
            Action::Check=>{self.update_check(true);if let Some(c)=self.check.clone(){self.log(c.message,!c.ok);}Ok(())}
            Action::Format=>{if let Some(d)=self.docs.get_mut(self.active){let f=d.text.lines().map(|l|l.trim_end()).collect::<Vec<_>>().join("\n")+"\n";d.text=f;self.invalidate();}Ok(())}
        };
        if let Err(e)=result{self.log(format!("{}: {e}",loc(tr,"ERROR","HATA")),true);}
    }
    fn menu(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut action=None;let mut theme_changed=false;
        egui::TopBottomPanel::top("menu").show(ctx,|ui|{
            egui::menu::bar(ui,|ui|{
                if ui.add(egui::Button::new(RichText::new("TUNIX").strong()).frame(false)).on_hover_text(t("Start center","Başlangıç merkezi")).clicked(){action=Some(Action::Home);}
                ui.separator();
                ui.menu_button(t("File","Dosya"),|ui|{
                    for (label,a) in [(t("New source    Ctrl+N","Yeni kaynak    Ctrl+N"),Action::NewFile),(t("Open source    Ctrl+O","Kaynak aç    Ctrl+O"),Action::OpenFile),(t("Save    Ctrl+S","Kaydet    Ctrl+S"),Action::Save),(t("Save as","Farklı kaydet"),Action::SaveAs),(t("Save all","Tümünü kaydet"),Action::SaveAll),(t("Close tab","Sekmeyi kapat"),Action::CloseTab)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button(t("Project","Proje"),|ui|{
                    for (label,a) in [(t("New project","Yeni proje"),Action::NewProject),(t("Open .trs project","TRS projesi aç"),Action::OpenProject),(t("Close project","Projeyi kapat"),Action::CloseProject),(t("Project settings","Proje ayarları"),Action::ProjectSettings),(t("Refresh explorer","Gezgini yenile"),Action::Refresh)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button(t("Build","Derle"),|ui|{
                    for (label,a) in [(t("Open output folder","Çıktı klasörünü aç"),Action::OpenOutput),(t("Build active file    F7","Aktif dosyayı derle    F7"),Action::Build),(t("Build project    F5","Projeyi derle    F5"),Action::BuildProject),(t("Export Intel HEX","Intel HEX dışa aktar"),Action::Export)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button(t("Edit","Düzenle"),|ui|{
                    if ui.button(t("Trim trailing spaces","Satır sonu boşluklarını temizle")).clicked(){action=Some(Action::Format);ui.close_menu();}
                    if ui.button(t("Find / Replace    Ctrl+F","Bul / Değiştir    Ctrl+F")).clicked(){action=Some(Action::Find);ui.close_menu();}
                    if ui.button(t("Go to line / column    Ctrl+G","Satır / sütuna git    Ctrl+G")).clicked(){action=Some(Action::GoTo);ui.close_menu();}
                    ui.label(t("Undo / redo: Ctrl+Z / Ctrl+Y","Geri al / ileri al: Ctrl+Z / Ctrl+Y"));
                });
                ui.menu_button(t("View","Görünüm"),|ui|{
                    ui.checkbox(&mut self.settings.live_check,t("Live compiler check","Canlı derleyici kontrolü"));
                    ui.checkbox(&mut self.settings.completion,t("Code completion","Kod tamamlama"));
                    for theme in THEMES{theme_changed|=ui.radio_value(&mut self.settings.theme,theme,theme.name()).changed();}
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.font_size,10.0..=26.0).text(t("Editor font","Editör yazı boyutu"))).changed();
                    ui.checkbox(&mut self.settings.highlight,t("Syntax colors","Sözdizimi renkleri"));
                    ui.checkbox(&mut self.show_hex,t("HEX preview","HEX önizleme"));
                    ui.checkbox(&mut self.show_listing,t("Instruction listing","Komut listesi"));
                    ui.separator();
                    ui.radio_value(&mut self.settings.turkish,true,"Türkçe");
                    ui.radio_value(&mut self.settings.turkish,false,"English");
                    ui.checkbox(&mut self.settings.show_explorer,t("Explorer","Gezgin"));
                    ui.checkbox(&mut self.settings.show_console,t("Output panel","Çıktı paneli"));
                    ui.checkbox(&mut self.settings.focus,t("Focus mode  F11","Odak modu  F11"));
                });
                ui.menu_button(t("Tools","Araçlar"),|ui|{
                    if ui.button(t("Settings center","Ayarlar merkezi")).clicked(){action=Some(Action::Preferences);ui.close_menu();}
                    if ui.button(t("Device lab / serial monitor","Cihaz laboratuvarı / seri monitör")).clicked(){self.lab.open=true;ui.close_menu();}
                    if ui.button(t("Toolchains","Araç zincirleri")).clicked(){action=Some(Action::Toolchains);ui.close_menu();}
                    if ui.button(t("Product Doctor","Ürün teşhis merkezi")).clicked(){action=Some(Action::Doctor);ui.close_menu();}
                    if ui.button(t("PIC Bench Studio","PIC fiziksel deney stüdyosu")).clicked(){action=Some(Action::Bench);ui.close_menu();}
                    for (label,a) in [(t("RS Debugger / Simulator","RS Debugger / Simülatör"),Action::Debug),(t("RS Programmer","RS Programlayıcı"),Action::Programmer),(t("RS Hardware Designer","RS Donanım Tasarımcısı"),Action::Hardware),(t("Proteus Bridge","Proteus Köprüsü"),Action::Proteus),(t("RS Marketplace","RS Paket kataloğu"),Action::Market),(t("RS Intelligence","RS Intelligence"),Action::Assistant),(t("Device catalog","PIC cihaz kataloğu"),Action::Devices),(t("Extensions","Eklentiler"),Action::Extensions),(t("Check source","Kaynağı denetle"),Action::Check)]{if ui.button(label).clicked(){action=Some(a);ui.close_menu();}}
                });
                ui.menu_button(t("Help","Yardım"),|ui|{
                    if ui.button(t("Updates","Güncellemeler")).clicked(){action=Some(Action::Updates);ui.close_menu();}
                    if ui.button(t("Release archive","Sürüm güncelleme arşivi")).clicked(){action=Some(Action::Archive);ui.close_menu();}
                    for (label,a) in [(t("User guide","Kullanım kılavuzu"),Action::Guide),(t("PIC programming course","PIC programlama eğitimi"),Action::Course),(t("Guided Lab Pack","Rehberli deney paketi"),Action::GuidedLab),(t("Getting started","İlk kullanım rehberi"),Action::GettingStarted),(t("Feedback & support","Geri bildirim ve destek"),Action::Feedback),(t("About RS Code","RS Code hakkında"),Action::About)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                let name=self.project.as_ref().map(|p|p.manifest.name.as_str()).unwrap_or(t("Loose file","Bağımsız dosya"));
                ui.label(RichText::new(name).strong().small());ui.separator();
                let previous=self.selected_target.clone();
                if avr::is_avr(&self.selected_target){ui.label(avr::label(&self.selected_target));}
                else{egui::ComboBox::from_id_salt("target").selected_text(avr::label(&self.selected_target)).show_ui(ui,|ui|{
                    for d in rustpic::DEVICES{ui.selectable_value(&mut self.selected_target,d.id.into(),d.id.to_uppercase());}
                });}
                if previous!=self.selected_target{
                    self.lab.stream=None;
                    if let Some(mut p)=self.project.clone(){p.manifest.target=self.selected_target.clone();match p.save(){Ok(())=>self.project=Some(p),Err(e)=>{self.selected_target=previous;self.log(e,true);}}}self.invalidate();
                }
                ui.separator();
                let project=self.project.is_some();
                let build=if project {t("Build   F5","Derle   F5")} else {t("Build   F7","Derle   F7")};
                if tool(ui,Icon::Build,build,true){action=Some(if project{Action::BuildProject}else{Action::Build});}
                if tool(ui,Icon::Run,t("Simulate","Simüle et"),true){action=Some(Action::Debug);}
                ui.menu_button(t("Device","Cihaz"),|ui|{
                    if ui.button(t("Program device","Karta yükle")).clicked(){action=Some(Action::Programmer);ui.close_menu();}
                    if ui.button(t("Serial monitor","Seri monitör")).clicked(){self.lab.open=true;ui.close_menu();}
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if tool(ui,Icon::Search,t("Find command · Ctrl+Shift+P","Komut ara · Ctrl+Shift+P"),true){self.palette=true;self.command_query.clear();}
                });
            });
        });
        if theme_changed{self.apply_theme(ctx);}
        if let Some(a)=action{self.action(a);}
    }
    fn sidebar(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut open=None;let mut action=None;
        egui::SidePanel::left("explorer").resizable(true).default_width(245.0).min_width(180.0).show(ctx,|ui|{
            workbench_style::section(ui,t("EXPLORER","GEZGİN"));
            ui.separator();
            if let Some(p)=&self.project{
                ui.horizontal(|ui|{
                    ui.label(RichText::new(&p.manifest.name).strong());
                    ui.menu_button("…",|ui|{
                        if ui.button(t("Project settings","Proje ayarları")).clicked(){action=Some(Action::ProjectSettings);ui.close_menu();}
                        if ui.button(t("Refresh files","Dosyaları yenile")).clicked(){action=Some(Action::Refresh);ui.close_menu();}
                    });
                });
                ui.weak(format!("v{}",p.manifest.version));
                ui.collapsing(t("Engineering tools","Mühendislik araçları"),|ui|{
                    for (label,a) in [(t("Hardware designer","Donanım tasarımcısı"),Action::Hardware),("Proteus",Action::Proteus),(t("Simulation","Simülasyon"),Action::Debug),(t("Programmer","Programlayıcı"),Action::Programmer),(t("Extensions","Eklentiler"),Action::Market)]{
                        if workbench_style::row(ui,label).clicked(){action=Some(a);}
                    }
                });
                if let Some(a)=&self.artifact{ui.small(format!("{} · {} / {}",a.build.target.to_uppercase(),a.build.words,a.build.flash_words));ui.add(egui::ProgressBar::new(a.build.words as f32/a.build.flash_words as f32).show_percentage());}else{ui.small(t("No current native build","Güncel yerel derleme yok"));}
                ui.collapsing(t("Project structure","Proje yapısı"),|ui|{
                    let manifest=p.path.file_name().unwrap_or_default().to_string_lossy();
                    if ui.small_button(format!("{manifest} · {}",t("settings","ayarlar"))).clicked(){action=Some(Action::ProjectSettings);}
                    for dir in ["src","build","docs","hardware","proteus",".cargo"]{if p.root().join(dir).is_dir(){ui.monospace(format!("{dir}/"));}}
                    for file in ["README.md",".gitignore","Cargo.toml",".cargo/config.toml","docs/README.md","hardware/README.md","hardware/schematic.json","proteus/README.md","proteus/link.json"]{if p.root().join(file).is_file(){ui.small(file);}}
                    if p.root().join(&p.manifest.output).is_file(){ui.small(&p.manifest.output);if ui.small_button(t("Open output folder","Çıktı klasörünü aç")).clicked(){action=Some(Action::OpenOutput);}}else{ui.small(t("HEX generated after F5","HEX, F5 sonrası oluşturulur"));}
                });
                workbench_style::section(ui,t("SOURCE FILES","KAYNAKLAR"));
                egui::ScrollArea::vertical().max_height(280.0).show(ui,|ui|{
                    for path in &self.files{
                        let relative=path.strip_prefix(p.root()).unwrap_or(path).display().to_string();
                        let entry=relative.replace('\\',"/")==p.manifest.entry;
                        if ui.selectable_label(self.active_doc().and_then(|d|d.path.as_ref())==Some(path),format!("{}{}",if entry{"[entry] "}else{"    "},relative)).clicked(){open=Some(path.clone());}
                    }
                });
            }else{
                ui.label(t("No project open","Açık proje yok"));
                if ui.button(t("Create project","Proje oluştur")).clicked(){action=Some(Action::NewProject);}
                if ui.button(t("Open project","Proje aç")).clicked(){action=Some(Action::OpenProject);}
            }
            ui.separator();workbench_style::section(ui,t("OUTLINE","KOD TASLAĞI"));
            if self.outline.is_empty(){ui.small(t("No parsed functions","Ayrıştırılmış fonksiyon yok"));}
            egui::ScrollArea::vertical().id_salt("outline_scroll").max_height(200.).show(ui,|ui|{
                for (name,line) in &self.outline{if workbench_style::row(ui,RichText::new(format!("fn {name}  ·  {line}")).small()).clicked(){self.jump_line=Some(*line);self.jump_col=1;self.home=false;self.book=None;self.show_listing=false;self.show_hex=false;}}
            });

        });
        if let Some(p)=open{if let Err(e)=self.open_doc(&p){self.log(e,true);}}
        if let Some(a)=action{self.action(a);}
    }
    fn console(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label("RS Code");ui.separator();ui.label(format!("{} / {} MHz",avr::label(&self.selected_target),avr::clock(&self.selected_target)/1_000_000));
                if let Some(d)=self.active_doc(){ui.separator();ui.label(format!("{} {} | {} {}{}",d.text.lines().count().max(1),t("lines","satır"),d.text.len(),t("bytes","bayt"),if d.dirty(){t(" | unsaved"," | kaydedilmedi")}else{""}));}
                ui.separator();let message=localization::message(&self.last_status,tr);ui.label(RichText::new(workbench_style::short_path(&message)).small()).on_hover_text(message);
            });
        });
        egui::TopBottomPanel::bottom("console").resizable(true).default_height(140.0).min_height(70.0).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.selectable_value(&mut self.shell.errors_only,false,t("Output","Çıktı"));
                ui.selectable_value(&mut self.shell.errors_only,true,format!("{} · {}",t("Errors","Hatalar"),self.logs.iter().filter(|(_,err)|*err).count()));
                ui.separator();
                ui.menu_button("…",|ui|{
                    if ui.button(t("Clear output","Çıktıyı temizle")).clicked(){self.logs.clear();ui.close_menu();}
                    if ui.button(t("Copy output","Çıktıyı kopyala")).clicked(){ctx.copy_text(self.logs.iter().map(|x|x.0.as_str()).collect::<Vec<_>>().join("\n"));ui.close_menu();}
                    ui.checkbox(&mut self.show_hex,t("HEX preview","HEX önizleme"));
                });
                if let Some(a)=&self.artifact{
                    ui.separator();ui.label(format!("{} · {} {} · {} ms · Bank 0 RAM {}/80 B",a.name,a.build.words,t("words","sözcük"),a.elapsed_ms,a.build.bank_zero_slots));
                }
            });
            if let Some(a)=&self.artifact{
                ui.add(egui::ProgressBar::new(a.build.words as f32/a.build.page_limit as f32).text(format!("{}: {} / {} {}",t("Program page","Program sayfası"),a.build.words,a.build.page_limit,t("words","sözcük"))));
            }
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|{
                if self.shell.errors_only && !self.logs.iter().any(|(_,err)|*err){ui.weak(t("No errors recorded","Kayıtlı hata yok"));}
                for (line,error) in self.logs.iter().filter(|(_,err)|!self.shell.errors_only || *err){
                    let text=RichText::new(localization::message(line,tr)).monospace().size(12.0);
                    ui.label(if *error{text.color(if self.settings.theme.light(){Color32::DARK_RED}else{Color32::LIGHT_RED})}else{text});
                }
            });
        });
    }
    fn center(&mut self,ctx:&egui::Context){
        if self.shell.panel!=Panel::Workspace{self.settings_center(ctx);return;}
        if self.book.is_some(){self.learning(ctx);return;}
        if self.home||self.docs.is_empty(){self.welcome(ctx);return;}
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut action=None;let mut close=None;let mut edited=false;
        egui::CentralPanel::default().show(ctx,|ui|{
            egui::ScrollArea::horizontal().id_salt("tabs").show(ui,|ui|{
                ui.horizontal(|ui|{
                    for (i,d) in self.docs.iter().enumerate(){
                        if ui.selectable_label(self.active==i,format!("{}{}",d.name(),if d.dirty(){" *"}else{""})).clicked(){self.active=i;self.caret=0;self.complete=false;self.check=None;self.check_key=None;self.fix_notice.clear();self.jump_line=None;}
                        if self.active==i && ui.add(egui::Button::new("×").frame(false)).on_hover_text(t("Close tab","Sekmeyi kapat")).clicked(){close=Some(i);}
                    }
                    if ui.add(egui::Button::new("+").frame(false)).on_hover_text(t("New source","Yeni kaynak")).clicked(){action=Some(Action::NewFile);}
                });
            });
            ui.separator();
            if self.search{
                ui.horizontal(|ui|{
                    ui.label(t("Find","Bul"));ui.text_edit_singleline(&mut self.find);
                    let count=if self.find.is_empty(){0}else{self.docs[self.active].text.matches(&self.find).count()};
                    ui.label(format!("{count} {}",t("matches","eşleşme")));ui.label(t("Replace","Değiştir"));ui.text_edit_singleline(&mut self.replacement);
                    if ui.add_enabled(count>0,egui::Button::new(t("Replace all","Tümünü değiştir"))).clicked(){
                        self.docs[self.active].text=self.docs[self.active].text.replace(&self.find,&self.replacement);edited=true;
                    }
                    if ui.small_button("x").clicked(){self.search=false;}
                });
            }
            if self.show_listing {
                if let Some(a)=&self.artifact{
                    ui.horizontal(|ui|{ui.strong(t("Native instruction listing","Native PIC komut listesi"));if ui.button(t("Copy listing","Listeyi kopyala")).clicked(){ctx.copy_text(a.build.listing.clone());}});
                    egui::ScrollArea::both().show(ui,|ui|{ui.monospace(&a.build.listing);});return;
                }
            }
            if self.show_hex {
                if let Some(a)=&self.artifact{
                    ui.horizontal(|ui|{ui.label(RichText::new(t("Intel HEX / read-only","Intel HEX / salt okunur")).strong());if ui.button(t("Copy HEX","HEX kopyala")).clicked(){ctx.copy_text(a.build.hex.clone());}});
                    egui::ScrollArea::vertical().show(ui,|ui|{ui.monospace(&a.build.hex);});return;
                }
            }
            let size=self.settings.font_size;
            let dark=!self.settings.theme.light();
            let syntax=self.settings.highlight;
            let check=self.check.clone();
            let mut fix=None;
            if let Some(c)=check{
                if !c.ok {ui.horizontal_wrapped(|ui|{
                    let label=if c.ok{format!("{} · {}",t("Check passed","Kontrol başarılı"),localization::message(&c.message,tr))}else{format!("{} · {}",t("Problem","Sorun"),localization::message(&c.message,tr))};
                    ui.label(RichText::new(label).color(if c.ok{Color32::from_rgb(55,175,116)}else{Color32::LIGHT_RED}).small());
                    if !c.ok {if let Some((line,col))=intelligence::diagnostic_location(&c.message){if ui.button(t("Go to line","Satıra git")).clicked(){self.jump_line=Some(line);self.jump_col=col;}}}
                    if !c.ok && ui.button(t("Find quick fix","Hızlı düzeltme bul")).clicked(){let source=&self.docs[self.active].text;fix=intelligence::quick_fix(source,&self.selected_target);self.fix_notice=if fix.is_none(){intelligence::fix_guidance(source,&self.selected_target,tr)}else{String::new()};}
                });}
            }
            if !self.fix_notice.is_empty(){ui.label(&self.fix_notice);}
            if let Some((title,code))=fix{
                self.pending_fix=Some(intelligence::FixProposal{doc_id:self.docs[self.active].id,target:self.selected_target.clone(),original:self.docs[self.active].text.clone(),title,code});
            }
            let mut packs=intelligence::builtin();packs.extend(self.settings.extensions.clone());
            let d=&mut self.docs[self.active];
            let path=d.path.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t("Unsaved source","Kaydedilmemiş kaynak").into());
            ui.label(RichText::new(workbench_style::short_path(&path)).small().weak()).on_hover_text(path);
            let normal=ui.visuals().text_color();
            let width=(ui.available_width()-52.0).max(160.0);
            let height=(ui.available_height()-10.0).max(100.0);
            egui::ScrollArea::both().id_salt(("editor_scroll",d.id)).auto_shrink([false,false]).show(ui,|ui|{
                ui.horizontal_top(|ui|{
                    let numbers=(1..=d.text.split('\n').count()).map(|n|format!("{n:>4}")).collect::<Vec<_>>().join("\n");
                    ui.label(RichText::new(numbers).monospace().size(size).weak());
                    let mut layouter=|ui:&egui::Ui,buf:&str,_wrap:f32|{
                        let mut job=if syntax{highlight::highlight(buf,size,dark,normal)}else{egui::text::LayoutJob::simple(buf.to_owned(),egui::FontId::monospace(size),normal,f32::INFINITY)};
                        job.wrap.max_width=f32::INFINITY;
                        ui.fonts(|f|f.layout_job(job))
                    };
                    let edit=egui::TextEdit::multiline(&mut d.text).id(egui::Id::new(("source",d.id))).code_editor().desired_width(width).desired_rows((height/(size+3.0)).ceil() as usize).layouter(&mut layouter);
                    let mut out=edit.show(ui);
                    if let Some(line)=self.jump_line.take(){
                        self.caret=intelligence::cursor_at(&d.text,line,self.jump_col);
                        let cursor=egui::text::CCursor::new(self.caret);
                        out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cursor)));out.state.clone().store(ctx,out.response.id);out.response.request_focus();
                        let rect=out.galley.pos_from_ccursor(cursor).translate(out.galley_pos.to_vec2()).expand(8.);
                        ui.scroll_to_rect(rect,Some(egui::Align::Center));ctx.request_repaint();
                    }else if let Some(range)=out.cursor_range{if out.response.has_focus(){self.caret=range.primary.ccursor.index;}}
                    if out.response.changed(){edited=true;}
                    if out.response.has_focus() && ctx.input_mut(|i|i.consume_key(Modifiers::CTRL,Key::Space)){self.complete=true;}
                    if ctx.input(|i|i.key_pressed(Key::Escape)){self.complete=false;}
                    if out.response.changed() && self.settings.completion{self.complete=false;}
                    let options=if !avr::is_avr(&self.selected_target)&&(self.settings.completion||self.complete){intelligence::suggestions(&d.text,self.caret,&self.selected_target,&packs,&self.settings.disabled_extensions,self.complete)}else{Vec::new()};
                    if !options.is_empty() && (out.response.has_focus()||self.complete){
                        egui::Window::new(t("Suggestions","Kod önerileri")).id(egui::Id::new("completion")).collapsible(false).resizable(false).default_width(350.0).show(ctx,|ui|{
                            for p in options{if ui.button(format!("{}  ·  {}",p.label,p.description)).clicked(){
                                self.caret=intelligence::replace_prefix(&mut d.text,self.caret,&p.body);
                                out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(self.caret))));out.state.store(ctx,out.response.id);out.response.request_focus();self.complete=false;edited=true;break;
                            }}
                            if ui.button(t("Dismiss","Kapat")).clicked(){self.complete=false;out.response.surrender_focus();}
                        });
                    }
                });
            });
        });
        if edited{self.invalidate();}
        if let Some(i)=close{self.request_close(i);}
        if let Some(a)=action{self.action(a);}
    }
    fn dialogs(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        if self.new_project{
            let mut open=true;let mut create=false;let mut choose_parent=false;
            egui::Window::new(t("Create a new project","Yeni proje oluştur")).open(&mut open).collapsible(false).default_width(540.0).resizable(true).show(ctx,|ui|{
                ui.heading(t("Target platform","Hedef platform"));ui.add_space(8.0);
                ui.horizontal_wrapped(|ui|{
                    if ui.add_sized([200.0,60.0],egui::Button::new("Microchip PIC16 / RustPIC").selected(!avr::is_avr(&self.new_target))).clicked(){self.new_target=rustpic::TARGET.into();}
                    if ui.add_sized([200.0,60.0],egui::Button::new("Arduino / AVR / Rust").selected(avr::is_avr(&self.new_target))).clicked(){self.new_target=avr::UNO.into();}
                });ui.separator();
                ui.label(t("Project name (ASCII letters, numbers, - or _)","Proje adı (ASCII harf, rakam, - veya _)"));
                ui.text_edit_singleline(&mut self.project_name);
                ui.label(t("Platform / board","Platform / kart"));
                egui::ComboBox::from_id_salt("new_target").selected_text(avr::label(&self.new_target)).show_ui(ui,|ui|{
                    if avr::is_avr(&self.new_target){for (id,name) in avr::BOARDS{ui.selectable_value(&mut self.new_target,(*id).into(),*name);}
                    }else{for d in rustpic::DEVICES{ui.selectable_value(&mut self.new_target,d.id.into(),d.id.to_uppercase());}}
                });
                ui.label(t("Starting template","Başlangıç şablonu"));
                if avr::is_avr(&self.new_target){ui.label("LED Blink (Rust / no_std / Cargo)");ui.small("ATmega328P • 16 MHz • D13 / PB5");}
                else{egui::ComboBox::from_id_salt("template").selected_text(template_name(self.template,tr)).show_ui(ui,|ui|{for i in 0..TEMPLATES.len(){ui.selectable_value(&mut self.template,i,template_name(i,tr));}});ui.small("XT 4 MHz / RustPIC");}
                ui.separator();
                ui.strong(t("Project location","Proje konumu"));
                ui.horizontal_wrapped(|ui|{ui.label(self.new_project_parent.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t("No location selected","Henüz konum seçilmedi").into()));if ui.button(t("Choose parent folder","Üst klasörü seç")).clicked(){choose_parent=true;}});
                if let Some(parent)=&self.new_project_parent{ui.small(parent.join(&self.project_name).display().to_string());}
                ui.separator();ui.strong(t("Automatically created files","Otomatik oluşturulacak dosyalar"));
                ui.group(|ui|{for item in Project::scaffold_layout(&self.new_target,&self.project_name){ui.monospace(item);}ui.small(format!("build/{}.hex — {}",self.project_name,t("after successful F5 build","başarılı F5 derlemesinden sonra")));});
                if let Some(e)=&self.new_project_error{ui.colored_label(Color32::LIGHT_RED,localization::message(e,tr));}
                let compatible=avr::is_avr(&self.new_target)||match self.template{5=>self.new_target=="pic16f887",3|4=>rustpic::device_info(&self.new_target).is_some_and(|d|d.port_d),_=>true};
                if !compatible{ui.label(RichText::new(if self.template==5{t("Select PIC16F887 for this lab.","Bu deney için PIC16F887 seç.")}else{t("Calculator template requires PORTD; choose a 40-pin target.","Hesap makinesi şablonu PORTD gerektirir; 40 pinli hedef seç.")}).color(Color32::LIGHT_RED));}
                let collision=self.new_project_parent.as_ref().is_some_and(|p|p.join(&self.project_name).exists());
                if collision{ui.colored_label(Color32::LIGHT_RED,t("Project folder already exists; choose another name or location.","Proje klasörü zaten var; başka ad veya konum seç."));}
                create=ui.add_enabled(project::valid_name(&self.project_name)&&compatible&&self.new_project_parent.is_some()&&!collision,egui::Button::new(t("Create and open project","Projeyi oluştur ve aç"))).clicked();
            });
            if !open{self.new_project=false;}
            if choose_parent{let mut dialog=FileDialog::new();if let Some(p)=&self.new_project_parent{dialog=dialog.set_directory(p);}if let Some(p)=dialog.pick_folder(){self.new_project_parent=Some(p);self.new_project_error=None;}}
            if create{if let Some(parent)=self.new_project_parent.clone(){
                if self.hardware.dirty(){self.hardware.open=true;self.new_project_error=Some("Save or reload hardware draft before changing project".into());}
                else{
                    let result=Project::create_target(&parent,&self.project_name,if avr::is_avr(&self.new_target){avr::BLINK}else{TEMPLATES[self.template].1},&self.new_target).and_then(|p|self.attach_project(p));
                    match result{Ok(())=>{self.new_project=false;self.new_project_error=None;self.log(t("Project scaffold created; main.rs opened. F5 creates HEX.","Proje yapısı oluşturuldu; main.rs açıldı. F5 ile HEX üret."),false);},Err(e)=>{self.new_project_error=Some(e.clone());self.log(e,true);}}
                }
            }}
        }
        if let Some(mut m)=self.editing_manifest.take(){
            let mut open=true;let mut save=false;
            egui::Window::new(t("Project settings","Proje ayarları")).open(&mut open).collapsible(false).show(ctx,|ui|{
                ui.label(format!("{} | .trs schema {}",m.name,m.schema_version));
                ui.label(t("Project version (MAJOR.MINOR.PATCH)","Proje sürümü (MAJOR.MINOR.PATCH)"));ui.text_edit_singleline(&mut m.version);
                ui.label(t("Entry source (relative .rs path)","Giriş kaynağı (göreli .rs yolu)"));ui.text_edit_singleline(&mut m.entry);
                ui.label(t("Output (relative .hex path)","Çıktı (göreli .hex yolu)"));ui.text_edit_singleline(&mut m.output);
                ui.label(t("Extra .rs files (one relative path per line)","Ek .rs dosyaları (her satıra göreli bir yol)"));
                let mut paths=m.sources.join("\n");if ui.text_edit_multiline(&mut paths).changed(){m.sources=paths.lines().map(str::trim).filter(|l|!l.is_empty()).map(str::to_owned).collect();}
                ui.small(t("Flat function namespace; no Rust mod/use resolution.","Ortak fonksiyon alanı; Rust mod/use çözümlemesi yok."));
                if avr::is_avr(&m.target){egui::ComboBox::from_id_salt("manifest_target").selected_text(avr::label(&m.target)).show_ui(ui,|ui|{for (id,name) in avr::BOARDS{ui.selectable_value(&mut m.target,(*id).into(),*name);}});}
                else{egui::ComboBox::from_id_salt("manifest_target").selected_text(m.target.to_uppercase()).show_ui(ui,|ui|{for d in rustpic::DEVICES{ui.selectable_value(&mut m.target,d.id.into(),d.id.to_uppercase());}});}
                ui.label(format!("{} MHz",m.clock_hz/1_000_000));
                if let Err(e)=m.validate(){ui.label(RichText::new(e).color(Color32::LIGHT_RED));}
                save=ui.add_enabled(m.validate().is_ok(),egui::Button::new(t("Save project settings","Proje ayarlarını kaydet"))).clicked();
            });
            if save{
                if let Some(mut p)=self.project.clone(){p.manifest=m.clone();match p.save(){Ok(())=>{self.selected_target=p.manifest.target.clone();self.project=Some(p);self.invalidate();self.log(t("Project settings saved","Proje ayarları kaydedildi"),false);open=false;},Err(e)=>self.log(e,true)}}
            }
            if open{self.editing_manifest=Some(m);}
        }
        if let Some(action)=self.close{
            let mut choice=0;
            egui::Window::new(t("Unsaved changes","Kaydedilmemiş değişiklikler")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER,[0.0,0.0]).show(ctx,|ui|{
                ui.label(t("Save your changes before closing?","Kapatmadan önce değişiklikleri kaydetmek ister misin?"));
                ui.horizontal(|ui|{if ui.button(t("Save","Kaydet")).clicked(){choice=1;}if ui.button(t("Discard","Kaydetmeden kapat")).clicked(){choice=2;}if ui.button(t("Cancel","İptal")).clicked(){choice=3;}});
            });
            if choice==3{self.close=None;}
            if choice==1||choice==2{
                let proceed=if choice==2{Ok(true)}else{match action{CloseAction::Tab(i)=>self.save_doc(i,false),CloseAction::Exit=>self.save_all()}};
                match proceed{
                    Ok(true)=>{self.close=None;match action{CloseAction::Tab(i)=>self.remove_doc(i),CloseAction::Exit=>{self.allow_exit=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);}}}
                    Ok(false)=>{self.close=None;}
                    Err(e)=>{self.log(e,true);self.close=None;}
                }
            }
        }
        if self.about{
            egui::Window::new(t("About RS Code","RS Code hakkında")).open(&mut self.about).collapsible(false).show(ctx,|ui|{
                ui.label(RichText::new("TUNIX / RS CODE").color(ACCENT).size(24.0).strong());
                ui.label(format!("IDE {IDE_VERSION} | RustPIC {}",rustpic::VERSION));
                ui.label(t("Native PIC16 code generation without C or external compiler processes.","C veya harici derleyici süreci olmadan native PIC16 kodu üretir."));
                ui.label(t("Experimental Rust subset, not rustc. Nine classic PIC16 profiles, 4 MHz, paged flash.","Deneysel Rust alt kümesi; rustc değildir. Dokuz klasik PIC16 profili, 4 MHz, sayfalı flash."));
                ui.hyperlink_to(t("RustPIC repository","RustPIC deposu"),"https://github.com/TunahanDso/pic_rust");
            });
        }
    }
    fn learning(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;
        let t=|en,tr_text|loc(tr,en,tr_text);
        let mut next_book=None;
        let mut open_code=None;
        let mut build_code=None;
        let mut back=false;
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new(t("TUNIX  /  LEARNING CENTER","TUNIX  /  ÖĞRENME MERKEZİ")).color(ACCENT).strong());
                if ui.button(t("Back to editor","Editöre dön")).clicked(){back=true;}
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui|{
                if ui.selectable_label(self.book==Some(Book::Guide),t("01  RS Code handbook","01  RS Code kullanım kılavuzu")).clicked(){next_book=Some(Book::Guide);}
                if ui.selectable_label(self.book==Some(Book::Arduino),"Arduino / AVR").clicked(){next_book=Some(Book::Arduino);}
                if ui.button(t("Reload pages","Sayfaları yenile")).clicked(){next_book=self.book;}
                if ui.selectable_label(self.book==Some(Book::Pic),t("02  PIC programming with Rust","02  Rust ile PIC programlama")).clicked(){next_book=Some(Book::Pic);}
                if ui.selectable_label(self.book==Some(Book::Reference),t("04  Archived handbooks","04  Arşiv kılavuzları")).clicked(){next_book=Some(Book::Reference);}
            });
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.lesson_query).hint_text(t("Search all books in both languages...","Tüm kitaplarda iki dilde ara...")).desired_width(f32::INFINITY));
            for error in &self.page_errors {ui.colored_label(egui::Color32::RED,error);}
            let global_search=!self.lesson_query.trim().is_empty();
            let found:Vec<usize>=self.pages.iter().enumerate().filter(|(_,l)|(global_search||Some(l.book)==self.book) && l.matches(self.lesson_query.trim())).map(|(i,_)|i).collect();
            ui.label(RichText::new(format!("{} {}",found.len(),t("pages","sayfa"))).small().weak());
            if !found.contains(&self.lesson) {if let Some(i)=found.first(){self.lesson=*i;}}
            if found.is_empty(){ui.label(t("No matching chapters.","Eşleşen bölüm yok."));return;}
            let total=ui.available_width();
            ui.horizontal_top(|ui|{
                ui.vertical(|ui|{
                    ui.set_width((total*0.29).clamp(140.0,250.0));
                    egui::ScrollArea::vertical().id_salt("lesson_list").max_height(ui.available_height()).show(ui,|ui|{
                        let mut previous=None;
                        for &i in &found{
                            let l=&self.pages[i];
                            let section=(l.book,l.chapter.as_str());if previous!=Some(section){ui.add_space(8.);ui.small(format!("{} / {}",l.book.label(tr),l.chapter_title(tr)));previous=Some(section);}
                            if ui.selectable_label(self.lesson==i,format!("{}  {}",l.number,l.title(tr))).clicked(){self.lesson=i;}
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui|{
                    ui.set_width(ui.available_width());
                    let l=&self.pages[self.lesson];
                    egui::ScrollArea::vertical().id_salt(("lesson_content",self.lesson)).show(ui,|ui|{
                        ui.label(RichText::new(format!("{} / {}",t("CHAPTER","BÖLÜM"),l.number)).color(ACCENT).strong().small());
                        ui.label(RichText::new(l.title(tr)).size(28.0).strong());
                        ui.add_space(9.0);
                        ui.small(format!("{} / {}",l.book.label(tr),l.chapter_title(tr)));
                        ui.small(format!("docs/encyclopedia/{}/{}.md",l.path,if tr{"tr"}else{"en"}));
                        if l.archived{ui.colored_label(Color32::YELLOW,t("Archived source: older claims may be superseded by current releases.","Arşiv kaynağı: eski bilgiler güncel sürümlerle değişmiş olabilir."));}
                        learn::render(ui,l.body(tr),17.0);
                        if !l.detail(tr).is_empty(){ui.add_space(12.0);ui.label(RichText::new(t("PRACTICAL NOTES","UYGULAMA NOTLARI")).color(ACCENT).strong().small());learn::render(ui,l.detail(tr),15.0);}
                        ui.add_space(15.0);
                        if let Some(code)=l.code.as_deref(){
                            ui.horizontal_wrapped(|ui|{
                                if ui.button(t("Open example in editor","Örneği editörde aç")).clicked(){open_code=Some(code.to_owned());}
                                if ui.add_enabled(!avr::is_avr(&self.selected_target),egui::Button::new(t("Compile example","Örneği derle"))).clicked(){build_code=Some(code.to_owned());}
                                if ui.button(t("Copy code","Kodu kopyala")).clicked(){ctx.copy_text(code.into());}
                            });
                            ui.add_space(4.0);
                            egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(8.0).inner_margin(14.0).show(ui,|ui|{
                                egui::ScrollArea::horizontal().id_salt("lesson_code").show(ui,|ui|{
                                    let job=highlight::highlight(code,self.settings.font_size,!self.settings.theme.light(),ui.visuals().text_color());
                                    ui.label(job);
                                });
                            });
                        }
                        ui.add_space(15.0);
                        ui.horizontal(|ui|{
                            let at=found.iter().position(|x|*x==self.lesson).unwrap_or(0);
                            if ui.add_enabled(at>0,egui::Button::new(t("Previous","Önceki"))).clicked(){self.lesson=found[at-1];}
                            if ui.add_enabled(at+1<found.len(),egui::Button::new(t("Next","Sonraki"))).clicked(){self.lesson=found[at+1];}
                        });
                    });
                });
            });
        });
        if let Some(b)=next_book{self.show_book(b);}
        if back{self.book=None;self.home=self.docs.is_empty();}
        let compile=build_code.is_some();
        if let Some(code)=open_code.or(build_code){self.add_doc(None,code.into(),String::new());self.invalidate();if compile{self.action(Action::Build);}}
    }
    fn command_palette(&mut self,ctx:&egui::Context){
        if !self.palette{return;}
        let tr=self.settings.turkish;
        let t=|en,tr_text|loc(tr,en,tr_text);
        let mut open=true;
        let mut action=None;
        egui::Window::new(t("Command palette","Komut paleti")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP,[0.0,85.0]).default_width(470.0).show(ctx,|ui|{
            let r=ui.add(egui::TextEdit::singleline(&mut self.command_query).hint_text(t("Type a command...","Komut yaz...")).desired_width(f32::INFINITY));
            if self.command_query.is_empty() && !r.has_focus(){r.request_focus();}
            let commands=[(t("New project","Yeni proje"),Action::NewProject),(t("Open project","Proje aç"),Action::OpenProject),(t("New source","Yeni kaynak"),Action::NewFile),(t("Open source","Kaynak aç"),Action::OpenFile),(t("Save","Kaydet"),Action::Save),(t("Save all","Tümünü kaydet"),Action::SaveAll),(t("Build project F5","Projeyi derle F5"),Action::BuildProject),(t("Build file F7","Dosyayı derle F7"),Action::Build),(t("Export HEX","HEX dışa aktar"),Action::Export),(t("Hardware Designer","Donanım Tasarımcısı"),Action::Hardware),(t("Proteus Bridge","Proteus Köprüsü"),Action::Proteus),(t("Open output folder","Çıktı klasörünü aç"),Action::OpenOutput),(t("User guide","Kullanım kılavuzu"),Action::Guide),(t("PIC programming course","PIC programlama eğitimi"),Action::Course),(t("Focus mode F11","Odak modu F11"),Action::Focus),(t("Change language","Dili değiştir"),Action::ToggleLanguage),(t("Product Doctor","Ürün teşhis merkezi"),Action::Doctor),(t("Release archive","Sürüm güncelleme arşivi"),Action::Archive),(t("PIC Bench Studio","PIC fiziksel deney stüdyosu"),Action::Bench),(t("Guided Lab Pack","Rehberli deney paketi"),Action::GuidedLab),(t("Go to line Ctrl+G","Satıra git Ctrl+G"),Action::GoTo),(t("Getting started","İlk kullanım rehberi"),Action::GettingStarted),(t("Feedback & support","Geri bildirim ve destek"),Action::Feedback),(t("Home","Başlangıç"),Action::Home)];
            let q=self.command_query.to_lowercase();
            let matches:Vec<_>=commands.into_iter().filter(|(label,_)|label.to_lowercase().contains(&q)).collect();
            if ctx.input(|i|i.key_pressed(Key::Enter)){action=matches.first().map(|x|x.1);}
            egui::ScrollArea::vertical().max_height(320.0).show(ui,|ui|{
                for (label,a) in matches{if ui.button(label).clicked(){action=Some(a);}}
            });
        });
        if !open||ctx.input(|i|i.key_pressed(Key::Escape)){self.palette=false;}
        if let Some(a)=action{self.palette=false;self.action(a);}
    }

    fn tools_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if let Some(mut input)=self.go_to.take(){
            let mut open=true;let mut apply=false;let mut cancel=false;
            let line_count=self.active_doc().map(|d|d.text.split('\n').count()).unwrap_or(0);
            let parsed=intelligence::parse_location(&input).filter(|(line,_)|*line<=line_count);
            egui::Window::new(t("Go to line / column","Satır / sütuna git")).id(egui::Id::new("goto_location")).open(&mut open).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label(format!("{}: 1–{line_count}",t("Line range","Satır aralığı")));
                let r=ui.add(egui::TextEdit::singleline(&mut input).hint_text("124:5").desired_width(220.));
                if input.is_empty(){r.request_focus();}
                let valid=intelligence::parse_location(&input).filter(|(line,_)|*line<=line_count).is_some();
                if !input.is_empty()&&!valid{ui.label(t("Enter line or line:column within the file.","Dosya aralığında satır veya satır:sütun gir."));}
                apply=ui.add_enabled(valid,egui::Button::new(t("Go","Git"))).clicked()||valid&&ctx.input(|i|i.key_pressed(Key::Enter));
                cancel=ui.button(t("Cancel","İptal")).clicked()||ctx.input(|i|i.key_pressed(Key::Escape));
            });
            if apply&&!cancel{
                if let Some((line,col))=intelligence::parse_location(&input).filter(|(line,_)|*line<=line_count).or(parsed){
                    self.jump_line=Some(line);self.jump_col=col;ctx.request_repaint();
                }
            }else if open&&!cancel{self.go_to=Some(input);}
        }
        if self.devices_open{
            let mut open=true;
            egui::Window::new(t("Device catalog","PIC cihaz kataloğu")).open(&mut open).default_width(560.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                ui.label(t("Native classic mid-range profiles; XT 4 MHz, paged flash. New profiles are experimental, not hardware certified.","Native klasik mid-range profilleri; XT 4 MHz, sayfalı flash. Yeni profiller deneysel, donanım onaylı değil."));
                ui.add(egui::TextEdit::singleline(&mut self.device_query).hint_text(t("Search device","Cihaz ara")));
                let q=self.device_query.to_lowercase();
                egui::Grid::new("devices_grid").striped(true).show(ui,|ui|{
                    for head in [t("Device","Cihaz"),"Flash","RAM","GPIO",t("Status","Durum")]{ui.strong(head);}ui.end_row();
                    for d in rustpic::DEVICES.iter().filter(|d|d.id.contains(&q)){
                        ui.label(d.id.to_uppercase());ui.label(d.flash_words.to_string());ui.label(d.ram_bytes.to_string());ui.label(d.gpio_pin());
                        ui.label(t("Physical qualification pending","Fiziksel yeterlilik bekliyor"));ui.end_row();
                    }
                });
                ui.separator();
                ui.heading(t("Compiler register reference","Derleyici register referansı"));
                if let Some(d)=rustpic::device_info(&self.selected_target){
                    ui.label(d.id.to_ascii_uppercase());
                    ui.add(egui::TextEdit::singleline(&mut self.register_query).hint_text(t("Search SFR name","Register adı ara")));
                    let query=self.register_query.to_ascii_uppercase();
                    let names:Vec<_>=rustpic::REGISTER_NAMES.iter().copied().filter(|n|n.contains(&query)).collect();
                    ui.weak(t("Mapped addresses do not imply peripheral simulation or safe values. Consult the datasheet.","Adres eşlemesi çevre birimi simülasyonu veya güvenli değer anlamına gelmez. Veri sayfasını incele."));
                    egui::ScrollArea::vertical().id_salt("sfr_reference").max_height(190.).show(ui,|ui|{
                        egui::Grid::new("sfr_grid").striped(true).show(ui,|ui|{
                            for n in names{ui.monospace(n);
                                if let Some(a)=d.register(n){ui.monospace(format!("0x{a:03X}"));ui.label(format!("Bank {}",a>>7));}
                                else{ui.label(t("Unavailable","Kullanılamaz"));ui.label("—");}ui.end_row();
                            }
                        });
                    });
                }else{ui.weak(t("Native PIC target required.","Native PIC hedefi gerekli."));}
                ui.separator();ui.label(t("Other PIC16 cores require separate backends; not buildable.","Diğer PIC16 çekirdekleri ayrı backend gerektirir; derlenemez."));
                for (family,example) in [("Baseline","PIC16F54 / PIC16F57 / PIC16F59"),("Enhanced baseline","PIC16F527 / PIC16F570"),("Enhanced mid-range","PIC16F1937 / PIC16F1827 / PIC16F18446")]{ui.label(format!("{family}: {example} — {}",t("Unsupported","Desteklenmiyor")));}
                ui.hyperlink_to(t("Microchip device families","Microchip cihaz aileleri"),"https://developerhelp.microchip.com/xwiki/bin/view/software-tools/compilers/xc8/families/");
            });self.devices_open=open;
        }
        if self.extensions_open{
            let mut open=true;let mut import=false;let mut remove=None;
            egui::Window::new(t("Extension manager","Eklenti yöneticisi")).open(&mut open).default_width(510.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                if ui.button(t("Import .rsext","RSEXT içe aktar")).clicked(){import=true;}
                let mut packs=intelligence::builtin();packs.extend(self.settings.extensions.clone());
                for p in packs{
                    ui.separator();
                    ui.horizontal_wrapped(|ui|{
                    let mut enabled=!self.settings.disabled_extensions.contains(&p.id);
                    if ui.checkbox(&mut enabled,&p.name).on_hover_text(format!("v{} · {} {}",p.version,p.snippets.len(),t("snippets","kod parçacığı"))).changed(){
                        self.settings.disabled_extensions.retain(|id|id!=&p.id);
                        if !enabled{self.settings.disabled_extensions.push(p.id.clone());}
                    }
                    if p.id!="tunix-core"&&tool(ui,Icon::Remove,t("Uninstall package","Paketi kaldır"),true){remove=Some(p.id);}
                    });
                }
            });self.extensions_open=open;
            if let Some(id)=remove{self.settings.extensions.retain(|e|e.id!=id);self.settings.disabled_extensions.retain(|x|x!=&id);}
            if import{if let Some(p)=FileDialog::new().add_filter("RS Code extension",&["rsext"]).pick_file(){
                let result=(||->R<Extension>{if io(fs::metadata(&p))?.len()>2_000_000{return Err("Extension too large".into());}
                    let e:Extension=serde_json::from_str(&io(fs::read_to_string(p))?).map_err(|e|e.to_string())?;e.validate()?;
                    if e.id=="tunix-core"{return Err("Reserved extension ID".into());}Ok(e)})();
                match result{Ok(e)=>{self.settings.extensions.retain(|x|x.id!=e.id);self.settings.extensions.push(e);self.log(t("Extension imported","Eklenti içe aktarıldı"),false);},Err(e)=>self.log(e,true)}
            }}
        }
        if let Some(proposal)=self.pending_fix.take(){
            if !self.active_doc().is_some_and(|d|proposal.matches(d.id,&self.selected_target,&d.text)){
                self.log(t("Source, tab or target changed; fix discarded","Kaynak, sekme veya hedef değişti; öneri iptal edildi"),true);
                return;
            }
            let mut open=true;let mut apply=false;
            let diff=intelligence::change_preview(&proposal.original,&proposal.code);
            egui::Window::new(t("Quick fix preview","Hızlı düzeltme önizleme")).open(&mut open).default_width(530.0).show(ctx,|ui|{
                ui.heading(&proposal.title);
                ui.weak(format!("{} · {} {} · −{} / +{}",proposal.target,t("Line","Satır"),diff.first_line,diff.removed,diff.added));
                ui.label(t("Compiler accepted the proposed change. Review its meaning before applying.","Derleyici öneriyi kabul etti. Uygulamadan önce anlamını incele."));
                egui::ScrollArea::both().max_height(260.0).show(ui,|ui|{
                    ui.strong(t("Before","Önce"));
                    ui.monospace(&diff.before);
                    ui.separator();
                    ui.strong(t("After","Sonra"));
                    ui.monospace(&diff.after);
                });
                apply=ui.button(t("Apply change","Değişikliği uygula")).clicked();
            });
            if apply{
                if self.active_doc().is_some_and(|d|proposal.matches(d.id,&self.selected_target,&d.text))&&intelligence::check(&proposal.code,&self.selected_target).ok{
                    self.docs[self.active].text=proposal.code;
                    self.invalidate();
                }else{self.log(t("Fix no longer valid; discarded","Öneri artık geçerli değil; iptal edildi"),true);}
            }else if open{self.pending_fix=Some(proposal);}
        }
    }

    fn hardware_window(&mut self,ctx:&egui::Context){
        if !self.hardware.open{return;}
        let Some(p)=self.project.clone()else{self.hardware.open=false;return;};
        self.hardware.attach(&p);
        if self.hardware.proteus_requested{self.hardware.proteus_requested=false;self.suite.proteus.open=true;}
        match hardware::window(ctx,&mut self.hardware,&p,self.settings.turkish){
            hardware::Effect::None=>{},
            hardware::Effect::Saved=>{self.invalidate();self.log("Hardware schematic saved; rebuild project F5",false);},
            hardware::Effect::Source(source)=>{match p.entry().and_then(|path|self.open_doc(&path)){Ok(i)=>{self.docs[i].text=source;self.invalidate();self.log("Generated matching firmware in entry editor; save and build F5",false);},Err(e)=>self.log(e,true)}}
        }
    }
    fn suite_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        let hex=if avr::is_avr(&self.selected_target){self.shell.avr_hex.as_deref().filter(|p|self.shell.avr_content.as_ref().is_some_and(|s|fs::read_to_string(p).ok().as_deref()==Some(s.as_str())))}else{self.artifact.as_ref().and_then(|a|a.output.as_deref().filter(|p|a.build.target==self.selected_target&&fs::read_to_string(p).ok().as_deref()==Some(a.build.hex.as_str())))};
        if let Some((nets,reference))=self.suite.proteus.show(ctx,self.project.as_ref(),hex,tr){self.suite.package_view.set_mapping(nets,reference);self.suite.debug=true;self.suite.inspector=1;}
        if self.suite.program_job.is_some(){
            let mut finished=None;
            if let Some(job)=&self.suite.program_job{while let Some(event)=job.poll(){match event{programmer::Event::Progress(msg)=>{self.suite.program_log.push_str(&msg);self.suite.program_log.push('\n');},programmer::Event::Live(s)=>{self.suite.program_live=s;},programmer::Event::Phase(p,passed)=>{if let Some(s)=&mut self.suite.program_dashboard{s.phase(p,passed);}},programmer::Event::Evidence(e)=>{match e{programmer::Evidence::MemoryRead(image)=>{self.suite.program_readback=Some(image);self.suite.program_memory_page=0;},other=>{if let Some(s)=&mut self.suite.program_dashboard{s.evidence(other);}}}},programmer::Event::Done(report)=>{finished=Some(report);break;}}}}
            if let Some(report)=finished{if let Some(s)=&mut self.suite.program_dashboard{s.finish(&report);}self.suite.program_live.clear();self.settings.program_history.push(memory_tools::History::new(&report,&self.selected_target));if self.settings.program_history.len()>100{let excess=self.settings.program_history.len()-100;self.settings.program_history.drain(..excess);}self.suite.program_log=report.log.clone();self.suite.program_report=Some(report);self.suite.program_job=None;self.suite.program_runtime=false;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}
        }
        if let Some(job)=&self.suite.ai_job{if let Some(result)=job.poll(){self.suite.answer=result;self.suite.ai_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}
        if self.suite.debug{
            let mut open=true;let mut load=false;let mut step=false;let mut reset=false;let mut proteus=false;
            egui::Window::new(t("RS Simulator Studio","RS Simülasyon Stüdyosu")).open(&mut open).default_width(920.0).default_height(570.0).max_size(ctx.screen_rect().size()-egui::vec2(32.,70.)).show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let ready=self.suite.machine.is_some();
                    if ui.button("Proteus").clicked(){proteus=true;}
                    load=tool(ui,Icon::Load,t("Load latest build","Son derlemeyi yükle"),self.artifact.is_some());
                    if tool(ui,if self.suite.running{Icon::Pause}else{Icon::Run},if self.suite.running{t("Pause","Duraklat")}else{t("Run","Çalıştır")},ready){self.suite.running=!self.suite.running;}
                    step=tool(ui,Icon::Step,t("Step one instruction","Bir komut ilerle"),ready);
                    reset=tool(ui,Icon::Reset,t("Reset simulated CPU","Sanal işlemciyi sıfırla"),ready);
                    if let Some(m)=&self.suite.machine{ui.separator();ui.monospace(format!("PC {:04X}   W {:02X}   STATUS {:02X}",m.pc,m.w,m.status()));}
                    ui.add(egui::Slider::new(&mut self.suite.sim_budget,100..=50000).logarithmic(true).text(t("Instructions/frame","Komut/kare")));
                });
                if self.suite.machine.is_none(){ui.label(if self.artifact.is_some(){t("Load the latest build to begin.","Başlamak için son derlemeyi yükle.")}else{t("Build the firmware first.","Önce yazılımı derle.")});}
                if let Some(m)=&mut self.suite.machine{
                    ui.horizontal_wrapped(|ui|{
                        for (i,label) in [t("Pins","Pinler"),"3D PIC","RAM",t("Trace","Komut izi"),t("Signals","Sinyaller"),t("CPU / Flash","CPU / Flash"),t("3D assembly","3D montaj"),t("Circuit lab","Devre laboratuvarı"),t("Instruments","Ölçüm araçları"),"ADC","UART"].iter().enumerate(){if i<9||m.device.id=="pic16f887"{ui.selectable_value(&mut self.suite.inspector,i,*label);}}
                    });
                    ui.separator();
                    egui::ScrollArea::both().id_salt(("inspector_body",self.suite.inspector)).auto_shrink([false,false]).show(ui,|ui|{
                    if self.suite.momentary && self.suite.inspector!=0 {self.suite.inputs=[0;4];}
                    match self.suite.inspector{
                    0=>{
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Input port","Giriş portu"));
                            for (i,name) in ["PORTA","PORTB","PORTC","PORTD"].iter().enumerate(){if m.device.register(name).is_some(){ui.selectable_value(&mut self.suite.input_port,i,*name);}}
                        });
                        if ui.checkbox(&mut self.suite.momentary,t("Hold to press","Basılı tut")).changed() || self.suite.momentary {self.suite.inputs=[0;4];}
                        let port=self.suite.input_port;
                        if port==3&&!m.device.port_d{self.suite.input_port=0;}
                        let port=self.suite.input_port;
                        let a=5+port as u16;
                        ui.horizontal_wrapped(|ui|{
                            for bit in 0..8{let mask=1<<bit;let pin=format!("R{}{}",(b'A'+port as u8)as char,bit);
                                let response=ui.add_enabled(m.memory(a+128)&mask!=0,egui::Button::new(pin).selected(self.suite.inputs[port]&mask!=0)).on_hover_text(t("Click to toggle input level","Giriş seviyesini değiştirmek için tıkla"));if self.suite.momentary{if response.is_pointer_button_down_on(){self.suite.inputs[port]|=mask;}}else if response.clicked(){self.suite.inputs[port]^=mask;}
                            }
                        });
                        ui.small(t("Supported circuit switches override manual input bits in the virtual circuit lab.","Sanal devre laboratuvarındaki desteklenen butonlar manuel giriş bitlerine önceliklidir."));
                        ui.separator();
                        egui::Grid::new("port_values").striped(true).show(ui,|ui|{
                            for h in ["Port",t("Level","Seviye"),"TRIS"]{ui.strong(h);}ui.end_row();
                            for name in ["PORTA","PORTB","PORTC","PORTD"]{if let Some(a)=m.device.register(name){ui.label(name);ui.monospace(format!("{:08b}",m.memory(a)));ui.monospace(format!("{:08b}",m.memory(a+128)));ui.end_row();}}
                        });
                        ui.collapsing(t("Peripheral registers","Çevre birimi yazmaçları"),|ui|{
                           for name in ["CCPR2L","CCP2CON","PR2","T2CON"]{if let Some(a)=m.device.register(name){ui.monospace(format!("{name:8}  {:3}",m.memory(a)));}}
                           if let Some((period,high,level))=m.ccp2_pwm(){
                                ui.monospace(format!("RC1  {} Hz   {:.1}%   HIGH {:.2} µs   {}",1_000_000./period as f32,100.*high/period as f32,high,if level{"HIGH"}else{"LOW"}));
                                let (rect,_)=ui.allocate_exact_size(egui::vec2(280.,40.),egui::Sense::hover());
                                let width=rect.width()/2.;
                                for n in 0..2{let x=rect.left()+width*n as f32;let edge=x+width*high/period as f32;
                                    let top=rect.top()+5.;let low=rect.bottom()-5.;let stroke=egui::Stroke::new(2_f32,ACCENT);
                                    if high>0.{ui.painter().line_segment([egui::pos2(x,top),egui::pos2(edge,top)],stroke);}
                                    if high<period as f32{ui.painter().line_segment([egui::pos2(edge,low),egui::pos2(x+width,low)],stroke);}
                                    if high>0.&&high<period as f32{for xx in [x,edge]{ui.painter().line_segment([egui::pos2(xx,low),egui::pos2(xx,top)],stroke);}}
                                }
                           }
                        });
                    }
                    10=>self.suite.uart_studio.show(ui,m,tr),
                    9=>adc_studio::show(ui,m,tr),
                    8=>self.suite.instruments.show(ui,m,self.suite.signal_view.capturing(),tr),
                    7=>self.suite.circuit_lab.show(ui,self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,tr),
                    1=>self.suite.package_view.show(ui,m,tr),
                    4=>self.suite.signal_view.show(ui,m,tr),
                    6=>{if let Some(b)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()).filter(|b|b.target==m.device.id){let _=self.suite.assembly_preview.show(ui,b,Some(m),false,tr);}else{ui.label(t("Save a supported hardware schematic and build F5 first.","Önce desteklenen donanım şemasını kaydet ve F5 ile derle."));}},
                    5=>{ui.heading(t("CPU state","İşlemci durumu"));for (n,v) in [("PC",m.pc),("WREG",m.w as u16),("STATUS",m.status() as u16),("PCLATH",m.memory(10) as u16),("FSR",m.memory(4) as u16)]{ui.monospace(format!("{n:8} 0x{v:04X}"));}ui.label(format!("{}: {} / 8",t("Stack depth","Yığın derinliği"),m.stack.len()));ui.label(format!("{}: {}",t("Instruction cycles","Komut çevrimleri"),m.cycles));ui.label(format!("{}: {} / {}",t("Image words","İmaj sözcükleri"),m.program.len(),m.device.flash_words));ui.add(egui::ProgressBar::new(m.program.len() as f32/m.device.flash_words as f32).show_percentage());ui.separator();ui.strong(t("Program words around PC","PC çevresindeki program sözcükleri"));for (a,w) in m.program.iter().enumerate().skip((m.pc as usize).saturating_sub(12)).take(25){ui.colored_label(if a==m.pc as usize{ACCENT}else{ui.visuals().text_color()},format!("{a:04X}  {w:04X}"));}},
                    3=>{
                    ui.label(format!("{}   ·   {:.3} ms",m.cycles,m.cycles as f64/1000.0));
                    ui.horizontal(|ui|{
                        ui.label("Breakpoint (HEX)");ui.text_edit_singleline(&mut self.suite.breakpoint);
                        if ui.button(t("Toggle","Ekle / kaldır")).clicked(){if let Ok(a)=u16::from_str_radix(self.suite.breakpoint.trim().trim_start_matches("0x"),16){if (a as usize)<m.program.len(){if !m.breakpoints.remove(&a){m.breakpoints.insert(a);}}}}
                        if ui.button(t("Clear","Temizle")).clicked(){m.breakpoints.clear();}
                    });
                    ui.label(format!("Breakpoints: {:?}",m.breakpoints));ui.label(format!("Stack: {:?}",m.stack));
                    ui.separator();
                    ui.collapsing(t("GPIO event trace","GPIO olay geçmişi"),|ui|{
                        for (cycle,v) in m.gpio_events.iter().rev().take(15){ui.monospace(format!("{cycle:>10}  {:08b}",v));}
                    });
                    ui.collapsing(t("Instruction trace","Komut geçmişi"),|ui|{for (cy,pc,w) in m.trace.iter().rev().take(24){ui.monospace(format!("{cy:>9}  {pc:04X}  {w:04X}"));}});
                    }
                    _=>{                        ui.add(egui::Slider::new(&mut self.suite.ram_bank,0..=3).text("Bank"));
                        egui::Grid::new("ram_values").striped(true).show(ui,|ui|{
                            for row in 0..16{let addr=self.suite.ram_bank*128+row*8;ui.monospace(format!("{addr:03X}"));for j in 0..8{ui.monospace(format!("{:02X}",m.memory((addr+j)as u16)));}ui.end_row();}
                        });
}
                    }
                    });
                    ui.label(&self.suite.sim_message);
                }
            });
            if proteus{self.suite.proteus.open=true;}
            if load{self.suite.running=false;match self.artifact.as_ref().map(|a|Machine::from_build(&a.build)){Some(Ok(m))=>{self.suite.inputs=[0;4];self.suite.circuit_lab.clear();self.suite.uart_studio=Default::default();self.suite.machine=Some(m);self.suite.sim_message.clear();},Some(Err(e))=>self.suite.sim_message=e,None=>{}}}
            if let Some(m)=&mut self.suite.machine{
                self.suite.signal_view.sync(m);if reset{self.suite.running=false;m.reset();self.suite.uart_studio=Default::default();self.suite.inputs=[0;4];self.suite.circuit_lab.clear();self.suite.sim_message.clear();}
                self.suite.circuit_lab.apply(self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,self.suite.inputs);
                if step{self.suite.running=false;if let Err(e)=m.step(){self.suite.sim_message=e;}}
                if self.suite.running{match m.run(self.suite.sim_budget){Ok(n) if n<self.suite.sim_budget=>{self.suite.running=false;self.suite.sim_message=format!("Stopped at {:04X}",m.pc);},Err(e)=>{self.suite.running=false;self.suite.sim_message=e;},_=>{}}ctx.request_repaint_after(std::time::Duration::from_millis(16));}
            }
            self.suite.debug=open;if !open{self.suite.running=false;}
        }
        if self.suite.programmer && !avr::is_avr(&self.selected_target){
            let mut open=true;let mut choose=false;let mut scan=false;let mut run=None;let mut save_report=false;let mut save_backup=false;let mut rebuild=false;let mut requested_mode=self.suite.firmware_only;
            let busy=self.suite.program_job.is_some();
            let output=self.artifact.as_ref().and_then(|a|a.output.as_ref().map(|p|(a.build.target.clone(),p.clone(),a.build.hex.clone())));
            let firmware_only=self.firmware_only_active();
            let hardware_electrical=if firmware_only{true}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty(),Err(_)=>false},None=>true}};
            let hardware_ready=if firmware_only{self.firmware_only_ready()}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.as_ref()==Some(&b))&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.is_none()),Err(_)=>false},None=>true}};
            let mut assembly_ready=true;
            let ready=hardware_ready&&output.as_ref().is_some_and(|(target,path,hex)|target==&self.selected_target&&fs::read_to_string(path).ok().as_deref()==Some(hex.as_str())&&programmer::validate_hex(hex,target).is_ok());
            egui::Window::new(t("RS Hardware Diagnostics / Programmer","RS Donanım Teşhisi / Programlayıcı")).open(&mut open).default_width(720.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                if (busy||self.suite.program_report.is_some())&&self.suite.program_dashboard.is_some(){
                    if let Some(s)=&self.suite.program_dashboard{programmer_dashboard::show(ui,s,self.suite.program_report.as_ref(),self.suite.program_runtime,tr);}
                    if let Some(report)=&self.suite.program_report{
                        if report.ok&&matches!(report.mode,programmer::Mode::Program|programmer::Mode::Verify){ui.checkbox(&mut self.suite.program_runtime,t("Operator observed expected physical behavior (not measured by IDE)","Beklenen fiziksel davranışı gözlemledim (IDE ölçümü değildir)"));}
                        if ui.button(t("Save session report","Oturum raporunu kaydet")).clicked(){save_report=true;}
                    }
                    ui.separator();
                }
                if self.project.is_some(){
                    ui.group(|ui|{
                        ui.strong(t("Programming workflow","Programlama yöntemi"));
                        ui.add_enabled_ui(!busy,|ui|{
                            ui.radio_value(&mut requested_mode,false,t("Hardware-checked (saved model if present)","Donanım denetimli (varsa kayıtlı şema)"));
                            ui.radio_value(&mut requested_mode,true,t("Firmware only — no schematic required","Yalnız firmware — şema zorunlu değil"));
                            rebuild=ui.button(t("Build project F5","Projeyi derle F5")).clicked();
                        });
                        if requested_mode{ui.colored_label(Color32::YELLOW,t("Model and ERC are not checked in this mode. Both supply options remain available under standard electrical checks. PICkit power requires an isolated target with confirmed load <=20 mA; disconnect LCD/backlight and motors. Saved schematics and drafts are preserved.","Bu modda şema ve ERC denetlenmez. Her iki besleme seçeneği standart elektrik kontrolleriyle kullanılabilir. PICkit beslemesi için doğrulanmış <=20 mA izole hedef gerekir; LCD/arka ışığı ve motorları ayır. Kayıtlı şema ve taslaklar korunur."));}
                    });
                    if requested_mode!=self.suite.firmware_only||rebuild{return;}
                }
                ui.heading(t("Safe programming session","Güvenli programlama oturumu"));
                ui.label(t("External 5 V recommended. PICkit 3 power for isolated low-current target only. Never power from two sources. Close MPLAB IPE/IDE before connecting. Tool firmware may be updated by Microchip during connection; no automatic RS Code retry.","Harici 5 V önerilir. PICkit 3 beslemesi yalnız izole düşük akımlı hedef içindir. İki kaynaktan besleme yapma. MPLAB IPE/IDE'yi kapat. Microchip bağlantıda programlayıcı firmware'ini güncelleyebilir; RS Code otomatik tekrar denemez."));
                ui.add_enabled_ui(!busy,|ui|{
                    ui.label(t("1 / Installed IPECMD","1 / Kurulu IPECMD"));
                    ui.small(t("PICkit 3: MPLAB X IPE 3.10–6.20; capabilities detected from installed help. Standalone PICkit 3 Programmer v3.10 is a different application.","PICkit 3: MPLAB X IPE 3.10–6.20; yetenekler kurulu CLI yardımından belirlenir. Bağımsız PICkit 3 Programmer v3.10 farklı bir uygulamadır."));
                    ui.horizontal(|ui|{if ui.text_edit_singleline(&mut self.suite.ipe_path).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}if ui.button(t("Choose","Seç")).clicked(){choose=true;}if ui.button(t("Find installations","Kurulumları bul")).clicked(){scan=true;}});
                    for p in &self.suite.program_paths{if ui.selectable_label(self.suite.ipe_path==p.to_string_lossy(),p.display().to_string()).clicked(){self.suite.ipe_path=p.display().to_string();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}
                    egui::ComboBox::from_id_salt("programmer_tool").selected_text(&self.suite.tool).show_ui(ui,|ui|{for tool in ["PK3","PK4","PK5"]{if ui.selectable_value(&mut self.suite.tool,tool.into(),tool).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}});
                    ui.label(format!("{} · {}",self.selected_target.to_uppercase(),self.suite.tool));
                    if ui.add_enabled(!self.suite.ipe_path.is_empty(),egui::Button::new(t("Discover USB programmer (no target access)","USB programlayıcıyı tara (hedefe erişmez)"))).clicked(){run=Some(programmer::Mode::Discover);}
                    ui.separator();ui.strong(t("2 / Power management and electrical check","2 / Besleme yönetimi ve elektrik kontrolü"));
                    let old_power=self.suite.program_tool_power;
                    ui.horizontal_wrapped(|ui|{
                        ui.radio_value(&mut self.suite.program_tool_power,false,t("External regulated 5 V","Harici regüle 5 V"));
                        ui.radio_value(&mut self.suite.program_tool_power,true,t("PICkit 3 target power","PICkit 3 hedef beslemesi"));
                    });
                    if old_power!=self.suite.program_tool_power{
                        self.suite.program_voltage.clear();self.suite.program_wiring=false;self.suite.program_low_load=false;self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;
                    }
                    if self.suite.program_tool_power{
                        ui.colored_label(Color32::YELLOW,t("PICkit 3 maximum 30 mA; RS Code isolated target policy <=20 mA. No LCD/backlight, motor or external supply.","PICkit 3 en çok 30 mA; RS Code izole hedef politikası <=20 mA. LCD/arka ışık, motor veya harici kaynak bağlama."));
                        ui.horizontal(|ui|{ui.label(t("Requested VDD (V)","İstenen VDD (V)"));if ui.text_edit_singleline(&mut self.suite.program_setpoint).changed(){self.suite.program_voltage.clear();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}});
                        ui.small(t("4.75–5.00 V setpoint; not measured voltage. Probe power may stop after IPECMD exits.","4,75–5,00 V ayar değeri; ölçüm değildir. IPECMD kapanınca besleme kesilebilir."));
                        if ui.checkbox(&mut self.suite.program_low_load,t("Isolated target, load known <=20 mA; all other power sources disconnected","İzole hedef, yükün <=20 mA olduğu doğrulandı; diğer güç kaynakları ayrıldı")).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}
                    }
                    ui.horizontal(|ui|{ui.label(if self.suite.program_tool_power{t("Measured VDD (V), optional","Ölçülen VDD (V), isteğe bağlı")}else{t("Measured VDD (V), required","Ölçülen VDD (V), zorunlu")});if ui.text_edit_singleline(&mut self.suite.program_voltage).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}});
                    if ui.checkbox(&mut self.suite.program_wiring,t("Only selected supply, common ground, correct VPP/PGC/PGD, no conflicting client","Yalnız seçili besleme, ortak GND, doğru VPP/PGC/PGD, başka programlayıcı istemcisi kapalı")).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}
                    if self.suite.program_tool_power{
                        ui.small(t("IPECMD/PICkit manages voltage protection for every target operation. Leave manual reading blank if unavailable. Reported faults block success; no independent numeric measurement is implied.","Her hedef işleminde IPECMD/PICkit gerilim koruması kullanılır. Ölçümün yoksa manuel alanı boş bırak. Bildirilen hatalar başarıyı engeller; bağımsız sayısal ölçüm varsayılmaz."));
                    }else{ui.small(t("External supply: measured 4.75–5.25 V required. Never enter guessed voltage.","Harici besleme: ölçülen 4,75–5,25 V zorunlu. Tahmini voltaj girme."));}
                    // Preserve main's five physical ICSP confirmations for modeled
                    // projects without weakening the explicit firmware-only path.
                    if !firmware_only {
                        if let Some(board)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()){
                            let context=format!("{:?}|{}|{}|{}|{}|{}|{}|{}",self.project.as_ref().map(|p|&p.path),self.selected_target,self.suite.tool,self.suite.program_tool_power,self.suite.program_setpoint,self.suite.ipe_path,self.suite.program_voltage,self.suite.program_wiring);
                            ui.push_id("programming_assembly",|ui|{
                                ui.collapsing(t("ICSP connection checklist","ICSP bağlantı kontrol listesi"),|ui|{
                                    assembly_ready=self.suite.wiring_guide.programming(ui,board,&context,tr);
                                });
                                // The checklist must be visibly evaluated this frame.
                                // A collapsed checklist cannot authorize a write.
                            });
                            if !self.suite.wiring_guide.confirmations_ready(board,&context){assembly_ready=false;}
                            if !assembly_ready{self.suite.confirm_program=false;self.lab.erase_confirm=false;ui.colored_label(Color32::YELLOW,t("Complete all five ICSP confirmations before target operations.","Hedef işlemlerinden önce beş ICSP bağlantı onayını tamamla."));}
                        }
                    }else{
                        self.suite.wiring_guide.reset_confirmations();
                    }
                    let check=|mode|programmer::electrical_check(&programmer::Request{exe:PathBuf::new(),tool:self.suite.tool.clone(),target:self.selected_target.clone(),mode,hex:None,voltage:self.suite.program_voltage.clone(),tool_power:self.suite.program_tool_power,setpoint:self.suite.program_setpoint.clone(),low_load:self.suite.program_low_load,wiring:self.suite.program_wiring,confirmed:false,release:false,experimental_id:false}).is_ok();
                    let base=!self.suite.ipe_path.is_empty()&&rustpic::device_info(&self.selected_target).is_some();
                    let enabled=base&&assembly_ready&&hardware_electrical&&check(programmer::Mode::Program);
                    if ui.add_enabled(base&&hardware_electrical&&check(programmer::Mode::Diagnose),egui::Button::new(t("Diagnose / read physical Device ID","Teşhis / fiziksel Device ID oku"))).clicked(){run=Some(programmer::Mode::Diagnose);}
                    ui.separator();ui.strong(t("3 / Firmware & authorization","3 / Firmware ve onay"));
                    if !hardware_ready{ui.colored_label(Color32::LIGHT_RED,if firmware_only{t("Build current project in firmware-only mode.","Güncel projeyi yalnız firmware modunda derle.")}else{t("Hardware model changed, invalid, or incompatible with selected power. Save model and rebuild F5, or explicitly select firmware-only mode.","Donanım modeli değişti, geçersiz veya beslemeyle uyumsuz. Şemayı kaydet ve F5 ile derle ya da açıkça yalnız firmware modunu seç.")});}
                    if let Some((target,path,_))=&output{ui.label(format!("{} | {}",target.to_uppercase(),path.display()));}
                    ui.colored_label(if ready{Color32::LIGHT_GREEN}else{Color32::YELLOW},if ready{t("Fresh native HEX passed checksum, bounds and config checks","Güncel HEX checksum, adres ve config denetiminden geçti")}else{t("Build F5 / export fresh HEX before writing","Yazmadan önce F5 ile derle / güncel HEX dışa aktar")});
                    ui.checkbox(&mut self.suite.program_release,t("Request release from reset on verification (-OL); only with safe loads","Doğrulamada resetten çıkar (-OL); yalnız güvenli yüklerle"));
                    ui.collapsing(t("Advanced / experimental programming","Gelişmiş / deneysel programlama"),|ui|{
                        if ui.checkbox(&mut self.suite.experimental_id,t("Attempt once if physical ID reads 0x0000 or 0x3FFF","Fiziksel ID 0x0000 veya 0x3FFF ise bir kez yazmayı dene")).changed(){self.suite.confirm_program=false;}
                        if self.suite.experimental_id{ui.colored_label(Color32::YELLOW,t("Only for a physically checked, isolated, known model and healthy target. Never use on a hot or suspected shorted device. Wrong model, supply faults and other errors still block. Identity remains unverified; no success claim or reset release without identity.","Yalnız fiziksel modeli doğrulanmış, izole ve sağlıklı hedefte kullan. Isınan veya kısa devre şüpheli hedefte kullanma. Yanlış model, besleme ve diğer hatalar yine engellenir. Kimlik doğrulanmamış kalır; kimlik yoksa başarı veya resetten çıkarma yok."));}
                    });
                    ui.checkbox(&mut self.suite.confirm_program,if self.suite.experimental_id{t("I verified the physical model, isolated healthy target and accept experimental write/erase risk","Fiziksel modeli, izole sağlıklı hedefi doğruladım; deneysel yazma/silme riskini kabul ediyorum")}else{t("Authorize program (may erase previous firmware/EEPROM)","Programlamayı onaylıyorum (önceki firmware/EEPROM silinebilir)")});
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(enabled&&ready&&self.suite.confirm_program,egui::Button::new(if self.suite.experimental_id{t("Experimental program attempt","Deneysel programlama denemesi")}else{t("Program + independent verify","Programla + bağımsız doğrula")})).clicked(){run=Some(programmer::Mode::Program);}
                        if ui.add_enabled(enabled&&ready,egui::Button::new(t("Verify only","Yalnız doğrula"))).clicked(){run=Some(programmer::Mode::Verify);}
                    });
                    ui.separator();ui.strong(t("Read-only device maintenance","Salt okunur cihaz bakımı"));
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(enabled,egui::Button::new(t("Read / backup memory","Belleği oku / yedekle"))).clicked(){run=Some(programmer::Mode::Read);}
                        if ui.add_enabled(enabled,egui::Button::new(t("Blank check","Boş bellek kontrolü"))).clicked(){run=Some(programmer::Mode::BlankCheck);}
                    });
                    ui.small(t("Readback may contain protected or incomplete data; it is not a verified restoration image.","Okunan bellek korumalı veya eksik olabilir; doğrulanmış geri yükleme imajı değildir."));
                    ui.collapsing(t("Destructive operations","Yıkıcı işlemler"),|ui|{
                        ui.checkbox(&mut self.lab.erase_confirm,t("Authorize full device erase; data may be lost","Tam cihaz silme işlemini onaylıyorum; veriler kaybolabilir"));
                        if ui.add_enabled(enabled&&self.lab.erase_confirm,egui::Button::new(t("Erase PIC","PIC belleğini sil"))).clicked(){run=Some(programmer::Mode::Erase);}
                    });
                });
                ui.separator();
                if busy{ui.spinner();ui.label(t("Session active. Do not unplug or close RS Code.","Oturum aktif. Kabloyu çekme veya RS Code'u kapatma."));}
                if let Some(report)=&self.suite.program_report{
                    if self.suite.program_dashboard.is_none(){ui.colored_label(if report.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},localization::message(&report.summary,tr));}
                    if let Some((_,target_log))=report.log.split_once("=== Read physical Device ID"){show_program_diagnostics(ui,target_log,tr);}
                    else if !report.ok{ui.small(t("Target telemetry unavailable; inspect session result.","Hedef ölçümü yok; oturum sonucunu incele."));}
                }
                if let Some(image)=&self.suite.program_readback{
                    ui.collapsing(t("Memory viewer / readback","Bellek görüntüleyicisi / okunan yedek"),|ui|{
                        ui.label(format!("{} | {} {}",image.target.to_uppercase(),image.bytes.len(),t("address bytes","adres baytı")));
                        ui.small(t("Readback snapshot, not live memory. Unreported addresses are not assumed blank.","Okuma anındaki kopya, canlı bellek değil. Bildirilmeyen adresler boş varsayılmaz."));
                        if ui.button(t("Export original readback HEX (new file)","Orijinal HEX yedeğini dışa aktar (yeni dosya)")).clicked(){save_backup=true;}
                        let rows:Vec<_>=image.bytes.keys().map(|a|a/2).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                        let pages=rows.len().div_ceil(64).max(1);self.suite.program_memory_page=self.suite.program_memory_page.min(pages-1);
                        ui.horizontal(|ui|{if ui.add_enabled(self.suite.program_memory_page>0,egui::Button::new("◀")).clicked(){self.suite.program_memory_page-=1;}ui.label(format!("{} / {}",self.suite.program_memory_page+1,pages));if ui.add_enabled(self.suite.program_memory_page+1<pages,egui::Button::new("▶")).clicked(){self.suite.program_memory_page+=1;}});
                        egui::ScrollArea::vertical().id_salt("readback_memory").max_height(240.).show(ui,|ui|{egui::Grid::new("readback_words").striped(true).show(ui,|ui|{
                            ui.strong(t("Word address","Sözcük adresi"));ui.strong(t("Raw word","Ham sözcük"));ui.end_row();
                            for a in rows.iter().skip(self.suite.program_memory_page*64).take(64){ui.monospace(format!("0x{a:04X}"));ui.monospace(image.word(*a).map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into()));ui.end_row();}
                        });});
                    });
                }
                ui.collapsing(t("Configuration words / offline draft","Yapılandırma sözcükleri / çevrimdışı taslak"),|ui|{
                    if let Some(dev)=rustpic::device_info(&self.selected_target){
                        for (addr,value) in dev.config(){let read=self.suite.program_readback.as_ref().filter(|i|i.target==self.selected_target).and_then(|i|i.word(addr as u32));ui.monospace(format!("0x{addr:04X} | {} 0x{value:04X} | {} {}",t("Compiler","Derleyici"),t("Readback","Okunan"),read.map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into())));}
                        ui.label(t("Draft raw 14-bit word (hex, analysis only)","Taslak ham 14 bit sözcük (hex, yalnız analiz)"));
                        ui.text_edit_singleline(&mut self.suite.program_config_draft);
                        if let Ok(v)=u16::from_str_radix(self.suite.program_config_draft.trim().trim_start_matches("0x"),16){if v<=0x3fff{ui.monospace(format!("{v:014b}"));ui.small(t("Draft does not change the compiler or hardware.","Taslak derleyiciyi veya donanımı değiştirmez."));}else{ui.colored_label(Color32::LIGHT_RED,t("Outside 14-bit range","14 bit aralığı dışında"));}}
                        ui.small(t("Device-specific fuse editing and hardware writes are not qualified; compiler safety profile remains enforced.","Cihaza özgü fuse düzenleme ve donanıma yazma doğrulanmadı; derleyicinin güvenli profili korunuyor."));
                    }
                });
                ui.collapsing(t("Session history (local, last 100)","Oturum geçmişi (yerel, son 100)"),|ui|{
                    let history=&self.settings.program_history;
                    let ok=history.iter().filter(|x|x.ok).count();ui.label(format!("{}: {} | {}: {ok} | {}: {}",t("Total","Toplam"),history.len(),t("Successful","Başarılı"),t("Unsuccessful","Başarısız"),history.len()-ok));
                    egui::ScrollArea::vertical().id_salt("program_history").max_height(200.).show(ui,|ui|{for x in history.iter().rev(){ui.horizontal_wrapped(|ui|{ui.colored_label(if x.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},format!("{} · {}",x.target.to_uppercase(),localization::message(&x.mode,tr)));ui.small(format!("{:.1} s | UTC epoch {}",x.seconds,x.epoch));});ui.small(localization::message(&x.summary,tr));ui.separator();}});
                    if ui.button(t("Copy history as JSON","Geçmişi JSON olarak kopyala")).clicked(){if let Ok(s)=serde_json::to_string_pretty(history){ui.ctx().copy_text(s);}}
                });
                if busy&&!self.suite.program_live.is_empty(){egui::CollapsingHeader::new(t("Live tool output (when flushed)","Canlı araç çıktısı (yazıldıkça)")).default_open(true).show(ui,|ui|{egui::ScrollArea::vertical().id_salt("live_ipe").max_height(180.).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::message(&self.suite.program_live,tr));});});}
                ui.collapsing(t("Analyze external MPLAB log (offline)","Harici MPLAB logunu analiz et (çevrimdışı)"),|ui|{
                    ui.add(egui::TextEdit::multiline(&mut self.suite.program_pasted_log).desired_rows(4).hint_text(t("Paste Microchip log here","Microchip logunu buraya yapıştır")));
                    show_program_diagnostics(ui,&self.suite.program_pasted_log,tr);
                });
                egui::CollapsingHeader::new(t("Detailed session output","Ayrıntılı oturum çıktısı")).default_open(false).show(ui,|ui|{
                    egui::ScrollArea::vertical().id_salt("localized_program_log").max_height(300.0).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::session(&self.suite.program_log,tr));});
                });
                ui.collapsing(t("Raw Microchip / IPECMD technical log","Ham Microchip / IPECMD teknik kaydı"),|ui|{if ui.button(t("Copy raw log","Ham kaydı kopyala")).clicked(){ui.ctx().copy_text(self.suite.program_log.clone());}egui::ScrollArea::vertical().id_salt("raw_program_log").max_height(240.0).show(ui,|ui|{ui.monospace(&self.suite.program_log);});});
            });self.suite.programmer=open||busy;
            if !busy&&requested_mode!=self.suite.firmware_only{self.set_firmware_only(requested_mode);}
            if !busy&&rebuild{self.action(Action::BuildProject);}
            if !open{self.lab.erase_confirm=false;self.suite.confirm_program=false;self.suite.experimental_id=false;self.suite.wiring_guide.reset_confirmations();}
            if scan{self.suite.program_paths=programmer::discover_paths();if self.suite.program_paths.is_empty(){self.suite.program_log="No standard installation found. Choose ipecmd.exe manually.".into();}}
            if choose{if let Some(p)=FileDialog::new().add_filter("IPECMD",&["exe"]).pick_file(){self.suite.ipe_path=p.display().to_string();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}
            if save_backup{if let Some(image)=&self.suite.program_readback{if let Some(path)=FileDialog::new().add_filter("Intel HEX",&["hex"]).set_file_name("readback.hex").save_file(){if let Err(e)=image.save_new(&path){self.log(e,true);}else{self.log(t("Readback exported","Bellek yedeği dışa aktarıldı"),false);}}}}
            if save_report{if let Some(report)=&self.suite.program_report{if let Some(p)=FileDialog::new().set_file_name("RS_Programmer_Session.txt").save_file(){let summary=self.suite.program_dashboard.as_ref().map(|s|s.summary(Some(report),self.suite.program_runtime,tr)).unwrap_or_default();let data=format!("{summary}\n\n=== RAW IPECMD LOG ===\n{}\nRuntime observation (manual): {}\n",report.log,self.suite.program_runtime);if let Err(e)=fs::write(p,data){self.log(e.to_string(),true);}}}}
            if let Some(mode)=run{
                if !matches!(mode,programmer::Mode::Discover|programmer::Mode::Diagnose)&&(!assembly_ready||requested_mode!=firmware_only||rebuild){
                    self.log(t("Confirm current wiring and rebuild before target operations","Hedef işlemleri öncesi güncel bağlantıyı doğrula ve yeniden derle"),true);return;
                }
                let hex=if ready{output.map(|(_,_,hex)|hex)}else{None};
                let confirmed=match mode{programmer::Mode::Program=>self.suite.confirm_program,programmer::Mode::Erase=>self.lab.erase_confirm,_=>false};
                let request=programmer::Request{exe:PathBuf::from(&self.suite.ipe_path),tool:self.suite.tool.clone(),target:self.selected_target.clone(),mode,hex,voltage:self.suite.program_voltage.clone(),tool_power:self.suite.program_tool_power,setpoint:self.suite.program_setpoint.clone(),low_load:self.suite.program_low_load,wiring:self.suite.program_wiring,confirmed,release:self.suite.program_release&&matches!(mode,programmer::Mode::Program|programmer::Mode::Verify),experimental_id:mode==programmer::Mode::Program&&self.suite.experimental_id};
                self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;self.suite.program_log.clear();self.suite.program_runtime=false;
                self.suite.debug=false;self.suite.running=false;self.suite.market=false;self.suite.assistant=false;
                if mode==programmer::Mode::Read{self.suite.program_readback=None;self.suite.program_memory_page=0;}self.suite.program_live.clear();
                self.suite.program_dashboard=Some(programmer_dashboard::Session::new(&request));
                self.suite.program_job=Some(programmer::start(request));
            }
        }
        if self.suite.market{
            let mut open=true;
            egui::Window::new(t("RS Extension Library","RS Eklenti Kütüphanesi")).open(&mut open).default_width(680.0).max_height((ctx.screen_rect().height()-80.).max(200.)).vscroll(true).show(ctx,|ui|{
                ui.label(t("Offline curated packages; no remote registry or executable plug-ins.","Çevrimdışı seçilmiş paketler; uzak mağaza veya çalıştırılabilir eklenti yok."));
                ui.add(egui::TextEdit::singleline(&mut self.suite.market_query).hint_text(t("Search packages","Paket ara")));
                let q=self.suite.market_query.to_lowercase();
                ui.label(format!("{}: {} | {}: {}",t("Official offline packages","Resmî çevrimdışı paketler"),suite::catalog().len(),t("Installed","Kurulu"),self.settings.extensions.len()));
                if ui.button(t("Manage installed / import local","Kurulu eklentileri yönet / yerel içe aktar")).clicked(){self.extensions_open=true;}
                for p in suite::catalog().into_iter().filter(|p|p.name.to_lowercase().contains(&q)||p.id.contains(&q)){
                    ui.separator();ui.heading(&p.name);ui.small(format!("{} · v{} · {} {}",p.id,p.version,p.snippets.len(),t("snippets","kod parçacığı")));ui.collapsing(t("Contents / examples","İçerik / örnekler"),|ui|{for s in &p.snippets{ui.strong(&s.prefix);ui.small(&s.description);}});
                    let installed=self.settings.extensions.iter().any(|e|e.id==p.id);
                    if ui.add_enabled(!installed,egui::Button::new(if installed{t("Installed","Kurulu")}else{t("Install package","Paketi kur")})).clicked(){self.settings.extensions.push(p);}
                }
                ui.separator();ui.label(t("Theme collection","Tema koleksiyonu"));
                for theme in THEMES{if ui.selectable_value(&mut self.settings.theme,theme,theme.name()).changed(){self.apply_theme(ctx);}}
            });self.suite.market=open;
        }
        if self.suite.assistant{
            let mut open=true;let mut ask=false;
            egui::Window::new("RS Intelligence").open(&mut open).default_width(660.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                ui.label(t("Optional Ollama CLI assistant. Requires installed Ollama and a local model. No automatic edits; model output can be wrong. Ollama configuration determines whether a model is local or remote.","İsteğe bağlı Ollama CLI asistanı. Ollama ve yerel model gerekir. Otomatik düzenleme yok; model yanılabilir. Yerel/uzak çalışma Ollama yapılandırmasına bağlıdır."));
                ui.horizontal(|ui|{ui.label("Model");ui.text_edit_singleline(&mut self.suite.model);});
                ui.checkbox(&mut self.suite.include_source,t("Include active source in prompt","Aktif kaynağı isteme dahil et"));
                ui.add(egui::TextEdit::multiline(&mut self.suite.prompt).desired_rows(4).hint_text(t("Ask about PIC code...","PIC kodu hakkında sor...")));
                if ui.add_enabled(self.suite.ai_job.is_none()&&!self.suite.prompt.trim().is_empty(),egui::Button::new(t("Ask Ollama","Ollama'ya sor"))).clicked(){ask=true;}
                if self.suite.ai_job.is_some(){ui.spinner();}
                if ui.button(t("Copy answer","Yanıtı kopyala")).clicked(){ctx.copy_text(self.suite.answer.clone());}
                egui::ScrollArea::vertical().max_height(350.0).show(ui,|ui|{ui.label(&self.suite.answer);});
            });self.suite.assistant=open;
            if ask{
                let model=self.suite.model.trim().to_owned();
                if model.is_empty()||model.starts_with('-')||model.contains("cloud")||!model.chars().all(|c|c.is_ascii_alphanumeric()||":._/-".contains(c)){self.suite.answer="Choose a valid local model name".into();}
                else{
                    let code=if self.suite.include_source{self.active_doc().map(|d|d.text.chars().take(20_000).collect::<String>()).unwrap_or_default()}else{String::new()};
                    let prompt=format!("You are an embedded programming assistant. RustPIC is a limited u8 Rust subset, not rustc. Target {} XT 4MHz. Use explicit u8 bindings, wrapping_add/sub, read_reg/write_reg, literal delay_ms, simple functions. Explain limitations and do not claim hardware verification.\nQuestion: {}\nSource (if opted in):\n{}",self.selected_target,self.suite.prompt,code);
                    self.suite.ai_job=Some(suite::start(PathBuf::from("ollama"),vec!["run".into(),model,prompt]));
                }
            }
        }
    }

    fn settings_center(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);let mut theme_changed=false;
        egui::SidePanel::left("settings_nav").default_width(200.0).resizable(false).show(ctx,|ui|{
            ui.heading(t("Control center","Kontrol merkezi"));ui.add_space(12.0);
            for (name,p) in [(t("Appearance & editor","Görünüm ve editör"),Panel::Settings),(t("Updates","Güncellemeler"),Panel::Updates),(t("Toolchains","Araç zincirleri"),Panel::Toolchains),(t("Product Doctor","Ürün teşhis merkezi"),Panel::Doctor),(t("Release archive","Sürüm arşivi"),Panel::Archive),(t("PIC Bench Studio","PIC deney stüdyosu"),Panel::Bench),(t("Guided Lab Pack","Rehberli deney paketi"),Panel::GuidedLab),(t("Feedback & support","Geri bildirim ve destek"),Panel::Feedback)]{ui.selectable_value(&mut self.shell.panel,p,name);}
            ui.separator();if ui.button(t("Back to workspace","Çalışma alanına dön")).clicked(){self.shell.panel=Panel::Workspace;}
        });
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{
            match self.shell.panel{
                Panel::Settings=>{
                    ui.heading(t("Appearance & editor","Görünüm ve editör"));ui.label(t("Personalize your workspace.","Çalışma alanını kişiselleştir."));ui.add_space(12.0);
                    ui.strong(t("Color theme","Renk teması"));
                    egui::Grid::new("theme_cards").num_columns(2).spacing([12.0,10.0]).show(ui,|ui|{
                        for (i,theme) in THEMES.into_iter().enumerate(){
                            let active=self.settings.theme==theme;
                            let color=match theme{Theme::Tunix=>Color32::from_rgb(35,63,90),Theme::Dark=>Color32::from_gray(45),Theme::Light=>Color32::from_gray(235),Theme::Graphite=>Color32::from_rgb(62,65,72),Theme::Ocean=>Color32::from_rgb(23,66,92),Theme::Forest=>Color32::from_rgb(36,76,55),Theme::Paper=>Color32::from_rgb(236,228,210),Theme::HighContrast=>Color32::BLACK};
                            let text=RichText::new(format!("{}{}",if active{"●  "}else{""},theme.name())).color(if theme.light(){Color32::BLACK}else{Color32::WHITE}).strong();
                            if ui.add_sized([200.0,48.0],egui::Button::new(text).fill(color)).clicked(){self.settings.theme=theme;theme_changed=true;}
                            if i%2==1{ui.end_row();}
                        }
                    });
                    ui.separator();ui.strong(t("Editor","Editör"));
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.font_size,10.0..=26.0).text(t("Font size","Yazı boyutu"))).changed();
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.ui_font_size,12.0..=22.0).text(t("Interface text size","Arayüz yazı boyutu"))).changed();
                    ui.checkbox(&mut self.settings.highlight,t("Syntax highlighting","Sözdizimi renkleri"));ui.checkbox(&mut self.settings.completion,t("PIC completion","PIC kod önerileri"));ui.checkbox(&mut self.settings.live_check,t("PIC live diagnostics","PIC canlı teşhis"));
                    ui.separator();ui.strong(t("Workspace","Çalışma alanı"));ui.checkbox(&mut self.settings.show_explorer,t("Explorer panel","Gezgin paneli"));ui.checkbox(&mut self.settings.show_console,t("Build output panel","Derleme konsolu"));
                    ui.horizontal(|ui|{ui.radio_value(&mut self.settings.turkish,true,"Türkçe");ui.radio_value(&mut self.settings.turkish,false,"English");});
                },
                Panel::Updates=>{
                    ui.heading(t("Updates & release channels","Güncellemeler ve sürüm kanalları"));ui.add_space(12.0);
                    ui.label(RichText::new(format!("RS Code {IDE_VERSION}")).size(25.0).strong());ui.label(format!("RustPIC {}",rustpic::VERSION));
                    if ui.add_enabled(self.shell.update_job.is_none(),egui::Checkbox::new(&mut self.settings.preview_updates,t("Windows development packages (launcher)", "Windows geliştirme paketleri (launcher)"))).changed(){self.shell.update_info=None;self.shell.update_status.clear();}
                    if ui.add_enabled(self.shell.update_job.is_none(),egui::Button::new(t("Check for updates","Güncellemeleri denetle"))).clicked(){self.shell.update_info=None;self.shell.update_status=t("Checking GitHub…","GitHub denetleniyor…").into();self.shell.update_job=Some(updates::check(self.settings.preview_updates));}
                    if self.shell.update_job.is_some(){ui.spinner();}
                    ui.label(&self.shell.update_status);
                    if let Some(i)=&self.shell.update_info{ui.label(format!("{}: {}",t("Available release","Yayımlanan sürüm"),i.version));if i.available{ui.strong(t("New version available","Yeni sürüm var"));}else{ui.label(t("No newer published release","Daha yeni yayımlanmış sürüm yok"));}if i.preview_build{ui.weak(t("Successful Windows build · GitHub sign-in may be required for direct download","Başarılı Windows derlemesi · Doğrudan indirmede GitHub girişi gerekebilir"));}ui.hyperlink_to(t("Open package / download","Paketi aç / indir"),&i.url);}
                    ui.hyperlink_to(t("All releases","Tüm sürümler"),"https://github.com/TunahanDso/pic_rust/releases");ui.hyperlink_to(t("Build artifacts","Derleme paketleri"),"https://github.com/TunahanDso/pic_rust/actions");
                    ui.separator();ui.small(t("Windows launcher checks development packages on each start. Save your work, close RS Code and reopen the launcher to update. Portable installations can use the download link.","Windows launcher her açılışta geliştirme paketlerini denetler. Çalışmanı kaydet, RS Code’u kapat ve güncellemek için launcher’ı yeniden aç. Taşınabilir kurulumda indirme bağlantısını kullanabilirsin."));
                },
                Panel::Toolchains=>{
                    ui.heading(t("Toolchain manager","Araç zinciri yöneticisi"));ui.add_space(10.0);
                    ui.strong("RustPIC / PIC16");ui.label(format!("{} · {}",rustpic::VERSION,t("Embedded in RS Code","RS Code içinde gömülü")));
                    ui.separator();ui.strong("Arduino / AVR");ui.label("Uno R3 • Nano Classic • ATmega328P • 16 MHz");
                    ui.label(t("Install Rust nightly + rust-src, AVR GCC / binutils / libc and avrdude. Tools must be on PATH.","Rust nightly + rust-src, AVR GCC / binutils / libc ve avrdude kur. Araçlar PATH üzerinde bulunmalı."));
                    ui.monospace("rustup toolchain install nightly --component rust-src");
                    ui.hyperlink_to("Rust AVR target documentation","https://doc.rust-lang.org/rustc/platform-support/avr-none.html");
                    ui.horizontal_wrapped(|ui|{for (name,exe,args) in [("Rust nightly","rustc",vec!["+nightly","--version"]),("AVR GCC","avr-gcc",vec!["--version"]),("AVR objcopy","avr-objcopy",vec!["--version"]),("AVRDUDE","avrdude",vec!["-?"])]{
                        if ui.add_enabled(self.shell.tool_job.is_none(),egui::Button::new(name)).clicked(){self.shell.tool_job=Some(suite::start(PathBuf::from(exe),args.into_iter().map(str::to_owned).collect()));}
                    }});if self.shell.tool_job.is_some(){ui.spinner();}ui.monospace(localization::message(&self.shell.tool_log,tr));
                    ui.separator();ui.label(t("More families (ARM, ESP32, RP2040): not implemented in this release.","Diğer aileler (ARM, ESP32, RP2040): bu sürümde henüz yok."));
                    ui.separator();ui.heading(t("Arduino learning path","Arduino öğrenme rehberi"));
                    ui.label(t("1. Create an Uno R3 or Nano Classic project. 2. Inspect the Rust no_std blink example (D13/PB5). 3. F5, trust the project, save and build. 4. Export HEX or use Upload with a verified serial port. The Timer0 example assumes a 16 MHz clock. PIC intrinsics are not Rust AVR APIs.","1. Uno R3 veya klasik Nano projesi oluştur. 2. Rust no_std blink örneğini incele (D13/PB5). 3. F5 ile projeye güven, kaydet ve derle. 4. HEX dışa aktar veya doğrulanmış seri portla Yükle. Timer0 örneği 16 MHz varsayar. PIC intrinsics AVR Rust API değildir."));
                    ui.hyperlink_to("avr-hal examples","https://github.com/Rahix/avr-hal");
                },Panel::Doctor=>self.shell.doctor.ui(ui,tr),Panel::Archive=>self.shell.archive.ui(ui,tr),Panel::Bench=>self.shell.bench.ui(ui,tr,self.artifact.as_ref().map(|a|&a.build)),Panel::GuidedLab=>self.shell.guided.ui(ui,tr),Panel::Feedback=>self.shell.feedback.ui(ui,tr,&self.selected_target),Panel::Workspace=>{}
            }
        });});
        if theme_changed{self.apply_theme(ctx);}
    }
    fn request_avr_build(&mut self,project_build:bool)->R<()>{
        if !project_build{return Err("Arduino uses Cargo project builds (F5), not single-file F7".into());}
        if self.shell.avr_job.is_some()||self.shell.upload_job.is_some(){return Err("AVR operation already running".into());}
        if !self.project.as_ref().is_some_and(|p|avr::is_avr(&p.manifest.target)){return Err("Open an Arduino .trs project".into());}
        self.shell.trust_open=true;Ok(())
    }
    fn poll_shell(&mut self,ctx:&egui::Context){
        if let Some(job)=&self.shell.avr_job{if let Some(result)=job.poll(){
            self.shell.avr_job=None;match result{Ok(path)=>{
                if !self.shell.avr_stale&&avr::is_avr(&self.selected_target){self.shell.avr_content=fs::read_to_string(&path).ok();if self.shell.avr_content.is_some(){self.shell.avr_hex=Some(path.clone());}self.log(format!("AVR HEX: {}",path.display()),false);}
                else{self.log("AVR build completed for previous workspace; rebuild active project",false);}
            },Err(e)=>self.log(e,true)}
        }else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
        if let Some(job)=&self.shell.update_job{match job.try_recv(){Ok(r)=>{self.shell.update_job=None;match r{Ok(info)=>{self.shell.update_status=if info.is_some(){loc(self.settings.turkish,"Update check completed","Güncelleme denetimi tamamlandı").into()}else{loc(self.settings.turkish,"No downloadable package found for this channel","Bu kanalda indirilebilir paket bulunamadı").into()};self.shell.update_info=info;},Err(e)=>self.shell.update_status=e}},Err(std::sync::mpsc::TryRecvError::Empty)=>ctx.request_repaint_after(std::time::Duration::from_millis(150)),Err(_)=>{self.shell.update_job=None;self.shell.update_status="Update worker disconnected".into();}}}
        if let Some(job)=&self.shell.tool_job{if let Some(r)=job.poll(){self.shell.tool_log=r;self.shell.tool_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
        if let Some(job)=&self.shell.upload_job{if let Some(r)=job.poll(){self.shell.upload_log=r;self.shell.upload_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
    }
    fn avr_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.shell.trust_open{
            let mut open=true;let mut go=false;
            egui::Window::new(t("Trust & build Arduino project","Arduino projesine güven ve derle")).open(&mut open).collapsible(false).show(ctx,|ui|{
                ui.label(t("Cargo can execute build scripts and download dependencies. Only build trusted projects. All open changes will be saved first.","Cargo derleme betiklerini çalıştırabilir ve bağımlılık indirebilir. Yalnızca güvendiğin projeleri derle. Önce açık değişiklikler kaydedilir."));
                if let Some(p)=&self.project{ui.monospace(p.root().display().to_string());}
                go=ui.button(t("Trust, save and build","Güven, kaydet ve derle")).clicked();
            });if !open||go{self.shell.trust_open=false;}
            if go{match self.save_all(){Ok(true)=>{if let Some(p)=self.project.clone(){if avr::is_avr(&p.manifest.target){self.invalidate();self.shell.avr_stale=false;self.shell.avr_job=Some(avr::build(p));self.log(t("Cargo AVR build running…","Cargo AVR derleniyor…"),false);}}},Ok(false)=>{},Err(e)=>self.log(e,true)}}
        }
        if self.shell.upload_open && avr::is_avr(&self.selected_target){
            let mut open=true;let mut upload=false;
            egui::Window::new(t("Arduino upload","Arduino yükleme")).open(&mut open).show(ctx,|ui|{
                ui.label(avr::label(&self.selected_target));ui.label(t("Requires avrdude and a connected compatible board. This overwrites existing firmware.","avrdude ve bağlı uyumlu kart gerekir. Mevcut firmware'in üzerine yazılır."));
                ui.horizontal(|ui|{ui.label(t("Serial port","Seri port"));if ui.text_edit_singleline(&mut self.shell.serial_port).changed(){self.shell.upload_confirm=false;}});
                if self.selected_target==avr::NANO&&ui.checkbox(&mut self.shell.old_bootloader,t("Old Nano bootloader (57600)","Eski Nano bootloader (57600)")).changed(){self.shell.upload_confirm=false;}
                if let Some(p)=&self.shell.avr_hex{ui.small(p.display().to_string());}
                ui.checkbox(&mut self.shell.upload_confirm,t("I verified board and port; authorize upload","Kartı ve portu doğruladım; yüklemeyi onaylıyorum"));
                upload=ui.add_enabled(self.lab.stream.is_none()&&self.shell.upload_confirm&&self.shell.avr_hex.is_some()&&self.shell.upload_job.is_none()&&avr::is_avr(&self.selected_target),egui::Button::new(t("Upload firmware","Firmware yükle"))).clicked();
                ui.separator();
                ui.label(t("USBasp ISP erase removes firmware and bootloader. EEPROM depends on EESAVE.","USBasp ISP silme, yazılımı ve bootloader’ı siler. EEPROM’un korunması EESAVE ayarına bağlıdır."));
                ui.checkbox(&mut self.lab.erase_confirm,t("Authorize chip erase on the connected USBasp target","USBasp’a bağlı hedefte çip silmeyi onaylıyorum"));
                if ui.add_enabled(self.lab.erase_confirm && self.shell.upload_job.is_none() && self.lab.stream.is_none(),egui::Button::new(t("Erase ATmega328P via USBasp","ATmega328P’yi USBasp ile sil"))).clicked(){
                    self.lab.erase_confirm=false;
                    self.shell.upload_job=Some(suite::start("avrdude".into(),["-p","m328p","-c","usbasp","-e"].map(String::from).to_vec()));
                }
                if self.shell.upload_job.is_some(){ui.spinner();}ui.monospace(localization::message(&self.shell.upload_log,tr));
            });self.shell.upload_open=open;if !open{self.lab.erase_confirm=false;}
            if upload{self.shell.upload_confirm=false;if let Some(p)=&self.shell.avr_hex{if self.shell.avr_content.is_none()||fs::read_to_string(p).ok().as_ref()!=self.shell.avr_content.as_ref(){self.shell.upload_log="HEX changed; rebuild".into();}else{match avr::upload_args(&self.selected_target,&self.shell.serial_port,p,self.shell.old_bootloader){Ok(args)=>self.shell.upload_job=Some(suite::start(PathBuf::from("avrdude"),args)),Err(e)=>self.shell.upload_log=e}}}}
        }
    }

}
impl eframe::App for Ide{
    fn auto_save_interval(&self)->std::time::Duration{std::time::Duration::from_secs(10)}
    fn save(&mut self,storage:&mut dyn eframe::Storage){
        if let Some(r)=&self.recovery{if let Err(e)=r.write(&self.docs,self.allow_exit){self.log(e.to_string(),true);}}
        if let Ok(s)=serde_json::to_string(&self.settings){storage.set_string("rs-code-settings",s);}
    }
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if self.suite.program_job.is_some(){
            if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}
            self.suite.programmer=true;
            egui::CentralPanel::default().show(ctx,|ui|{ui.vertical_centered(|ui|{ui.heading("RS Hardware Diagnostics");ui.label(loc(self.settings.turkish,"Programming session active — workspace locked","Programlama oturumu aktif — çalışma alanı kilitli"));});});
            self.suite_windows(ctx);return;
        }
        if ctx.input(|i|i.viewport().close_requested())&&self.hardware.dirty(){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.hardware.open=true;self.hardware.status="Save schematic or reload saved version before exiting".into();}
        else if ctx.input(|i|i.viewport().close_requested()) && !self.allow_exit && self.docs.iter().any(Doc::dirty){
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.close=Some(CloseAction::Exit);
        }
        if self.close.is_none()&&!self.new_project&&self.editing_manifest.is_none()&&!self.palette&&!self.shell.trust_open&&self.go_to.is_none(){
            if ctx.input_mut(|i|i.consume_key(Modifiers::COMMAND,Key::Comma)){self.action(Action::Preferences);}
            if ctx.input_mut(|i|i.consume_key(Modifiers::COMMAND.plus(Modifiers::SHIFT),Key::P)){self.palette=true;self.command_query.clear();}
            for (mods,key,action) in [(Modifiers::COMMAND,Key::N,Action::NewFile),(Modifiers::COMMAND,Key::O,Action::OpenFile),(Modifiers::COMMAND,Key::S,Action::Save),(Modifiers::COMMAND,Key::F,Action::Find),(Modifiers::COMMAND,Key::G,Action::GoTo),(Modifiers::NONE,Key::F7,Action::Build),(Modifiers::NONE,Key::F5,Action::BuildProject),(Modifiers::NONE,Key::F11,Action::Focus)]{
                if ctx.input_mut(|i|i.consume_key(mods,key)){self.action(action);}
            }
        }
        if self.close.is_none() && !self.new_project && self.editing_manifest.is_none() {
            let dropped=ctx.input(|i|i.raw.dropped_files.clone());
            for file in dropped {if let Some(p)=file.path {
                let result=match p.extension().and_then(|x|x.to_str()) {
                    Some("trs")=>self.load_project(&p),
                    Some("rs")=>self.open_doc(&p).map(|_|()),
                    _=>Err(loc(self.settings.turkish,"Drop .rs or .trs files only","Yalnızca .rs veya .trs dosyalarını bırakın").into()),
                };
                if let Err(e)=result{self.log(e,true);}
            }}
        }
        self.poll_shell(ctx);
        if self.shell.panel==Panel::Workspace && !self.home && !self.docs.is_empty() && self.book.is_none(){self.menu(ctx);}
        if self.shell.panel==Panel::Workspace&&!self.home&&!self.docs.is_empty(){
            if !self.settings.focus&&self.settings.show_console&&self.book.is_none(){self.console(ctx);}
            if self.book.is_none()&&!self.settings.focus&&self.settings.show_explorer{self.sidebar(ctx);}
        }
        self.update_check(false);
        if self.settings.live_check && !self.home && self.book.is_none(){ctx.request_repaint_after(std::time::Duration::from_millis(450));}
        self.center(ctx);self.dialogs(ctx);self.command_palette(ctx);self.tools_windows(ctx);self.suite_windows(ctx);self.avr_windows(ctx);self.lab_window(ctx);if self.suite.program_job.is_none(){self.hardware_window(ctx);}
    }
}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_app_id("Tunix RS Code 3").with_inner_size([1280.0,800.0]).with_min_inner_size([850.0,560.0]),..Default::default()};
    eframe::run_native(&format!("Tunix RS Code {IDE_VERSION}"),options,Box::new(|cc|Ok(Box::new(Ide::new(cc)))))
}

fn show_program_diagnostics(ui:&mut egui::Ui,log:&str,tr:bool){
 let t=|en,translation|loc(tr,en,translation);
 if log.trim().is_empty(){return;}
 ui.group(|ui|{
  ui.strong(t("VDD / Hardware evidence","VDD / Donanım kanıtı"));
  if let Some(v)=programmer::voltage_mismatch(log){
   ui.horizontal_wrapped(|ui|{
    ui.label(format!("{}: {:.3} V",t("Setpoint","Ayar değeri"),v.requested));
    ui.colored_label(egui::Color32::LIGHT_RED,format!("{}: {:.3} V",t("Measured","Ölçülen"),v.measured));
    ui.label(format!("{}: {:+.0} mV",t("Delta","Fark"),1000.0*(v.requested-v.measured)));
   });
   ui.small(if tr{format!("VDD uyuşmazlığı: istenen {:.3} V, programlayıcının ölçtüğü {:.3} V, fark {:+.3} V. Bağlantı/doğrulama başarısı kabul edilmez.",v.requested,v.measured,v.requested-v.measured)}else{v.description()});
  }else if let Some(v)=programmer::measured_vdd(log){
   ui.label(format!("{}: {v:.3} V",t("Last explicit tool-reported VDD","Araç tarafından bildirilen son VDD ölçümü")));
  }else{ui.small(t("No explicit measured VDD in this transcript.","Bu kayıtta açık VDD ölçümü yok."));}
  ui.small(t("Tool-reported evidence, not independent or continuous measurement.","Araç tarafından bildirilen kanıt; bağımsız veya sürekli ölçüm değildir."));
  let findings=programmer::diagnostic_findings(log);
  if findings.is_empty(){ui.small(t("No recognized fault; not proof of success.","Tanınan hata yok; bu başarı kanıtı değildir."));}
  for f in findings{
   ui.separator();ui.colored_label(egui::Color32::LIGHT_RED,localization::message(f.category,tr));
   ui.label(localization::message(&f.detail,tr));ui.label(localization::message(&f.action,tr));
  }
 });
}
