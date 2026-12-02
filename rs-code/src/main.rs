#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Key, Modifiers};
use rfd::FileDialog;
use serde::{Deserialize,Serialize};
use std::{fs,path::{Path,PathBuf},time::Instant};
mod project;
mod highlight;
use project::{Project,Manifest,R,io,IDE_VERSION};

const BLINK:&str=include_str!("../../examples/blink/main.rs");
const ARITH:&str=include_str!("../../examples/arithmetic/main.rs");
const JHD:&str=include_str!("../../examples/calculator_jhd/main.rs");
const PCF:&str=include_str!("../../examples/calculator/main.rs");
const EMPTY:&str="fn main() {\n    loop {\n        // Your code here\n    }\n}\n";
const TEMPLATES:[(&str,&str);5]=[("Empty",EMPTY),("GPIO Blink",BLINK),("Arithmetic",ARITH),("Calculator - JHD I2C",JHD),("Calculator - PCF8574 I2C",PCF)];
const ACCENT:Color32=Color32::from_rgb(40,171,174);
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
enum Theme { Tunix,Dark,Light }
#[derive(Serialize,Deserialize)]
#[serde(default)]
struct Settings { theme:Theme,font_size:f32,recent:Vec<PathBuf>,highlight:bool }
impl Default for Settings {
    fn default()->Self{Self{theme:Theme::Tunix,font_size:15.0,recent:Vec::new(),highlight:true}}
}
struct Doc { id:u64,path:Option<PathBuf>,text:String,saved:String }
impl Doc {
    fn dirty(&self)->bool{self.text!=self.saved || self.path.is_none()&&!self.text.is_empty()}
    fn name(&self)->String{self.path.as_ref().and_then(|p|p.file_name()).map(|x|x.to_string_lossy().into_owned()).unwrap_or_else(||format!("untitled-{}.rs",self.id))}
}
struct Artifact { build:rustpic::Build, name:String, elapsed_ms:u128, output:Option<PathBuf> }
#[derive(Clone,Copy)]
enum Action { NewFile,NewProject,OpenFile,OpenProject,CloseProject,Save,SaveAs,SaveAll,CloseTab,Build,BuildProject,Export,Refresh,ProjectSettings,Find,About }
#[derive(Clone,Copy)]
enum CloseAction { Tab(usize), Exit }
struct Ide {
    settings:Settings, docs:Vec<Doc>, active:usize, next_id:u64,
    project:Option<Project>, files:Vec<PathBuf>, artifact:Option<Artifact>,
    logs:Vec<(String,bool)>, last_status:String,
    new_project:bool, project_name:String, template:usize,
    editing_manifest:Option<Manifest>,
    close:Option<CloseAction>, allow_exit:bool,
    about:bool, search:bool, find:String, replacement:String, show_hex:bool,
    selected_target:String,
}
impl Ide {
    fn new(cc:&eframe::CreationContext<'_>)->Self{
        let mut settings:Settings=cc.storage.and_then(|s|s.get_string("rs-code-settings")).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        settings.font_size=settings.font_size.clamp(10.0,26.0);
        let mut app=Self{settings,docs:Vec::new(),active:0,next_id:1,project:None,files:Vec::new(),artifact:None,
            logs:vec![("Tunix RS Code ready. Native RustPIC compiler loaded.".into(),false)],
            last_status:"Ready".into(),new_project:false,project_name:"my_pic_project".into(),template:1,
            editing_manifest:None,close:None,allow_exit:false,about:false,search:false,find:String::new(),replacement:String::new(),show_hex:false,selected_target:rustpic::TARGET.into()};
        app.apply_theme(&cc.egui_ctx);
        if let Some(arg)=std::env::args_os().nth(1){
            let path=PathBuf::from(arg);
            let result=if path.extension().and_then(|e|e.to_str())==Some("trs"){app.load_project(&path)}else{app.open_doc(&path).map(|_|())};
            if let Err(e)=result{app.log(e,true);}
        }
        app
    }
    fn apply_theme(&self,ctx:&egui::Context){
        let mut v=if self.settings.theme==Theme::Light{egui::Visuals::light()}else{egui::Visuals::dark()};
        if self.settings.theme==Theme::Tunix{
            v.panel_fill=Color32::from_rgb(20,27,38);
            v.window_fill=Color32::from_rgb(24,34,48);
            v.extreme_bg_color=Color32::from_rgb(12,19,29);
            v.selection.bg_fill=Color32::from_rgb(36,94,103);
            v.hyperlink_color=Color32::from_rgb(99,210,215);
        }
        ctx.set_visuals(v);
        let mut style=(*ctx.style()).clone();
        style.text_styles.insert(egui::TextStyle::Monospace,egui::FontId::monospace(self.settings.font_size));
        ctx.set_style(style);
    }
    fn log(&mut self,msg:impl Into<String>,error:bool){
        let msg=msg.into();self.last_status=msg.clone();self.logs.push((msg,error));
        if self.logs.len()>300{self.logs.drain(..100);}
    }
    fn invalidate(&mut self){self.artifact=None;self.show_hex=false;}
    fn add_doc(&mut self,path:Option<PathBuf>,text:String,saved:String)->usize{
        let id=self.next_id;self.next_id+=1;
        self.docs.push(Doc{id,path,text,saved});self.active=self.docs.len()-1;self.active
    }
    fn active_doc(&self)->Option<&Doc>{self.docs.get(self.active)}
    fn read_source(path:&Path)->R<String>{
        if path.extension().and_then(|x|x.to_str())!=Some("rs"){return Err("Select a .rs source file".into());}
        if io(fs::metadata(path))?.len()>1_000_000{return Err("Source exceeds 1 MB editor limit".into());}
        io(fs::read_to_string(path))
    }
    fn open_doc(&mut self,path:&Path)->R<usize>{
        let path=io(path.canonicalize())?;
        if let Some(i)=self.docs.iter().position(|d|d.path.as_ref()==Some(&path)){self.active=i;return Ok(i);}
        let source=Self::read_source(&path)?;
        let i=self.add_doc(Some(path),source.clone(),source);
        self.log(format!("Opened {}",self.docs[i].name()),false);Ok(i)
    }
    fn refresh(&mut self){self.files=self.project.as_ref().map(Project::sources).unwrap_or_default();}
    fn attach_project(&mut self,p:Project)->R<()>{
        let entry=p.entry()?;self.open_doc(&entry)?;
        self.selected_target=p.manifest.target.clone();
        self.settings.recent.retain(|x|x!=&p.path);
        self.settings.recent.insert(0,p.path.clone());self.settings.recent.truncate(10);
        self.log(format!("Project {} v{}",p.manifest.name,p.manifest.version),false);
        self.project=Some(p);self.refresh();self.invalidate();Ok(())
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
        io(fs::write(&path,&self.docs[i].text))?;
        let actual=io(path.canonicalize())?;
        self.docs[i].path=Some(actual.clone());self.docs[i].saved=self.docs[i].text.clone();
        self.log(format!("Saved {}",actual.display()),false);self.refresh();Ok(true)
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
    fn build(&mut self,project_build:bool)->R<()>{
        self.invalidate();
        let (source,name,target,clock,project)=if project_build {
            let p=self.project.clone().ok_or("Open a .trs project first")?;
            let entry=p.entry()?;
            let text=if let Some(d)=self.docs.iter().find(|d|d.path.as_ref()==Some(&entry)){d.text.clone()}else{Self::read_source(&entry)?};
            (text,p.manifest.name.clone(),p.manifest.target.clone(),p.manifest.clock_hz,Some(p))
        }else{
            let d=self.active_doc().ok_or("Open or create a source file first")?;
            (d.text.clone(),Path::new(&d.name()).file_stem().unwrap_or_default().to_string_lossy().into_owned(),self.selected_target.clone(),rustpic::CLOCK_HZ,None)
        };
        self.log(format!("Building {name} | {target} | 4 MHz | RustPIC {}",rustpic::VERSION),false);
        self.log("Compiling current editor buffer (unsaved changes included).".to_string(),false);
        if source.len()>1_000_000{return Err("Source exceeds 1 MB build limit".into());}
        let now=Instant::now();
        let build=rustpic::build(&source,&target,clock)?;
        let elapsed_ms=now.elapsed().as_millis();
        let output=if let Some(p)=project{
            let output=p.output()?;io(fs::write(&output,&build.hex))?;Some(output)
        }else{None};
        self.log(format!("SUCCESS: {} words / {} supported; {} ms; {} HEX bytes",build.words,build.page_limit,elapsed_ms,build.hex.len()),false);
        if let Some(p)=&output{self.log(format!("HEX: {}",p.display()),false);}
        self.artifact=Some(Artifact{build,name,elapsed_ms,output});Ok(())
    }
    fn export(&mut self)->R<()>{
        let a=self.artifact.as_ref().ok_or("Build successfully before exporting HEX")?;
        let Some(mut path)=self.file_dialog().add_filter("Intel HEX",&["hex"]).set_file_name(format!("{}.hex",a.name)).save_file() else{return Ok(());};
        if path.extension().is_none(){path.set_extension("hex");}
        if path.extension().and_then(|e|e.to_str())!=Some("hex"){return Err("Export with .hex extension".into());}
        io(fs::write(&path,&a.build.hex))?;
        if let Some(a)=&mut self.artifact{a.output=Some(path.clone());}
        self.log(format!("Exported {}",path.display()),false);Ok(())
    }
    fn action(&mut self,a:Action){
        let result:R<()>=match a{
            Action::NewFile=>{self.add_doc(None,EMPTY.into(),String::new());self.invalidate();Ok(())}
            Action::NewProject=>{self.new_project=true;Ok(())}
            Action::OpenFile=>{if let Some(p)=self.file_dialog().add_filter("Rust source",&["rs"]).pick_file(){self.open_doc(&p).map(|_|())}else{Ok(())}}
            Action::OpenProject=>{if let Some(p)=self.file_dialog().add_filter("Tunix Rust project",&["trs"]).pick_file(){self.load_project(&p)}else{Ok(())}}
            Action::CloseProject=>{self.project=None;self.refresh();self.invalidate();self.log("Project closed; editor tabs retained",false);Ok(())}
            Action::Save=>self.save_doc(self.active,false).map(|_|()),
            Action::SaveAs=>self.save_doc(self.active,true).map(|_|()),
            Action::SaveAll=>self.save_all().map(|_|()),
            Action::CloseTab=>{self.request_close(self.active);Ok(())}
            Action::Build=>self.build(false),Action::BuildProject=>self.build(true),Action::Export=>self.export(),
            Action::Refresh=>{self.refresh();Ok(())}
            Action::ProjectSettings=>{self.editing_manifest=self.project.as_ref().map(|p|p.manifest.clone());Ok(())}
            Action::Find=>{self.search=!self.search;Ok(())}
            Action::About=>{self.about=true;Ok(())}
        };
        if let Err(e)=result{self.log(format!("ERROR: {e}"),true);}
    }
    fn menu(&mut self,ctx:&egui::Context){
        let mut action=None;let mut theme_changed=false;
        egui::TopBottomPanel::top("menu").show(ctx,|ui|{
            egui::menu::bar(ui,|ui|{
                ui.label(RichText::new("TUNIX").strong().color(ACCENT));
                ui.separator();
                ui.menu_button("File",|ui|{
                    for (label,a) in [("New source    Ctrl+N",Action::NewFile),("Open source    Ctrl+O",Action::OpenFile),("Save    Ctrl+S",Action::Save),("Save as",Action::SaveAs),("Save all",Action::SaveAll),("Close tab",Action::CloseTab)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button("Project",|ui|{
                    for (label,a) in [("New project",Action::NewProject),("Open .trs project",Action::OpenProject),("Close project",Action::CloseProject),("Project settings",Action::ProjectSettings),("Refresh explorer",Action::Refresh)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button("Build",|ui|{
                    for (label,a) in [("Build active file    F7",Action::Build),("Build project    F5",Action::BuildProject),("Export Intel HEX",Action::Export)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
                ui.menu_button("Edit",|ui|{
                    if ui.button("Find / Replace    Ctrl+F").clicked(){action=Some(Action::Find);ui.close_menu();}
                    ui.label("Undo / redo: Ctrl+Z / Ctrl+Y");
                });
                ui.menu_button("View",|ui|{
                    for t in [Theme::Tunix,Theme::Dark,Theme::Light]{
                        theme_changed|=ui.radio_value(&mut self.settings.theme,t,format!("{t:?}")).changed();
                    }
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.font_size,10.0..=26.0).text("Editor font")).changed();
                    ui.checkbox(&mut self.settings.highlight,"Syntax colors");
                    ui.checkbox(&mut self.show_hex,"HEX preview");
                });
                ui.menu_button("Help",|ui|{if ui.button("About RS Code").clicked(){action=Some(Action::About);ui.close_menu();}});
            });
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new("RS CODE").strong().size(20.0));ui.label(format!("v{IDE_VERSION}"));
                ui.separator();
                for (label,a) in [("New project",Action::NewProject),("Open .trs",Action::OpenProject),("Open .rs",Action::OpenFile),("Save",Action::Save)]{
                    if ui.button(label).clicked(){action=Some(a);}
                }
                ui.separator();
                if ui.add(egui::Button::new(RichText::new("Build project  F5").strong()).fill(Color32::from_rgb(23,112,116))).clicked(){action=Some(Action::BuildProject);}
                if ui.button("Build file  F7").clicked(){action=Some(Action::Build);}
                if ui.add_enabled(self.artifact.is_some(),egui::Button::new("Export HEX")).clicked(){action=Some(Action::Export);}
                egui::ComboBox::from_id_salt("target").selected_text("PIC16F887").show_ui(ui,|ui|{
                    ui.selectable_value(&mut self.selected_target,rustpic::TARGET.into(),"PIC16F887 - supported");
                    ui.add_enabled(false,egui::Button::new("PIC16F877A - planned"));
                    ui.add_enabled(false,egui::Button::new("PIC18F4550 - planned"));
                });
                ui.label("XT / 4 MHz");
            });
        });
        if theme_changed{self.apply_theme(ctx);}
        if let Some(a)=action{self.action(a);}
    }
    fn sidebar(&mut self,ctx:&egui::Context){
        let mut open=None;let mut recent=None;let mut action=None;
        egui::SidePanel::left("explorer").resizable(true).default_width(245.0).min_width(180.0).show(ctx,|ui|{
            ui.label(RichText::new("EXPLORER").strong().color(ACCENT));
            ui.separator();
            if let Some(p)=&self.project{
                ui.heading(&p.manifest.name);
                ui.label(format!("v{}  |  .trs schema {}",p.manifest.version,p.manifest.schema_version));
                ui.small(p.root().display().to_string());
                if ui.button("Project settings").clicked(){action=Some(Action::ProjectSettings);}
                if ui.button("Refresh files").clicked(){action=Some(Action::Refresh);}
                ui.separator();
                ui.label(RichText::new("SOURCE FILES").strong());
                egui::ScrollArea::vertical().max_height(280.0).show(ui,|ui|{
                    for path in &self.files{
                        let relative=path.strip_prefix(p.root()).unwrap_or(path).display().to_string();
                        let entry=relative.replace('\\',"/")==p.manifest.entry;
                        if ui.selectable_label(self.active_doc().and_then(|d|d.path.as_ref())==Some(path),format!("{}{}",if entry{"[entry] "}else{"    "},relative)).clicked(){open=Some(path.clone());}
                    }
                });
            }else{
                ui.label("No project open");
                if ui.button("Create project").clicked(){action=Some(Action::NewProject);}
                if ui.button("Open project").clicked(){action=Some(Action::OpenProject);}
            }
            ui.separator();ui.label(RichText::new("TARGET").strong());
            ui.label("Microchip PIC16F887");
            ui.small("8-bit / 35 instructions / 368 B RAM");
            ui.small("8K flash words; compiler page limit 2K");
            ui.small("4 MHz XT; Intel HEX");
            ui.separator();ui.label(RichText::new("RECENT PROJECTS").strong());
            for path in &self.settings.recent{
                if ui.button(path.file_name().unwrap_or_default().to_string_lossy()).on_hover_text(path.display().to_string()).clicked(){recent=Some(path.clone());}
            }
            ui.separator();ui.label(RichText::new("Tunix Engineering").color(ACCENT));ui.small("Native embedded development");
        });
        if let Some(p)=open{if let Err(e)=self.open_doc(&p){self.log(e,true);}}
        if let Some(p)=recent{if let Err(e)=self.load_project(&p){self.log(e,true);}}
        if let Some(a)=action{self.action(a);}
    }
    fn console(&mut self,ctx:&egui::Context){
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label("RS Code");ui.separator();ui.label("PIC16F887 / 4 MHz");
                if let Some(d)=self.active_doc(){ui.separator();ui.label(format!("{} lines | {} bytes{}",d.text.lines().count().max(1),d.text.len(),if d.dirty(){" | unsaved"}else{""}));}
                ui.separator();ui.label(&self.last_status);
            });
        });
        egui::TopBottomPanel::bottom("console").resizable(true).default_height(175.0).min_height(90.0).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new("BUILD OUTPUT").strong().color(ACCENT));
                if ui.small_button("Clear").clicked(){self.logs.clear();}
                if ui.small_button("Copy").clicked(){ctx.copy_text(self.logs.iter().map(|x|x.0.as_str()).collect::<Vec<_>>().join("\n"));}
                if let Some(a)=&self.artifact{
                    ui.separator();ui.label(format!("{} | {} words | {} ms",a.name,a.build.words,a.elapsed_ms));
                    ui.checkbox(&mut self.show_hex,"HEX preview");
                }
            });
            if let Some(a)=&self.artifact{
                ui.add(egui::ProgressBar::new(a.build.words as f32/a.build.page_limit as f32).text(format!("Program page: {} / {} words",a.build.words,a.build.page_limit)));
            }
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|{
                for (line,error) in &self.logs{
                    let text=RichText::new(line).monospace().size(12.0);
                    ui.label(if *error{text.color(if self.settings.theme==Theme::Light{Color32::DARK_RED}else{Color32::LIGHT_RED})}else{text});
                }
            });
        });
    }
    fn center(&mut self,ctx:&egui::Context){
        let mut action=None;let mut close=None;let mut edited=false;
        egui::CentralPanel::default().show(ctx,|ui|{
            if self.docs.is_empty(){
                ui.vertical_centered(|ui|{
                    ui.add_space(55.0);
                    ui.label(RichText::new("T U N I X").size(28.0).color(ACCENT).strong());
                    ui.label(RichText::new("RS Code").size(52.0).strong());
                    ui.label(format!("Embedded RustPIC IDE  |  v{IDE_VERSION}"));
                    ui.add_space(18.0);
                    ui.label("Write Rust-subset firmware. Build native PIC instructions. Export Intel HEX.");
                    ui.add_space(14.0);
                    if ui.button("Create .trs project").clicked(){action=Some(Action::NewProject);}
                    if ui.button("Open existing project").clicked(){action=Some(Action::OpenProject);}
                    if ui.button("Open Rust source").clicked(){action=Some(Action::OpenFile);}
                    if ui.button("New source file").clicked(){action=Some(Action::NewFile);}
                    ui.add_space(15.0);ui.small("Powered by Tunix / RustPIC  |  Experimental compiler subset");
                });return;
            }
            egui::ScrollArea::horizontal().id_salt("tabs").show(ui,|ui|{
                ui.horizontal(|ui|{
                    for (i,d) in self.docs.iter().enumerate(){
                        if ui.selectable_label(self.active==i,format!("{}{}",d.name(),if d.dirty(){" *"}else{""})).clicked(){self.active=i;}
                        if ui.small_button("x").on_hover_text("Close tab").clicked(){close=Some(i);}
                        ui.separator();
                    }
                    if ui.button("+").clicked(){action=Some(Action::NewFile);}
                });
            });
            ui.separator();
            if self.search{
                ui.horizontal(|ui|{
                    ui.label("Find");ui.text_edit_singleline(&mut self.find);
                    let count=if self.find.is_empty(){0}else{self.docs[self.active].text.matches(&self.find).count()};
                    ui.label(format!("{count} matches"));ui.label("Replace");ui.text_edit_singleline(&mut self.replacement);
                    if ui.add_enabled(count>0,egui::Button::new("Replace all")).clicked(){
                        self.docs[self.active].text=self.docs[self.active].text.replace(&self.find,&self.replacement);edited=true;
                    }
                    if ui.small_button("x").clicked(){self.search=false;}
                });
            }
            if self.show_hex {
                if let Some(a)=&self.artifact{
                    ui.horizontal(|ui|{ui.label(RichText::new("Intel HEX / read-only").strong());if ui.button("Copy HEX").clicked(){ctx.copy_text(a.build.hex.clone());}});
                    egui::ScrollArea::vertical().show(ui,|ui|{ui.monospace(&a.build.hex);});return;
                }
            }
            let size=self.settings.font_size;
            let dark=self.settings.theme!=Theme::Light;
            let syntax=self.settings.highlight;
            let d=&mut self.docs[self.active];
            ui.small(d.path.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"Unsaved source".into()));
            let normal=ui.visuals().text_color();
            let width=(ui.available_width()-52.0).max(160.0);
            let height=ui.available_height().max(100.0);
            egui::ScrollArea::both().id_salt(("editor_scroll",d.id)).auto_shrink([false,false]).show(ui,|ui|{
                ui.horizontal_top(|ui|{
                    let numbers=(1..=d.text.split('\n').count()).map(|n|format!("{n:>4}")).collect::<Vec<_>>().join("\n");
                    ui.label(RichText::new(numbers).monospace().size(size).weak());
                    let mut layouter=|ui:&egui::Ui,buf:&dyn egui::TextBuffer,_wrap:f32|{
                        let mut job=if syntax{highlight::highlight(buf.as_str(),size,dark,normal)}else{egui::text::LayoutJob::simple(buf.as_str().to_owned(),egui::FontId::monospace(size),normal,f32::INFINITY)};
                        job.wrap.max_width=f32::INFINITY;
                        ui.fonts(|f|f.layout_job(job))
                    };
                    let edit=egui::TextEdit::multiline(&mut d.text).id(egui::Id::new(("source",d.id))).code_editor().desired_width(width).desired_rows((height/(size+3.0)).ceil() as usize).layouter(&mut layouter);
                    if ui.add(edit).changed(){edited=true;}
                });
            });
        });
        if edited{self.invalidate();}
        if let Some(i)=close{self.request_close(i);}
        if let Some(a)=action{self.action(a);}
    }
    fn dialogs(&mut self,ctx:&egui::Context){
        if self.new_project{
            let mut open=true;let mut create=false;
            egui::Window::new("New Tunix Rust project").open(&mut open).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label("Project name (ASCII letters, numbers, - or _)");
                ui.text_edit_singleline(&mut self.project_name);
                egui::ComboBox::from_id_salt("template").selected_text(TEMPLATES[self.template].0).show_ui(ui,|ui|{for (i,(name,_)) in TEMPLATES.iter().enumerate(){ui.selectable_value(&mut self.template,i,*name);}});
                ui.label("Target: PIC16F887 / XT 4 MHz");ui.label("Version: 0.1.0 | manifest schema: 1");
                ui.label("A new project folder will be created in the selected location.");
                create=ui.add_enabled(project::valid_name(&self.project_name),egui::Button::new("Choose folder and create")).clicked();
            });
            if !open{self.new_project=false;}
            if create{if let Some(parent)=FileDialog::new().pick_folder(){
                let result=Project::create(&parent,&self.project_name,TEMPLATES[self.template].1).and_then(|p|self.attach_project(p));
                match result{Ok(())=>self.new_project=false,Err(e)=>self.log(e,true)}
            }}
        }
        if let Some(mut m)=self.editing_manifest.take(){
            let mut open=true;let mut save=false;
            egui::Window::new("Project settings").open(&mut open).collapsible(false).show(ctx,|ui|{
                ui.label(format!("{} | .trs schema {}",m.name,m.schema_version));
                ui.label("Project version (MAJOR.MINOR.PATCH)");ui.text_edit_singleline(&mut m.version);
                ui.label("Entry source (relative .rs path)");ui.text_edit_singleline(&mut m.entry);
                ui.label("Output (relative .hex path)");ui.text_edit_singleline(&mut m.output);
                ui.label("Target: PIC16F887 / XT 4 MHz");
                if let Err(e)=m.validate(){ui.label(RichText::new(e).color(Color32::LIGHT_RED));}
                save=ui.add_enabled(m.validate().is_ok(),egui::Button::new("Save project settings")).clicked();
            });
            if save{
                if let Some(mut p)=self.project.clone(){p.manifest=m.clone();match p.save(){Ok(())=>{self.project=Some(p);self.invalidate();self.log("Project settings saved",false);open=false;},Err(e)=>self.log(e,true)}}
            }
            if open{self.editing_manifest=Some(m);}
        }
        if let Some(action)=self.close{
            let mut choice=0;
            egui::Window::new("Unsaved changes").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER,[0.0,0.0]).show(ctx,|ui|{
                ui.label("Save your changes before closing?");
                ui.horizontal(|ui|{if ui.button("Save").clicked(){choice=1;}if ui.button("Discard").clicked(){choice=2;}if ui.button("Cancel").clicked(){choice=3;}});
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
            egui::Window::new("About RS Code").open(&mut self.about).collapsible(false).show(ctx,|ui|{
                ui.label(RichText::new("TUNIX / RS CODE").color(ACCENT).size(24.0).strong());
                ui.label(format!("IDE {IDE_VERSION} | RustPIC {}",rustpic::VERSION));
                ui.label("Native PIC16 code generation without C or external compiler processes.");
                ui.label("Experimental Rust subset, not rustc. PIC16F887 only, 4 MHz, first 2048 program words.");
                ui.hyperlink_to("RustPIC repository","https://github.com/TunahanDso/pic_rust");
            });
        }
    }
}
impl eframe::App for Ide{
    fn save(&mut self,storage:&mut dyn eframe::Storage){
        if let Ok(s)=serde_json::to_string(&self.settings){storage.set_string("rs-code-settings",s);}
    }
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if ctx.input(|i|i.viewport().close_requested()) && !self.allow_exit && self.docs.iter().any(Doc::dirty){
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.close=Some(CloseAction::Exit);
        }
        if self.close.is_none()&&!self.new_project&&self.editing_manifest.is_none(){
            for (mods,key,action) in [(Modifiers::COMMAND,Key::N,Action::NewFile),(Modifiers::COMMAND,Key::O,Action::OpenFile),(Modifiers::COMMAND,Key::S,Action::Save),(Modifiers::COMMAND,Key::F,Action::Find),(Modifiers::NONE,Key::F7,Action::Build),(Modifiers::NONE,Key::F5,Action::BuildProject)]{
                if ctx.input_mut(|i|i.consume_key(mods,key)){self.action(action);}
            }
        }
        self.menu(ctx);self.console(ctx);self.sidebar(ctx);self.center(ctx);self.dialogs(ctx);
    }
}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1280.0,800.0]).with_min_inner_size([850.0,560.0]),..Default::default()};
    eframe::run_native("Tunix RS Code v0.1",options,Box::new(|cc|Ok(Box::new(Ide::new(cc)))))
}
