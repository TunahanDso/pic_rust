#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Key, Modifiers};
use rfd::FileDialog;
use serde::{Deserialize,Serialize};
use std::{fs,path::{Path,PathBuf},time::Instant};
mod project;
mod highlight;
mod learn;
mod intelligence;
mod suite;
use rustpic::simulator::Machine;
use intelligence::{Extension,Check};
use learn::{Book, LESSONS};
use project::{Project,Manifest,R,io,IDE_VERSION};

const BLINK:&str=include_str!("../../examples/blink/main.rs");
const ARITH:&str=include_str!("../../examples/arithmetic/main.rs");
const JHD:&str=include_str!("../../examples/calculator_jhd/main.rs");
const PCF:&str=include_str!("../../examples/calculator/main.rs");
const EMPTY:&str="fn main() {\n    loop {\n        // Your code here\n    }\n}\n";
const TEMPLATES:[(&str,&str);5]=[("Empty",EMPTY),("GPIO Blink",BLINK),("Arithmetic",ARITH),("Calculator - JHD I2C",JHD),("Calculator - PCF8574 I2C",PCF)];
fn template_name(i:usize,tr:bool)->&'static str{
    if tr{["Boş proje","GPIO LED yakıp söndürme","Aritmetik","Hesap makinesi - JHD I2C","Hesap makinesi - PCF8574 I2C"][i]}else{TEMPLATES[i].0}
}
const ACCENT:Color32=Color32::from_rgb(74,169,224);
fn loc<'a>(turkish:bool,en:&'a str,tr:&'a str)->&'a str { if turkish {tr}else{en} }
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
enum Theme { Tunix,Dark,Light }
#[derive(Serialize,Deserialize)]
#[serde(default)]
struct Settings { theme:Theme,font_size:f32,recent:Vec<PathBuf>,highlight:bool,turkish:bool,focus:bool,live_check:bool,completion:bool,extensions:Vec<Extension>,disabled_extensions:Vec<String> }
impl Default for Settings {
    fn default()->Self{Self{theme:Theme::Tunix,font_size:15.0,recent:Vec::new(),highlight:true,turkish:true,focus:false,live_check:true,completion:true,extensions:Vec::new(),disabled_extensions:Vec::new()}}
}
struct Doc { id:u64,path:Option<PathBuf>,text:String,saved:String }
impl Doc {
    fn dirty(&self)->bool{self.text!=self.saved || self.path.is_none()&&!self.text.is_empty()}
    fn name(&self)->String{self.path.as_ref().and_then(|p|p.file_name()).map(|x|x.to_string_lossy().into_owned()).unwrap_or_else(||format!("untitled-{}.rs",self.id))}
}
struct Artifact { build:rustpic::Build, name:String, elapsed_ms:u128, output:Option<PathBuf> }
#[derive(Clone,Copy)]
enum Action { NewFile,NewProject,OpenFile,OpenProject,CloseProject,Save,SaveAs,SaveAll,CloseTab,Build,BuildProject,Export,Refresh,ProjectSettings,Find,About,Guide,Course,Home,Focus,ToggleLanguage,OpenOutput,Extensions,Devices,Check,Format,Debug,Programmer,Market,Assistant }
#[derive(Clone,Copy)]
enum CloseAction { Tab(usize), Exit }
struct Suite {
 debug:bool,machine:Option<Machine>,running:bool,breakpoint:String,ram_bank:usize,input:u8,sim_message:String,
 programmer:bool,ipe_path:String,tool:String,confirm_program:bool,program_log:String,program_job:Option<suite::Job>,
 market:bool,market_query:String,assistant:bool,model:String,prompt:String,answer:String,include_source:bool,ai_job:Option<suite::Job>,
}
impl Default for Suite{fn default()->Self{Self{debug:false,machine:None,running:false,breakpoint:"0000".into(),ram_bank:0,input:0,sim_message:String::new(),programmer:false,ipe_path:String::new(),tool:"PK4".into(),confirm_program:false,program_log:String::new(),program_job:None,market:false,market_query:String::new(),assistant:false,model:"qwen2.5-coder:3b".into(),prompt:String::new(),answer:String::new(),include_source:false,ai_job:None}}}
struct Ide {
    settings:Settings, docs:Vec<Doc>, active:usize, next_id:u64,
    project:Option<Project>, files:Vec<PathBuf>, artifact:Option<Artifact>,
    logs:Vec<(String,bool)>, last_status:String,
    new_project:bool, project_name:String, template:usize, new_target:String,
    editing_manifest:Option<Manifest>,
    close:Option<CloseAction>, allow_exit:bool,
    about:bool, search:bool, find:String, replacement:String, show_hex:bool,show_listing:bool,
    selected_target:String,
    suite:Suite,
    outline:Vec<(String,usize)>, jump_line:Option<usize>, pending_fix:Option<(u64,String,String,String)>,extensions_open:bool, devices_open:bool, device_query:String, check:Option<Check>, check_key:Option<(u64,String,String)>, last_edit:Instant, caret:usize, complete:bool,
    book:Option<Book>, lesson:usize, lesson_query:String, home:bool, palette:bool, command_query:String,
}
impl Ide {
    fn new(cc:&eframe::CreationContext<'_>)->Self{
        let mut settings:Settings=cc.storage.and_then(|s|s.get_string("rs-code-settings")).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        settings.font_size=settings.font_size.clamp(10.0,26.0);
        settings.extensions.retain(|e|e.id!="tunix-core"&&e.validate().is_ok());
        let turkish=settings.turkish;
        let mut app=Self{settings,docs:Vec::new(),active:0,next_id:1,project:None,files:Vec::new(),artifact:None,
            logs:vec![(loc(turkish,"Tunix RS Code ready. Native RustPIC compiler loaded.","Tunix RS Code hazır. Yerleşik RustPIC derleyicisi yüklendi.").into(),false)],
            last_status:loc(turkish,"Ready","Hazır").into(),new_project:false,project_name:"my_pic_project".into(),template:1,new_target:rustpic::TARGET.into(),
            editing_manifest:None,close:None,allow_exit:false,about:false,search:false,find:String::new(),replacement:String::new(),show_hex:false,show_listing:false,selected_target:rustpic::TARGET.into(),suite:Suite::default(),outline:Vec::new(),jump_line:None,pending_fix:None,extensions_open:false,devices_open:false,device_query:String::new(),check:None,check_key:None,last_edit:Instant::now(),caret:0,complete:false,book:None,lesson:0,lesson_query:String::new(),home:true,palette:false,command_query:String::new()};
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
        if self.settings.theme==Theme::Tunix {
            v.panel_fill=Color32::from_rgb(19,24,34);
            v.window_fill=Color32::from_rgb(27,34,47);
            v.extreme_bg_color=Color32::from_rgb(13,18,28);
            v.widgets.inactive.bg_fill=Color32::from_rgb(31,41,56);
            v.widgets.inactive.weak_bg_fill=Color32::from_rgb(31,41,56);
            v.widgets.hovered.bg_fill=Color32::from_rgb(45,61,81);
            v.widgets.hovered.weak_bg_fill=Color32::from_rgb(45,61,81);
            v.selection.bg_fill=Color32::from_rgb(32,81,118);
        }
        for w in [&mut v.widgets.noninteractive,&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active,&mut v.widgets.open] {
            w.corner_radius=egui::CornerRadius::same(6);
        }
        v.window_corner_radius=egui::CornerRadius::same(12);
        ctx.set_visuals(v);
        let mut style=(*ctx.style()).clone();
        style.spacing.item_spacing=egui::vec2(9.0,7.0);
        style.spacing.button_padding=egui::vec2(12.0,6.0);
        style.spacing.interact_size.y=30.0;
        style.text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Button,egui::FontId::proportional(14.0));
        style.text_styles.insert(egui::TextStyle::Heading,egui::FontId::proportional(22.0));
        style.text_styles.insert(egui::TextStyle::Monospace,egui::FontId::monospace(self.settings.font_size));
        ctx.set_style(style);
    }
    fn log(&mut self,msg:impl Into<String>,error:bool){
        let msg=msg.into();self.last_status=msg.clone();self.logs.push((msg,error));
        if self.logs.len()>300{self.logs.drain(..100);}
    }
    fn invalidate(&mut self){self.suite.running=false;self.suite.machine=None;self.suite.confirm_program=false;self.artifact=None;self.show_hex=false;self.show_listing=false;self.check=None;self.check_key=None;self.outline.clear();self.last_edit=Instant::now();}
    fn add_doc(&mut self,path:Option<PathBuf>,text:String,saved:String)->usize{
        let id=self.next_id;self.next_id+=1;
        self.home=false;self.book=None;self.caret=0;self.complete=false;self.docs.push(Doc{id,path,text,saved});self.active=self.docs.len()-1;self.active
    }
    fn active_doc(&self)->Option<&Doc>{self.docs.get(self.active)}
    fn read_source(path:&Path)->R<String>{
        if path.extension().and_then(|x|x.to_str())!=Some("rs"){return Err("Select a .rs source file".into());}
        if io(fs::metadata(path))?.len()>1_000_000{return Err("Source exceeds 1 MB editor limit".into());}
        io(fs::read_to_string(path))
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
    fn build(&mut self,project_build:bool)->R<()>{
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
        let now=Instant::now();
        let build=rustpic::build(&source,&target,clock)?;
        let elapsed_ms=now.elapsed().as_millis();
        let output=if let Some(p)=project{
            let output=p.output()?;io(fs::write(&output,&build.hex))?;Some(output)
        }else{None};
        self.log(format!("{}: {} / {} {} | {} ms | {} HEX B",loc(self.settings.turkish,"SUCCESS","BAŞARILI"),build.words,build.page_limit,loc(self.settings.turkish,"words","sözcük"),elapsed_ms,build.hex.len()),false);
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
        self.log(format!("{}: {}",loc(self.settings.turkish,"Exported","Dışa aktarıldı"),path.display()),false);Ok(())
    }
    fn show_book(&mut self,book:Book){
        self.book=Some(book); self.home=false; self.lesson_query.clear();
        self.lesson=LESSONS.iter().position(|l|l.book==book).unwrap_or(0);
    }
    fn open_output(&self)->R<()>{
        let p=self.artifact.as_ref().and_then(|a|a.output.as_ref()).ok_or("Export HEX first")?;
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
        self.outline=rustpic::symbols(&key.2);self.check=Some(intelligence::check(&key.2,&key.1));self.check_key=Some(key);
    }
    fn action(&mut self,a:Action){
        let tr=self.settings.turkish;
        let result:R<()>=match a{
            Action::NewFile=>{self.add_doc(None,EMPTY.into(),String::new());self.invalidate();Ok(())}
            Action::NewProject=>{self.new_target=self.selected_target.clone();self.new_project=true;Ok(())}
            Action::OpenFile=>{if let Some(p)=self.file_dialog().add_filter("Rust source",&["rs"]).pick_file(){self.open_doc(&p).map(|_|())}else{Ok(())}}
            Action::OpenProject=>{if let Some(p)=self.file_dialog().add_filter("Tunix Rust project",&["trs"]).pick_file(){self.load_project(&p)}else{Ok(())}}
            Action::CloseProject=>{self.project=None;self.refresh();self.invalidate();self.log(loc(tr,"Project closed; editor tabs retained","Proje kapatıldı; editör sekmeleri korundu"),false);Ok(())}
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
            Action::Home=>{self.home=true;self.book=None;Ok(())}
            Action::Focus=>{self.settings.focus=!self.settings.focus;Ok(())}
            Action::ToggleLanguage=>{self.settings.turkish=!self.settings.turkish;Ok(())}
            Action::OpenOutput=>self.open_output(),
            Action::Extensions=>{self.extensions_open=true;Ok(())}
            Action::Devices=>{self.devices_open=true;Ok(())}
            Action::Debug=>{self.suite.debug=true;Ok(())}
            Action::Programmer=>{self.suite.programmer=true;Ok(())}
            Action::Market=>{self.suite.market=true;Ok(())}
            Action::Assistant=>{self.suite.assistant=true;Ok(())}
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
                ui.label(RichText::new("TUNIX").strong().color(ACCENT));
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
                    ui.label(t("Undo / redo: Ctrl+Z / Ctrl+Y","Geri al / ileri al: Ctrl+Z / Ctrl+Y"));
                });
                ui.menu_button(t("View","Görünüm"),|ui|{
                    ui.checkbox(&mut self.settings.live_check,t("Live compiler check","Canlı derleyici kontrolü"));
                    ui.checkbox(&mut self.settings.completion,t("Code completion","Kod tamamlama"));
                    for t in [Theme::Tunix,Theme::Dark,Theme::Light]{
                        theme_changed|=ui.radio_value(&mut self.settings.theme,t,match t {Theme::Tunix=>"Tunix",Theme::Dark=>loc(tr,"Dark","Koyu"),Theme::Light=>loc(tr,"Light","Açık")}).changed();
                    }
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.font_size,10.0..=26.0).text(t("Editor font","Editör yazı boyutu"))).changed();
                    ui.checkbox(&mut self.settings.highlight,t("Syntax colors","Sözdizimi renkleri"));
                    ui.checkbox(&mut self.show_hex,t("HEX preview","HEX önizleme"));
                    ui.checkbox(&mut self.show_listing,t("Instruction listing","Komut listesi"));
                    ui.separator();
                    ui.radio_value(&mut self.settings.turkish,true,"Türkçe");
                    ui.radio_value(&mut self.settings.turkish,false,"English");
                    ui.checkbox(&mut self.settings.focus,t("Focus mode  F11","Odak modu  F11"));
                });
                ui.menu_button(t("Tools","Araçlar"),|ui|{
                    for (label,a) in [(t("RS Debugger / Simulator","RS Debugger / Simülatör"),Action::Debug),(t("RS Programmer","RS Programlayıcı"),Action::Programmer),(t("RS Marketplace","RS Paket kataloğu"),Action::Market),(t("RS Intelligence","RS Intelligence"),Action::Assistant),(t("Device catalog","PIC cihaz kataloğu"),Action::Devices),(t("Extensions","Eklentiler"),Action::Extensions),(t("Check source","Kaynağı denetle"),Action::Check)]{if ui.button(label).clicked(){action=Some(a);ui.close_menu();}}
                });
                ui.menu_button(t("Help","Yardım"),|ui|{
                    for (label,a) in [(t("User guide","Kullanım kılavuzu"),Action::Guide),(t("PIC programming course","PIC programlama eğitimi"),Action::Course),(t("About RS Code","RS Code hakkında"),Action::About)]{
                        if ui.button(label).clicked(){action=Some(a);ui.close_menu();}
                    }
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new("RS CODE").strong().size(20.0).color(ACCENT));ui.label(RichText::new(format!("v{IDE_VERSION}")).small().weak());
                ui.separator();
                for (label,a) in [(t("New project","Yeni proje"),Action::NewProject),(t("Open .trs","TRS aç"),Action::OpenProject),(t("Open .rs","Rust aç"),Action::OpenFile),(t("Save","Kaydet"),Action::Save)]{
                    if ui.button(label).clicked(){action=Some(a);}
                }
                ui.separator();
                if ui.add(egui::Button::new(RichText::new(t("Build project  F5","Projeyi derle  F5")).strong()).fill(Color32::from_rgb(23,112,116))).clicked(){action=Some(Action::BuildProject);}
                if ui.button(t("Build file  F7","Dosyayı derle  F7")).clicked(){action=Some(Action::Build);}
                if ui.add_enabled(self.artifact.is_some(),egui::Button::new(t("Export HEX","HEX dışa aktar"))).clicked(){action=Some(Action::Export);}
                let previous=self.selected_target.clone();
                egui::ComboBox::from_id_salt("target").selected_text(self.selected_target.to_uppercase()).show_ui(ui,|ui|{
                    for d in rustpic::DEVICES{ui.selectable_value(&mut self.selected_target,d.id.into(),d.id.to_uppercase());}
                });
                if previous!=self.selected_target{
                    if let Some(mut p)=self.project.clone(){p.manifest.target=self.selected_target.clone();match p.save(){Ok(())=>self.project=Some(p),Err(e)=>{self.selected_target=previous;self.log(e,true);}}}
                    self.invalidate();
                }
                ui.label("XT / 4 MHz");
                if ui.button(t("Commands","Komutlar")).on_hover_text("Ctrl+Shift+P").clicked(){self.palette=true;self.command_query.clear();}
                if ui.button(if tr{"EN"}else{"TR"}).clicked(){action=Some(Action::ToggleLanguage);}
            });
        });
        if theme_changed{self.apply_theme(ctx);}
        if let Some(a)=action{self.action(a);}
    }
    fn sidebar(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut open=None;let mut recent=None;let mut action=None;
        egui::SidePanel::left("explorer").resizable(true).default_width(245.0).min_width(180.0).show(ctx,|ui|{
            ui.horizontal(|ui|{
                if ui.selectable_label(self.home,t("Home","Başlangıç")).clicked(){action=Some(Action::Home);}
                if ui.selectable_label(self.book.is_none()&&!self.home,t("Code","Kod")).clicked(){self.book=None;self.home=false;}
                if ui.selectable_label(self.book.is_some(),t("Learn","Öğren")).clicked(){action=Some(Action::Guide);}
            });
            ui.label(RichText::new(t("EXPLORER","GEZGİN")).strong().color(ACCENT));
            ui.separator();
            if let Some(p)=&self.project{
                ui.heading(&p.manifest.name);
                ui.label(format!("v{}  |  .trs {} {}",p.manifest.version,t("schema","şema"),p.manifest.schema_version));
                ui.small(p.root().display().to_string());
                if ui.button(t("Project settings","Proje ayarları")).clicked(){action=Some(Action::ProjectSettings);}
                if ui.button(t("Refresh files","Dosyaları yenile")).clicked(){action=Some(Action::Refresh);}
                ui.separator();
                ui.label(RichText::new(t("SOURCE FILES","KAYNAKLAR")).strong());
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
            ui.separator();ui.label(RichText::new(t("TARGET","HEDEF")).strong());
            if let Some(d)=rustpic::device_info(&self.selected_target){
                ui.label(d.id.to_uppercase());
                ui.small(format!("8 bit | {} B RAM | {} flash",d.ram_bytes,d.flash_words));
                ui.small(format!("GPIO: {} | {} {}",d.gpio_pin(),d.flash_words,t("flash words","flash sözcüğü")));
            }
            if ui.button(t("Device catalog","PIC kataloğu")).clicked(){action=Some(Action::Devices);}
            if ui.button(t("Extensions","Eklentiler")).clicked(){action=Some(Action::Extensions);}
            if ui.button("RS Debugger").clicked(){action=Some(Action::Debug);}
            if ui.button("RS Programmer").clicked(){action=Some(Action::Programmer);}
            if ui.button("RS Marketplace").clicked(){action=Some(Action::Market);}
            if ui.button("RS Intelligence").clicked(){action=Some(Action::Assistant);}
            ui.small("4 MHz XT; Intel HEX");
            ui.separator();ui.label(RichText::new(t("OUTLINE","KOD TASLAĞI")).strong());
            if self.outline.is_empty(){ui.small(t("No parsed functions","Ayrıştırılmış fonksiyon yok"));}
            for (name,line) in &self.outline{if ui.small_button(format!("fn {name}  ·  {line}")).clicked(){self.jump_line=Some(*line);self.home=false;self.book=None;self.show_listing=false;self.show_hex=false;}}
            ui.separator();ui.label(RichText::new(t("RECENT PROJECTS","SON PROJELER")).strong());
            for path in &self.settings.recent{
                if ui.button(path.file_name().unwrap_or_default().to_string_lossy()).on_hover_text(path.display().to_string()).clicked(){recent=Some(path.clone());}
            }
            ui.separator();ui.label(RichText::new("Tunix Engineering").color(ACCENT));ui.small(t("Native embedded development","Yerel gömülü geliştirme"));
        });
        if let Some(p)=open{if let Err(e)=self.open_doc(&p){self.log(e,true);}}
        if let Some(p)=recent{if let Err(e)=self.load_project(&p){self.log(e,true);}}
        if let Some(a)=action{self.action(a);}
    }
    fn console(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label("RS Code");ui.separator();ui.label(format!("{} / 4 MHz",self.selected_target.to_uppercase()));
                if let Some(d)=self.active_doc(){ui.separator();ui.label(format!("{} {} | {} {}{}",d.text.lines().count().max(1),t("lines","satır"),d.text.len(),t("bytes","bayt"),if d.dirty(){t(" | unsaved"," | kaydedilmedi")}else{""}));}
                ui.separator();ui.label(RichText::new(&self.last_status).small());
            });
        });
        egui::TopBottomPanel::bottom("console").resizable(true).default_height(175.0).min_height(90.0).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label(RichText::new(t("BUILD OUTPUT","DERLEME ÇIKTISI")).strong().color(ACCENT));
                if ui.small_button(t("Clear","Temizle")).clicked(){self.logs.clear();}
                if ui.small_button(t("Copy","Kopyala")).clicked(){ctx.copy_text(self.logs.iter().map(|x|x.0.as_str()).collect::<Vec<_>>().join("\n"));}
                if let Some(a)=&self.artifact{
                    ui.separator();ui.label(format!("{} | {} {} | {} ms",a.name,a.build.words,t("words","sözcük"),a.elapsed_ms));
                    ui.checkbox(&mut self.show_hex,t("HEX preview","HEX önizleme"));
                }
            });
            if let Some(a)=&self.artifact{
                ui.add(egui::ProgressBar::new(a.build.words as f32/a.build.page_limit as f32).text(format!("{}: {} / {} {}",t("Program page","Program sayfası"),a.build.words,a.build.page_limit,t("words","sözcük"))));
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
        if self.book.is_some(){self.learning(ctx);return;}
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut action=None;let mut close=None;let mut edited=false;
        egui::CentralPanel::default().show(ctx,|ui|{
            if self.home||self.docs.is_empty(){
                egui::ScrollArea::vertical().id_salt("welcome_scroll").show(ui,|ui|{ui.vertical_centered(|ui|{
                    ui.add_space(28.0);
                    ui.label(RichText::new("T U N I X   /   ENGINEERING").size(15.0).color(ACCENT).strong());
                    ui.label(RichText::new("RS Code").size(52.0).strong());
                    ui.label(RichText::new(t("Your embedded workspace","Gömülü sistem çalışma alanın")).size(20.0).weak());
                    ui.label(format!("{}  |  v{IDE_VERSION}",t("Embedded RustPIC IDE","Gömülü RustPIC IDE")));
                    ui.add_space(18.0);
                    ui.label(t("Write Rust-subset firmware. Build native PIC instructions. Export Intel HEX.","RustPIC ile kod yaz, PIC makine kodu üret, HEX dışa aktar."));
                    ui.add_space(14.0);
                    let w=ui.available_width().clamp(180.0,430.0);
                    if ui.add_sized([w,48.0],egui::Button::new(RichText::new(t("+   Create .trs project","+   Yeni TRS projesi")).strong()).fill(Color32::from_rgb(25,86,125))).clicked(){action=Some(Action::NewProject);}
                    if ui.add_sized([w,40.0],egui::Button::new(t("Open existing project","Var olan projeyi aç"))).clicked(){action=Some(Action::OpenProject);}
                    ui.horizontal(|ui|{
                        if ui.button(t("Open Rust source","Rust kaynağı aç")).clicked(){action=Some(Action::OpenFile);}
                        if ui.button(t("New source file","Yeni kaynak dosyası")).clicked(){action=Some(Action::NewFile);}
                    });
                    if !self.docs.is_empty() && ui.button(t("Return to editor","Editöre dön")).clicked(){self.home=false;}
                    ui.add_space(22.0);
                    ui.label(RichText::new(t("LEARNING CENTER","ÖĞRENME MERKEZİ")).color(ACCENT).strong());
                    if ui.add_sized([300.0,42.0],egui::Button::new(t("01  /  RS Code user guide","01  /  RS Code kullanım kılavuzu"))).clicked(){action=Some(Action::Guide);}
                    if ui.add_sized([300.0,42.0],egui::Button::new(t("02  /  Learn PIC with Rust","02  /  Rust ile PIC programlama"))).clicked(){action=Some(Action::Course);}
                    ui.add_space(15.0);ui.small(t("Powered by Tunix / RustPIC  |  Experimental compiler subset","Tunix / RustPIC  |  Deneysel derleyici alt kümesi"));
                });});return;
            }
            egui::ScrollArea::horizontal().id_salt("tabs").show(ui,|ui|{
                ui.horizontal(|ui|{
                    for (i,d) in self.docs.iter().enumerate(){
                        if ui.selectable_label(self.active==i,format!("{}{}",d.name(),if d.dirty(){" *"}else{""})).clicked(){self.active=i;self.caret=0;self.complete=false;self.check=None;self.check_key=None;}
                        if ui.small_button("×").on_hover_text(t("Close tab","Sekmeyi kapat")).clicked(){close=Some(i);}
                        ui.separator();
                    }
                    if ui.button("+").clicked(){action=Some(Action::NewFile);}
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
            let dark=self.settings.theme!=Theme::Light;
            let syntax=self.settings.highlight;
            let check=self.check.clone();
            let mut fix=None;
            if let Some(c)=check{
                ui.horizontal_wrapped(|ui|{
                    let label=if c.ok{format!("{} · {}",t("Check passed","Kontrol başarılı"),c.message)}else{format!("{} · {}",t("Problem","Sorun"),c.message)};
                    ui.label(RichText::new(label).color(if c.ok{Color32::from_rgb(55,175,116)}else{Color32::LIGHT_RED}).small());
                    if !c.ok {if let Some(line)=intelligence::diagnostic_line(&c.message){if ui.button(t("Go to line","Satıra git")).clicked(){self.jump_line=Some(line);}}}
                    if !c.ok && ui.button(t("Find quick fix","Hızlı düzeltme bul")).clicked(){fix=intelligence::quick_fix(&self.docs[self.active].text,&self.selected_target);}
                });
            }
            if let Some((title,code))=fix{
                self.pending_fix=Some((self.docs[self.active].id,self.docs[self.active].text.clone(),title,code));
            }
            let mut packs=intelligence::builtin();packs.extend(self.settings.extensions.clone());
            let d=&mut self.docs[self.active];
            ui.small(d.path.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t("Unsaved source","Kaydedilmemiş kaynak").into()));
            let normal=ui.visuals().text_color();
            let width=(ui.available_width()-52.0).max(160.0);
            let height=(ui.available_height()-85.0).max(100.0);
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
                        self.caret=d.text.split_inclusive('\n').take(line.saturating_sub(1)).map(|l|l.chars().count()).sum::<usize>().min(d.text.chars().count());
                        out.state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(self.caret))));out.state.clone().store(ctx,out.response.id);out.response.request_focus();
                    }
                    if out.response.changed(){edited=true;}
                    if let Some(range)=out.cursor_range{if out.response.has_focus(){self.caret=range.primary.ccursor.index;}}
                    if out.response.has_focus() && ctx.input_mut(|i|i.consume_key(Modifiers::CTRL,Key::Space)){self.complete=true;}
                    if ctx.input(|i|i.key_pressed(Key::Escape)){self.complete=false;}
                    if out.response.changed() && self.settings.completion{self.complete=false;}
                    let options=if self.settings.completion||self.complete{intelligence::suggestions(&d.text,self.caret,&self.selected_target,&packs,&self.settings.disabled_extensions,self.complete)}else{Vec::new()};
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
            let mut open=true;let mut create=false;
            egui::Window::new(t("New Tunix Rust project","Yeni Tunix Rust projesi")).open(&mut open).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label(t("Project name (ASCII letters, numbers, - or _)","Proje adı (ASCII harf, rakam, - veya _)"));
                ui.text_edit_singleline(&mut self.project_name);
                egui::ComboBox::from_id_salt("template").selected_text(template_name(self.template,tr)).show_ui(ui,|ui|{for i in 0..TEMPLATES.len(){ui.selectable_value(&mut self.template,i,template_name(i,tr));}});
                egui::ComboBox::from_id_salt("new_target").selected_text(self.new_target.to_uppercase()).show_ui(ui,|ui|{for d in rustpic::DEVICES{ui.selectable_value(&mut self.new_target,d.id.into(),d.id.to_uppercase());}});
                ui.label("XT 4 MHz");ui.label(t("Version: 0.1.0 | manifest schema: 1","Proje sürümü: 0.1.0 | şema: 1"));
                ui.label(t("A new project folder will be created in the selected location.","Seçilen konumda yeni proje klasörü oluşturulur."));
                let compatible=self.template<3||rustpic::device_info(&self.new_target).is_some_and(|d|d.port_d);
                if !compatible{ui.label(RichText::new(t("Calculator template requires PORTD; choose a 40-pin target.","Hesap makinesi şablonu PORTD gerektirir; 40 pinli hedef seç.")).color(Color32::LIGHT_RED));}
                create=ui.add_enabled(project::valid_name(&self.project_name)&&compatible,egui::Button::new(t("Choose folder and create","Klasörü seç ve oluştur"))).clicked();
            });
            if !open{self.new_project=false;}
            if create{if let Some(parent)=FileDialog::new().pick_folder(){
                let result=Project::create_target(&parent,&self.project_name,TEMPLATES[self.template].1,&self.new_target).and_then(|p|self.attach_project(p));
                match result{Ok(())=>self.new_project=false,Err(e)=>self.log(e,true)}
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
                egui::ComboBox::from_id_salt("manifest_target").selected_text(m.target.to_uppercase()).show_ui(ui,|ui|{for d in rustpic::DEVICES{ui.selectable_value(&mut m.target,d.id.into(),d.id.to_uppercase());}});
                ui.label("XT 4 MHz");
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
                if ui.selectable_label(self.book==Some(Book::Pic),t("02  PIC programming with Rust","02  Rust ile PIC programlama")).clicked(){next_book=Some(Book::Pic);}
            });
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.lesson_query).hint_text(t("Search both languages...","Konu veya kavram ara...")).desired_width(f32::INFINITY));
            let found:Vec<usize>=LESSONS.iter().enumerate().filter(|(_,l)|Some(l.book)==self.book && l.matches(&self.lesson_query)).map(|(i,_)|i).collect();
            ui.label(RichText::new(format!("{} {}",found.len(),t("chapters","bölüm"))).small().weak());
            if !found.contains(&self.lesson) {if let Some(i)=found.first(){self.lesson=*i;}}
            if found.is_empty(){ui.label(t("No matching chapters.","Eşleşen bölüm yok."));return;}
            let total=ui.available_width();
            ui.horizontal_top(|ui|{
                ui.vertical(|ui|{
                    ui.set_width((total*0.29).clamp(140.0,250.0));
                    egui::ScrollArea::vertical().id_salt("lesson_list").max_height(ui.available_height()).show(ui,|ui|{
                        for &i in &found{
                            let l=&LESSONS[i];
                            if ui.selectable_label(self.lesson==i,format!("{}  {}",l.number,l.title(tr))).clicked(){self.lesson=i;}
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui|{
                    ui.set_width(ui.available_width());
                    let l=&LESSONS[self.lesson];
                    egui::ScrollArea::vertical().id_salt(("lesson_content",self.lesson)).show(ui,|ui|{
                        ui.label(RichText::new(format!("{} / {}",t("CHAPTER","BÖLÜM"),l.number)).color(ACCENT).strong().small());
                        ui.label(RichText::new(l.title(tr)).size(28.0).strong());
                        ui.add_space(9.0);
                        ui.label(RichText::new(l.body(tr)).size(17.0));
                        ui.add_space(12.0);
                        ui.label(RichText::new(t("PRACTICAL NOTES","UYGULAMA NOTLARI")).color(ACCENT).strong().small());
                        ui.label(l.detail(tr));
                        ui.add_space(15.0);
                        if let Some(code)=l.code{
                            ui.horizontal_wrapped(|ui|{
                                if ui.button(t("Open example in editor","Örneği editörde aç")).clicked(){open_code=Some(code);}
                                if ui.button(t("Compile example","Örneği derle")).clicked(){build_code=Some(code);}
                                if ui.button(t("Copy code","Kodu kopyala")).clicked(){ctx.copy_text(code.into());}
                            });
                            ui.add_space(4.0);
                            egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(8.0).inner_margin(14.0).show(ui,|ui|{
                                egui::ScrollArea::horizontal().id_salt("lesson_code").show(ui,|ui|{
                                    let job=highlight::highlight(code,self.settings.font_size,self.settings.theme!=Theme::Light,ui.visuals().text_color());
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
        if let Some(code)=open_code.or(build_code){self.add_doc(None,code.into(),String::new());self.invalidate();if build_code.is_some(){self.action(Action::Build);}}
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
            let commands=[(t("New project","Yeni proje"),Action::NewProject),(t("Open project","Proje aç"),Action::OpenProject),(t("New source","Yeni kaynak"),Action::NewFile),(t("Open source","Kaynak aç"),Action::OpenFile),(t("Save","Kaydet"),Action::Save),(t("Save all","Tümünü kaydet"),Action::SaveAll),(t("Build project F5","Projeyi derle F5"),Action::BuildProject),(t("Build file F7","Dosyayı derle F7"),Action::Build),(t("Export HEX","HEX dışa aktar"),Action::Export),(t("Open output folder","Çıktı klasörünü aç"),Action::OpenOutput),(t("User guide","Kullanım kılavuzu"),Action::Guide),(t("PIC programming course","PIC programlama eğitimi"),Action::Course),(t("Focus mode F11","Odak modu F11"),Action::Focus),(t("Change language","Dili değiştir"),Action::ToggleLanguage),(t("Home","Başlangıç"),Action::Home)];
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
        if self.devices_open{
            let mut open=true;
            egui::Window::new(t("Device catalog","PIC cihaz kataloğu")).open(&mut open).default_width(560.0).show(ctx,|ui|{
                ui.label(t("Native classic mid-range profiles; XT 4 MHz, paged flash. New profiles are experimental, not hardware certified.","Native klasik mid-range profilleri; XT 4 MHz, sayfalı flash. Yeni profiller deneysel, donanım onaylı değil."));
                ui.add(egui::TextEdit::singleline(&mut self.device_query).hint_text(t("Search device","Cihaz ara")));
                let q=self.device_query.to_lowercase();
                egui::Grid::new("devices_grid").striped(true).show(ui,|ui|{
                    for head in [t("Device","Cihaz"),"Flash","RAM","GPIO",t("Status","Durum")]{ui.strong(head);}ui.end_row();
                    for d in rustpic::DEVICES.iter().filter(|d|d.id.contains(&q)){
                        ui.label(d.id.to_uppercase());ui.label(d.flash_words.to_string());ui.label(d.ram_bytes.to_string());ui.label(d.gpio_pin());
                        ui.label(if d.id==rustpic::TARGET{t("Probe verified","Probe doğrulandı")}else{t("Experimental","Deneysel")});ui.end_row();
                    }
                });
                ui.separator();ui.label(t("Other PIC16 cores require separate backends; not buildable.","Diğer PIC16 çekirdekleri ayrı backend gerektirir; derlenemez."));
                for (family,example) in [("Baseline","PIC16F54 / PIC16F57 / PIC16F59"),("Enhanced baseline","PIC16F527 / PIC16F570"),("Enhanced mid-range","PIC16F1937 / PIC16F1827 / PIC16F18446")]{ui.label(format!("{family}: {example} — {}",t("Unsupported","Desteklenmiyor")));}
                ui.hyperlink_to(t("Microchip device families","Microchip cihaz aileleri"),"https://developerhelp.microchip.com/xwiki/bin/view/software-tools/compilers/xc8/families/");
            });self.devices_open=open;
        }
        if self.extensions_open{
            let mut open=true;let mut import=false;let mut remove=None;
            egui::Window::new(t("Extension manager","Eklenti yöneticisi")).open(&mut open).default_width(510.0).show(ctx,|ui|{
                ui.label(t("Declarative local snippet packs. No executable code, scripts or shell hooks.","Yerel kod parçacığı paketleri. Çalıştırılabilir eklenti, betik ve shell hook yok."));
                if ui.button(t("Import .rsext","RSEXT içe aktar")).clicked(){import=true;}
                let mut packs=intelligence::builtin();packs.extend(self.settings.extensions.clone());
                for p in packs{
                    ui.separator();ui.strong(format!("{}  v{}",p.name,p.version));ui.small(format!("{} · {} {}",p.id,p.snippets.len(),t("snippets","kod parçacığı")));
                    let mut enabled=!self.settings.disabled_extensions.contains(&p.id);
                    if ui.checkbox(&mut enabled,t("Enabled","Etkin")).changed(){
                        self.settings.disabled_extensions.retain(|id|id!=&p.id);
                        if !enabled{self.settings.disabled_extensions.push(p.id.clone());}
                    }
                    if p.id!="tunix-core"&&ui.button(t("Uninstall","Kaldır")).clicked(){remove=Some(p.id);}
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
        if let Some((id,original,title,code))=self.pending_fix.take(){
            let mut open=true;let mut apply=false;
            egui::Window::new(t("Quick fix preview","Hızlı düzeltme önizleme")).open(&mut open).default_width(530.0).show(ctx,|ui|{
                ui.heading(&title);ui.label(t("Compiler accepted the proposed change. Review its meaning before applying.","Derleyici öneriyi kabul etti. Uygulamadan önce anlamını incele."));
                egui::ScrollArea::vertical().max_height(260.0).show(ui,|ui|{ui.monospace(&code);});
                apply=ui.button(t("Apply change","Değişikliği uygula")).clicked();
            });
            if apply{
                if let Some(d)=self.docs.iter_mut().find(|d|d.id==id&&d.text==original){d.text=code;self.invalidate();}
                else{self.log(t("Source changed; fix discarded","Kaynak değişti; öneri iptal edildi"),true);}
            }else if open{self.pending_fix=Some((id,original,title,code));}
        }
    }

    fn suite_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if let Some(job)=&self.suite.program_job{if let Some(result)=job.poll(){self.suite.program_log=result;self.suite.program_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}
        if let Some(job)=&self.suite.ai_job{if let Some(result)=job.poll(){self.suite.answer=result;self.suite.ai_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}
        if self.suite.debug{
            let mut open=true;let mut load=false;let mut step=false;let mut reset=false;
            egui::Window::new("RS Debugger / Simulator").open(&mut open).default_width(740.0).default_height(590.0).show(ctx,|ui|{
                ui.label(t("Instruction simulation, not an electrical circuit model. Peripherals are not simulated.","Komut simülasyonu; elektriksel devre modeli değildir. Çevre birimleri simüle edilmez."));
                ui.horizontal_wrapped(|ui|{
                    if ui.add_enabled(self.artifact.is_some(),egui::Button::new(t("Load successful build","Başarılı derlemeyi yükle"))).clicked(){load=true;}
                    if ui.add_enabled(self.suite.machine.is_some(),egui::Button::new(t("Step","Tek adım"))).clicked(){step=true;}
                    if ui.add_enabled(self.suite.machine.is_some(),egui::Button::new(if self.suite.running{t("Pause","Duraklat")}else{t("Run","Çalıştır")})).clicked(){self.suite.running=!self.suite.running;}
                    if ui.add_enabled(self.suite.machine.is_some(),egui::Button::new(t("Reset","Sıfırla"))).clicked(){reset=true;}
                });
                if let Some(m)=&mut self.suite.machine{
                    ui.heading(format!("{}   PC {:04X}   W {:02X}   STATUS {:02X}",m.device.id.to_uppercase(),m.pc,m.w,m.status()));
                    ui.label(format!("{}: {} | {}: {:.3} ms",t("Cycles","Çevrim"),m.cycles,t("Simulated time","Sanal süre"),m.cycles as f64/1000.0));
                    ui.horizontal(|ui|{
                        ui.label("Breakpoint (HEX)");ui.text_edit_singleline(&mut self.suite.breakpoint);
                        if ui.button(t("Toggle","Ekle / kaldır")).clicked(){if let Ok(a)=u16::from_str_radix(self.suite.breakpoint.trim().trim_start_matches("0x"),16){if (a as usize)<m.program.len(){if !m.breakpoints.remove(&a){m.breakpoints.insert(a);}}}}
                        if ui.button(t("Clear","Temizle")).clicked(){m.breakpoints.clear();}
                    });
                    ui.label(format!("Breakpoints: {:?}",m.breakpoints));ui.label(format!("Stack: {:?}",m.stack));
                    ui.separator();
                    egui::Grid::new("gpio_state").striped(true).show(ui,|ui|{
                        for name in ["PORTA","PORTB","PORTC","PORTD"]{if let Some(a)=m.device.register(name){ui.strong(name);ui.monospace(format!("{:08b}",m.memory(a)));ui.label(format!("TRIS {:08b}",m.memory(a+128)));ui.end_row();}}
                    });
                    ui.horizontal(|ui|{ui.label(format!("{} {}",t("Virtual input","Sanal giriş"),if m.device.port_d{"PORTD"}else{"PORTB"}));ui.add(egui::Slider::new(&mut self.suite.input,0..=255));let _=m.input(m.device.gpio_port(),self.suite.input);});
                    ui.label(format!("{}: {} | {:?}",m.device.gpio_pin(),m.memory(m.device.gpio_port())&1,m.halted));
                    ui.collapsing(t("GPIO event trace","GPIO olay geçmişi"),|ui|{
                        for (cycle,v) in m.gpio_events.iter().rev().take(15){ui.monospace(format!("{cycle:>10}  {:08b}",v));}
                    });
                    ui.collapsing(t("RAM inspector","RAM inceleyici"),|ui|{
                        ui.add(egui::Slider::new(&mut self.suite.ram_bank,0..=3).text("Bank"));
                        egui::Grid::new("ram_values").striped(true).show(ui,|ui|{
                            for row in 0..16{let addr=self.suite.ram_bank*128+row*8;ui.monospace(format!("{addr:03X}"));for j in 0..8{ui.monospace(format!("{:02X}",m.memory((addr+j)as u16)));}ui.end_row();}
                        });
                    });
                    ui.collapsing(t("Instruction trace","Komut geçmişi"),|ui|{for (cy,pc,w) in m.trace.iter().rev().take(24){ui.monospace(format!("{cy:>9}  {pc:04X}  {w:04X}"));}});
                    ui.label(&self.suite.sim_message);
                }
            });
            if load{self.suite.running=false;match self.artifact.as_ref().map(|a|Machine::from_build(&a.build)){Some(Ok(m))=>{self.suite.machine=Some(m);self.suite.sim_message.clear();},Some(Err(e))=>self.suite.sim_message=e,None=>{}}}
            if let Some(m)=&mut self.suite.machine{
                if reset{self.suite.running=false;m.reset();self.suite.sim_message.clear();}
                if step{self.suite.running=false;if let Err(e)=m.step(){self.suite.sim_message=e;}}
                if self.suite.running{match m.run(20_000){Ok(n) if n<20_000=>{self.suite.running=false;self.suite.sim_message=format!("Stopped at {:04X}",m.pc);},Err(e)=>{self.suite.running=false;self.suite.sim_message=e;},_=>{}}ctx.request_repaint_after(std::time::Duration::from_millis(16));}
            }
            self.suite.debug=open;if !open{self.suite.running=false;}
        }
        if self.suite.programmer{
            let mut open=true;let mut choose=false;let mut help=false;let mut detect=false;let mut run=None;
            egui::Window::new("RS Programmer").open(&mut open).default_width(620.0).show(ctx,|ui|{
                ui.label(t("Requires installed Microchip MPLAB IPE and a compatible PICkit. External power only; check wiring and voltage. Programming may erase existing firmware.","Microchip MPLAB IPE ve uyumlu PICkit gerekir. Harici besleme; kablo ve gerilimi kontrol et. Programlama mevcut firmware'i silebilir."));
                ui.horizontal(|ui|{ui.text_edit_singleline(&mut self.suite.ipe_path);if ui.button(t("Choose IPECMD","IPECMD seç")).clicked(){choose=true;}});
                egui::ComboBox::from_id_salt("programmer_tool").selected_text(&self.suite.tool).show_ui(ui,|ui|{for tool in ["PK3","PK4","PK5"]{if ui.selectable_value(&mut self.suite.tool,tool.into(),tool).changed(){self.suite.confirm_program=false;}}});
                let busy=self.suite.program_job.is_some();
                if ui.add_enabled(!busy&&!self.suite.ipe_path.is_empty(),egui::Button::new(t("Show installed CLI help","Kurulu CLI yardımını göster"))).clicked(){help=true;}
                if ui.add_enabled(!busy&&!self.suite.ipe_path.is_empty(),egui::Button::new(t("Detect programmers","Programlayıcıları tara"))).clicked(){detect=true;}
                let output=self.artifact.as_ref().and_then(|a|a.output.as_ref().map(|p|(&a.build.target,p)));
                if let Some((target,path))=output{
                    ui.label(format!("{} | {}",target.to_uppercase(),path.display()));
                    ui.checkbox(&mut self.suite.confirm_program,t("I verified target, wiring, voltage and accept possible erase","Hedefi, bağlantıyı, gerilimi kontrol ettim; olası silmeyi kabul ediyorum"));
                    if ui.add_enabled(!busy&&self.suite.confirm_program&&!self.suite.ipe_path.is_empty(),egui::Button::new(t("Program + verify","Programla + doğrula"))).clicked(){run=Some(true);}
                    if ui.add_enabled(!busy&&!self.suite.ipe_path.is_empty(),egui::Button::new(t("Verify only","Yalnız doğrula"))).clicked(){run=Some(false);}
                }else{ui.label(t("Build and export HEX first.","Önce derle ve HEX dışa aktar."));}
                if busy{ui.spinner();}egui::ScrollArea::vertical().max_height(260.0).show(ui,|ui|{ui.monospace(&self.suite.program_log);});
            });self.suite.programmer=open;
            if choose{if let Some(p)=FileDialog::new().pick_file(){self.suite.ipe_path=p.display().to_string();self.suite.confirm_program=false;}}
            if help{self.suite.program_job=Some(suite::start(PathBuf::from(&self.suite.ipe_path),vec!["-?".into()]));}
            if detect{self.suite.program_job=Some(suite::start(PathBuf::from(&self.suite.ipe_path),vec!["-T".into()]));}
            if let Some(program)=run{
                self.suite.confirm_program=false;
                if let Some(a)=&self.artifact{if let Some(path)=&a.output{
                    if fs::read_to_string(path).ok().as_deref()!=Some(a.build.hex.as_str()){self.suite.program_log="HEX changed on disk; rebuild/export before programming".into();}
                    else{match suite::programmer_args(&a.build.target,&self.suite.tool,&path.to_string_lossy(),program){Ok(args)=>{self.suite.program_log=format!("{args:?}");self.suite.program_job=Some(suite::start(PathBuf::from(&self.suite.ipe_path),args));},Err(e)=>self.suite.program_log=e}}
                }}
            }
        }
        if self.suite.market{
            let mut open=true;
            egui::Window::new("RS Marketplace").open(&mut open).default_width(580.0).show(ctx,|ui|{
                ui.label(t("Offline curated packages; no remote registry or executable plug-ins.","Çevrimdışı seçilmiş paketler; uzak mağaza veya çalıştırılabilir eklenti yok."));
                ui.add(egui::TextEdit::singleline(&mut self.suite.market_query).hint_text(t("Search packages","Paket ara")));
                let q=self.suite.market_query.to_lowercase();
                for p in suite::catalog().into_iter().filter(|p|p.name.to_lowercase().contains(&q)||p.id.contains(&q)){
                    ui.separator();ui.heading(&p.name);ui.small(format!("{} · v{} · {} snippets",p.id,p.version,p.snippets.len()));
                    let installed=self.settings.extensions.iter().any(|e|e.id==p.id);
                    if ui.add_enabled(!installed,egui::Button::new(if installed{t("Installed","Kurulu")}else{t("Install package","Paketi kur")})).clicked(){self.settings.extensions.push(p);}
                }
                ui.separator();ui.label(t("Theme collection","Tema koleksiyonu"));
                for (name,theme) in [("Tunix",Theme::Tunix),(t("Dark","Koyu"),Theme::Dark),(t("Light","Açık"),Theme::Light)]{if ui.selectable_value(&mut self.settings.theme,theme,name).changed(){self.apply_theme(ctx);}}
            });self.suite.market=open;
        }
        if self.suite.assistant{
            let mut open=true;let mut ask=false;
            egui::Window::new("RS Intelligence").open(&mut open).default_width(660.0).show(ctx,|ui|{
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

}
impl eframe::App for Ide{
    fn save(&mut self,storage:&mut dyn eframe::Storage){
        if let Ok(s)=serde_json::to_string(&self.settings){storage.set_string("rs-code-settings",s);}
    }
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if ctx.input(|i|i.viewport().close_requested()) && !self.allow_exit && self.docs.iter().any(Doc::dirty){
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.close=Some(CloseAction::Exit);
        }
        if self.close.is_none()&&!self.new_project&&self.editing_manifest.is_none()&&!self.palette{
            if ctx.input_mut(|i|i.consume_key(Modifiers::COMMAND.plus(Modifiers::SHIFT),Key::P)){self.palette=true;self.command_query.clear();}
            for (mods,key,action) in [(Modifiers::COMMAND,Key::N,Action::NewFile),(Modifiers::COMMAND,Key::O,Action::OpenFile),(Modifiers::COMMAND,Key::S,Action::Save),(Modifiers::COMMAND,Key::F,Action::Find),(Modifiers::NONE,Key::F7,Action::Build),(Modifiers::NONE,Key::F5,Action::BuildProject),(Modifiers::NONE,Key::F11,Action::Focus)]{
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
        self.menu(ctx);
        if !self.settings.focus && self.book.is_none()&&!self.home{self.console(ctx);}
        if !self.settings.focus{self.sidebar(ctx);}
        self.update_check(false);
        if self.settings.live_check && !self.home && self.book.is_none(){ctx.request_repaint_after(std::time::Duration::from_millis(450));}
        self.center(ctx);self.dialogs(ctx);self.command_palette(ctx);self.tools_windows(ctx);self.suite_windows(ctx);
    }
}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1280.0,800.0]).with_min_inner_size([850.0,560.0]),..Default::default()};
    eframe::run_native("Tunix RS Code v2.0",options,Box::new(|cc|Ok(Box::new(Ide::new(cc)))))
}
