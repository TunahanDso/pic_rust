//! Offline guided labs. No hardware access or project mutations.
use eframe::egui;
use serde::{Deserialize,Serialize};
const TARGET:&str="pic16f887";
const CATALOG:&str=include_str!("../../docs/guided-labs/catalog.json");
const SOURCES:[&str;6]=[
    include_str!("../../examples/blink/main.rs"),
    include_str!("../../examples/guided_button/main.rs"),
    include_str!("../../examples/keypad_scan/main.rs"),
    include_str!("../../examples/lcd/main.rs"),
    include_str!("../../examples/guided_pwm/main.rs"),
    include_str!("../../examples/guided_uart/main.rs"),
];
type Pair=[String;2];
#[derive(Deserialize)]
struct Lab {id:String,name:Pair,code:String,goal:Pair,parts:Pair,pins:Vec<[String;4]>,expected:Pair,task:Pair,scope:Pair}
fn catalog()->Result<Vec<Lab>,String>{
    let labs:Vec<Lab>=serde_json::from_str(CATALOG).map_err(|e|e.to_string())?;
    if labs.len()!=SOURCES.len() || labs.iter().enumerate().any(|(i,l)|l.id!=format!("GL{:02}",i+1)||l.pins.is_empty()) {
        return Err("Invalid bundled lab catalog".into());
    }
    Ok(labs)
}
#[derive(Default)]
struct Progress {checks:[bool;3], observation:String, result:Option<Result<BuildInfo,String>>}
#[derive(Serialize)]
struct BuildInfo {words:usize,flash_words:usize}
#[derive(Serialize)]
struct Report<'a>{schema_version:u8,lab_id:&'a str,target:&'static str,ide_version:&'static str,compiler_version:&'static str,source_path:&'a str,expected:&'a str,observation:&'a str,checks:[bool;3],build:&'a Option<Result<BuildInfo,String>>,hardware_qualified:bool}
pub struct View {selected:usize,progress:[Progress;6],labs:Result<Vec<Lab>,String>}
impl Default for View {fn default()->Self{Self{selected:0,progress:Default::default(),labs:catalog()}}}
impl View {
    pub fn ui(&mut self,ui:&mut egui::Ui,tr:bool){
        let t=|en,tr_text|crate::loc(tr,en,tr_text);
        let lang=if tr{1}else{0};
        ui.heading(t("TRS Guided Lab Pack","TRS Rehberli Deney Paketi"));
        ui.label(t("PIC16F887 · 40-pin PDIP · XT 4 MHz. Build first; no automatic hardware operations.","PIC16F887 · 40 pin PDIP · XT 4 MHz. Önce derleme; otomatik donanım işlemi yok."));
        ui.weak(t("Checklist and observations are self-reported. Drafts remain in memory until copied.","Kontrol listesi ve gözlemler kullanıcı beyanıdır. Taslaklar kopyalanana kadar bellekte kalır."));
        let labs=match &self.labs{Ok(l)=>l,Err(e)=>{ui.label(e);return;}};
        egui::ComboBox::from_id_salt("guided_lab_picker").selected_text(format!("{} — {}",labs[self.selected].id,labs[self.selected].name[lang])).show_ui(ui,|ui|{
            for (i,l) in labs.iter().enumerate(){ui.selectable_value(&mut self.selected,i,format!("{} — {}",l.id,l.name[lang]));}
        });
        let i=self.selected;let lab=&labs[i];let p=&mut self.progress[i];
        ui.separator();ui.heading(&lab.name[lang]);ui.label(&lab.goal[lang]);
        ui.horizontal_wrapped(|ui|{
            if ui.button(t("Build sample","Örneği derle")).clicked(){
                p.result=Some(rustpic::build(SOURCES[i],TARGET,rustpic::CLOCK_HZ).map(|b|BuildInfo{words:b.words,flash_words:b.flash_words}));
            }
            if ui.button(t("Copy code","Kodu kopyala")).clicked(){ui.ctx().copy_text(SOURCES[i].to_owned());}
        });
        match &p.result{
            Some(Ok(b))=>{ui.label(format!("{} · {}/{} {}",t("Built · Device not written","Derlendi · Cihaza yazılmadı"),b.words,b.flash_words,t("words","sözcük")));}
            Some(Err(e))=>{ui.colored_label(ui.visuals().error_fg_color,e);}
            None=>{ui.weak(t("Build not attempted","Derleme denenmedi"));}
        }
        ui.strong(t("Materials","Malzemeler"));ui.label(&lab.parts[lang]);
        ui.strong(t("Check wiring with power off","Bağlantıları enerji kesikken kontrol et"));
        egui::CollapsingHeader::new(t("Shared power and clock review","Ortak besleme ve saat incelemesi")).default_open(false).show(ui,|ui|{
            ui.label(t("Verify exact PDIP package against DS40001291H. VDD 11 and 32; VSS 12 and 31; MCLR 1; OSC1/OSC2 13/14. Use compatible regulated 5 V, 100 nF decoupling near each supply pair, datasheet-appropriate 4 MHz XT crystal/capacitors and MCLR pull-up. Review ICSP and wiring with power off. One isolated low-current supply only; no motors or mains.","Kesin PDIP paketini DS40001291H ile karşılaştır. VDD 11 ve 32; VSS 12 ve 31; MCLR 1; OSC1/OSC2 13/14. Uyumlu regüle 5 V, her besleme çiftine yakın 100 nF bypass, veri sayfasına uygun 4 MHz XT kristal/kondansatör ve MCLR pull-up kullan. ICSP ve bağlantıları enerjisizken incele. Yalnız tek izole düşük akımlı besleme; motor veya şebeke yok."));
            ui.hyperlink_to("Microchip PIC16F887 datasheet","https://ww1.microchip.com/downloads/aemDocuments/documents/OTH/ProductDocuments/DataSheets/40001291H.pdf");
        });
        ui.strong(t("Signal connections (PDIP only)","Sinyal bağlantıları (yalnız PDIP)"));
        egui::Grid::new(("guided_pins",i)).striped(true).num_columns(3).show(ui,|ui|{
            ui.strong(t("Signal","Sinyal"));ui.strong(t("Pin","Pin"));ui.strong(t("Connection","Bağlantı"));ui.end_row();
            for row in &lab.pins{ui.monospace(&row[0]);ui.label(&row[1]);ui.label(&row[2+lang]);ui.end_row();}
        });
        ui.strong(t("Nominal expectations — not measurements","Nominal beklenti — ölçüm değil"));ui.label(&lab.expected[lang]);ui.weak(&lab.scope[lang]);
        ui.separator();
        ui.checkbox(&mut p.checks[0],t("Reviewed target, power and wiring with power off","Hedef, besleme ve bağlantıları enerjisizken inceledim"));
        ui.checkbox(&mut p.checks[1],t("Reviewed source and expected behavior","Kaynak kodu ve beklenen davranışı inceledim"));
        ui.checkbox(&mut p.checks[2],&lab.task[lang]);
        egui::CollapsingHeader::new(t("Reference source","Referans kaynak")).id_salt(("guided_source",i)).show(ui,|ui|{ui.monospace(SOURCES[i]);});
        ui.label(t("Observations / values and units","Gözlemler / değerler ve birimler"));
        ui.add(egui::TextEdit::multiline(&mut p.observation).char_limit(2000).desired_rows(4).desired_width(f32::INFINITY));
        ui.label(format!("{}: {}/3",t("Self-reported checklist","Kullanıcı beyanı kontrol listesi"),p.checks.iter().filter(|x|**x).count()));
        if ui.button(t("Copy experiment report (JSON)","Deney raporunu kopyala (JSON)")).clicked(){
            let report=Report{schema_version:1,lab_id:&lab.id,target:TARGET,ide_version:crate::project::IDE_VERSION,compiler_version:rustpic::VERSION,source_path:&lab.code,expected:&lab.expected[lang],observation:&p.observation,checks:p.checks,build:&p.result,hardware_qualified:false};
            if let Ok(s)=serde_json::to_string_pretty(&report){ui.ctx().copy_text(s);}
        }
        ui.weak(t("For physical evidence use PIC Bench Studio separately. This report does not qualify hardware.","Fiziksel kanıt için ayrı PIC Bench Studio kullan. Bu rapor donanım yeterliliği sağlamaz."));
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn catalog_and_sources_build(){
        let labs=catalog().unwrap();assert_eq!(labs.len(),6);
        for (i,l) in labs.iter().enumerate(){
            assert!(!l.goal[0].is_empty()&&!l.goal[1].is_empty());
            let b=rustpic::build(SOURCES[i],TARGET,rustpic::CLOCK_HZ).unwrap_or_else(|e|panic!("{}: {e}",l.id));
            assert!(b.words>0&&b.words<=b.flash_words);assert_eq!(b.target,TARGET);
        }
    }
    #[test]fn progress_isolated(){let mut v=View::default();v.progress[0].checks[0]=true;assert!(!v.progress[1].checks[0]);}
}
