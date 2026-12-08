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
mod workspace_ui;
mod dialogs_ui;
mod tools_ui;
mod suite_ui;
mod settings_ui;
mod app_runtime;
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
struct Settings { output_height:f32,theme:Theme,font_size:f32,recent:Vec<PathBuf>,highlight:bool,turkish:bool,focus:bool,live_check:bool,completion:bool,extensions:Vec<Extension>,disabled_extensions:Vec<String>,show_explorer:bool,show_console:bool,preview_updates:bool,program_history:Vec<memory_tools::History>,ui_font_size:f32 }
impl Default for Settings {
    fn default()->Self{Self{output_height:140.,theme:Theme::Tunix,font_size:15.0,recent:Vec::new(),highlight:true,turkish:true,focus:false,live_check:true,completion:true,extensions:Vec::new(),disabled_extensions:Vec::new(),show_explorer:true,show_console:true,preview_updates:true,program_history:Vec::new(),ui_font_size:14.0}}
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

#[derive(Clone)]
enum SourceRef { File(PathBuf), Buffer(u64) }

#[derive(Clone)]
struct SourceLocation { source: SourceRef, line: usize, column: usize }

fn build_location(parts: &[(SourceRef, usize)], message: &str) -> Option<SourceLocation> {
    let (mut line, column) = intelligence::diagnostic_location(message)?;
    for (source, lines) in parts {
        if line <= *lines {
            return Some(SourceLocation { source: source.clone(), line, column });
        }
        line -= lines;
    }
    None
}

struct Ide {
    recovery:Option<recovery::Recovery>, recovery_choices:Vec<PathBuf>,
    pages:Vec<learn::Lesson>, page_errors:Vec<String>, lab:lab::Lab, start:start_center::Start,
    settings:Settings, docs:Vec<Doc>, active:usize, next_id:u64,
    project:Option<Project>, files:Vec<PathBuf>, artifact:Option<Artifact>,
    build_error_location:Option<SourceLocation>, logs:Vec<(String,bool,Option<SourceLocation>)>, last_status:String,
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
        let mut settings:Settings=stored.and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        settings.ui_font_size=settings.ui_font_size.clamp(12.0,22.0);
        settings.font_size=settings.font_size.clamp(10.0,26.0);
        settings.extensions.retain(|e|e.id!="tunix-core"&&e.validate().is_ok());
        let turkish=settings.turkish;
        let (pages,page_errors)=learn::load();
        let (recovery,recovery_error)=match recovery::Recovery::open(){Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e.to_string()))};
        let recovery_choices=recovery.as_ref().map(|r|r.available()).unwrap_or_default();
        let mut app=Self{recovery,recovery_choices,pages,page_errors,lab:Default::default(),start:Default::default(),settings,docs:Vec::new(),active:0,next_id:1,project:None,files:Vec::new(),artifact:None,
            build_error_location:None,logs:vec![(loc(turkish,"Tunix RS Code ready. Native RustPIC compiler loaded.","Tunix RS Code hazır. Yerleşik RustPIC derleyicisi yüklendi.").into(),false,None)],
            last_status:loc(turkish,"Ready","Hazır").into(),new_project:false,project_name:"my_pic_project".into(),template:1,new_target:rustpic::TARGET.into(),new_project_parent:None,new_project_error:None,
            editing_manifest:None,close:None,allow_exit:false,about:false,search:false,find:String::new(),replacement:String::new(),show_hex:false,show_listing:false,selected_target:rustpic::TARGET.into(),suite:Suite::default(),hardware:hardware::View::default(),shell:Shell::default(),outline:Vec::new(),jump_line:None,jump_col:1,go_to:None,register_query:String::new(),fix_notice:String::new(),pending_fix:None,extensions_open:false,devices_open:false,device_query:String::new(),check:None,check_key:None,last_edit:Instant::now(),caret:0,complete:false,book:None,lesson:0,lesson_query:String::new(),home:true,palette:false,command_query:String::new()};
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
        let msg=msg.into();self.last_status=msg.clone();self.logs.push((msg,error,None));
        if self.logs.len()>300{self.logs.drain(..100);}
    }
    fn invalidate(&mut self){self.build_error_location=None;self.suite.uart_studio=Default::default();self.suite.wiring_guide.reset_confirmations();self.suite.program_runtime=false;self.suite.program_report=None;self.lab.erase_confirm=false;self.shell.avr_content=None;self.shell.avr_hex=None;self.shell.avr_stale=true;self.shell.upload_confirm=false;self.suite.running=false;self.suite.machine=None;self.suite.confirm_program=false;self.suite.experimental_id=false;self.artifact=None;self.show_hex=false;self.show_listing=false;self.check=None;self.check_key=None;self.outline.clear();self.fix_notice.clear();self.pending_fix=None;self.jump_line=None;self.last_edit=Instant::now();}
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
    fn reveal_source(&mut self, location: SourceLocation)->R<()> {
        let index=match location.source {
            SourceRef::File(path)=>self.open_doc(&path)?,
            SourceRef::Buffer(id)=>self.docs.iter().position(|d| d.id==id)
                .ok_or_else(||loc(self.settings.turkish,"Source tab was closed","Kaynak sekmesi kapatıldı").to_string())?,
        };
        self.active=index;
        self.shell.panel=Panel::Workspace;
        self.home=false;
        self.book=None;
        self.show_hex=false;
        self.show_listing=false;
        self.jump_line=Some(location.line);
        self.jump_col=location.column;
        Ok(())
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
        let mut origins=Vec::new();
        let (source,name,target,clock,project)=if project_build {
            let p=self.project.clone().ok_or("Open a .trs project first")?;
            let mut parts=Vec::new();
            let mut total=0usize;
            for file in p.compilation_files()?{
                let text=if let Some(d)=self.docs.iter().find(|d|d.path.as_ref()==Some(&file)){d.text.clone()}else{Self::read_source(&file)?};
                total+=text.len();if total>1_000_000{return Err("Combined source exceeds 1 MB".into());}
                origins.push((SourceRef::File(file),text.split('\n').count()));
                parts.push(text);
            }
            let text=parts.join("\n");
            (text,p.manifest.name.clone(),p.manifest.target.clone(),p.manifest.clock_hz,Some(p))
        }else{
            let d=self.active_doc().ok_or("Open or create a source file first")?;
            origins.push((d.path.clone().map(SourceRef::File).unwrap_or(SourceRef::Buffer(d.id)),d.text.split('\n').count()));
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
        let build=match rustpic::build(&source,&target,clock) {
            Ok(build)=>build,
            Err(error)=>{
                self.build_error_location=build_location(&origins,&error);
                self.settings.show_console=true;
                return Err(error);
            }
        };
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
        if let Err(e)=result{
            self.log(format!("{}: {e}",loc(tr,"ERROR","HATA")),true);
            if matches!(a,Action::Build|Action::BuildProject){
                self.logs.last_mut().unwrap().2=self.build_error_location.take();
            }
        }
    }
}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_app_id("Tunix RS Code 3").with_inner_size([1080.,680.]).with_min_inner_size([540.,360.]).with_maximized(true),..Default::default()};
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

#[cfg(test)]
mod workspace_navigation_tests {
    use super::*;
    #[test]
    fn joined_source_diagnostics_resolve_after_blank_and_trailing_lines() {
        let parts=[(SourceRef::Buffer(1), "fn first() {}\n".split('\n').count()),
                   (SourceRef::Buffer(2), "// ç\r\nbad".split('\n').count())];
        let loc=build_location(&parts,"[line 4, col 2] error").unwrap();
        assert!(matches!(loc.source,SourceRef::Buffer(2)));
        assert_eq!((loc.line,loc.column),(2,2));
        assert!(build_location(&parts,"[line 5, col 1] unknown").is_none());
        assert!(build_location(&parts,"No source position").is_none());
    }
}

#[cfg(test)]
mod viewport_tests;
