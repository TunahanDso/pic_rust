//! Local feedback draft. No telemetry, source/log collection, or automatic submission.
use eframe::egui;
use serde::Serialize;
const MAX_TEXT:usize=2000;
#[derive(Clone,Copy,Default,PartialEq,Eq,Serialize)]
#[serde(rename_all="snake_case")]
enum Kind {#[default] Bug, Usability, Compiler, Hardware, Feature, Other}
impl Kind {
    const ALL:[Self;6]=[Self::Bug,Self::Usability,Self::Compiler,Self::Hardware,Self::Feature,Self::Other];
    fn label(self,tr:bool)->&'static str{
        use Kind::*;
        match (self,tr){
            (Bug,false)=>"Bug",(Bug,true)=>"Hata",
            (Usability,false)=>"Usability / appearance",(Usability,true)=>"Kullanılabilirlik / görünüm",
            (Compiler,false)=>"Compiler / register",(Compiler,true)=>"Derleyici / register",
            (Hardware,false)=>"Hardware / toolchain",(Hardware,true)=>"Donanım / araç zinciri",
            (Feature,false)=>"Feature request",(Feature,true)=>"Özellik önerisi",
            (Other,false)=>"Other",(Other,true)=>"Diğer",
        }
    }
}
#[derive(Default,Serialize)]
struct Draft {
    kind:Kind, summary:String, steps:String, expected:String, observed:String,
    first_build:Option<bool>, guided_lab:Option<bool>, ease:Option<u8>, payment_interest:Option<bool>,
}
impl Draft {
    fn valid(&self)->bool{
        !self.summary.trim().is_empty() && self.summary.chars().count()<=160 &&
        [&self.steps,&self.expected,&self.observed].iter().all(|s|s.chars().count()<=MAX_TEXT) &&
        self.ease.is_none_or(|v|(1..=5).contains(&v))
    }
}
#[derive(Serialize)]
struct Report<'a>{
    schema_version:u8, ide_version:&'static str, compiler_version:&'static str,
    os:&'static str, arch:&'static str, target:Option<&'a str>,
    evidence_source:&'static str, feedback:&'a Draft,
}
fn encode(d:&Draft,target:Option<&str>)->Result<String,String>{
    if !d.valid(){return Err("Invalid or incomplete feedback draft".into());}
    serde_json::to_string_pretty(&Report{schema_version:1,ide_version:crate::project::IDE_VERSION,
        compiler_version:rustpic::VERSION,os:std::env::consts::OS,arch:std::env::consts::ARCH,
        target:target.filter(|t|rustpic::device_info(t).is_some()||crate::avr::is_avr(t)),
        evidence_source:"voluntary_self_report",feedback:d}).map_err(|e|e.to_string())
}
fn field(ui:&mut egui::Ui,label:&str,text:&mut String){
    ui.label(label);ui.add(egui::TextEdit::multiline(text).desired_rows(3).char_limit(MAX_TEXT).desired_width(f32::INFINITY));
}
fn choice(ui:&mut egui::Ui,label:&str,value:&mut Option<bool>,tr:bool){
    ui.label(label);
    ui.horizontal_wrapped(|ui|{
        ui.selectable_value(value,None,crate::loc(tr,"Skip","Atla"));
        ui.selectable_value(value,Some(true),crate::loc(tr,"Yes","Evet"));
        ui.selectable_value(value,Some(false),crate::loc(tr,"No","Hayır"));
    });
}
#[derive(Default)]
pub struct View {draft:Draft,include_target:bool,preview:Option<String>,message:String}
impl View {
    pub fn ui(&mut self,ui:&mut egui::Ui,tr:bool,target:&str){
        let t=|en,tr_text|crate::loc(tr,en,tr_text);
        ui.heading(t("Feedback & support","Geri bildirim ve destek"));
        ui.label(t("Help improve the next TRS release. Feedback stays local until you explicitly copy it and submit it yourself.",
            "Sonraki TRS sürümünü geliştirmemize yardım et. Geri bildirim, sen açıkça kopyalayıp kendin gönderene kadar yerelde kalır."));
        ui.weak(t("Never include credentials, private project code, personal identifiers or confidential logs. GitHub issues may be public.",
            "Şifre, özel proje kodu, kişisel kimlik bilgisi veya gizli kayıt ekleme. GitHub issue kayıtları herkese açık olabilir."));
        ui.separator();
        egui::ComboBox::from_id_salt("feedback_kind").selected_text(self.draft.kind.label(tr)).show_ui(ui,|ui|{
            for kind in Kind::ALL {ui.selectable_value(&mut self.draft.kind,kind,kind.label(tr));}
        });
        ui.label(t("Short summary (required)","Kısa özet (zorunlu)"));
        ui.add(egui::TextEdit::singleline(&mut self.draft.summary).char_limit(160).desired_width(f32::INFINITY));
        field(ui,t("Steps to reproduce / context","Tekrarlama adımları / bağlam"),&mut self.draft.steps);
        field(ui,t("Expected behavior","Beklenen davranış"),&mut self.draft.expected);
        field(ui,t("Actual behavior","Gerçek davranış"),&mut self.draft.observed);
        egui::CollapsingHeader::new(t("Optional early-user survey","İsteğe bağlı erken kullanıcı anketi")).show(ui,|ui|{
            choice(ui,t("Completed your first build?","İlk derlemeyi tamamladın mı?"),&mut self.draft.first_build,tr);
            choice(ui,t("Completed a guided experiment?","Rehberli bir deney tamamladın mı?"),&mut self.draft.guided_lab,tr);
            ui.label(t("Ease of use (1 difficult, 5 easy)","Kullanım kolaylığı (1 zor, 5 kolay)"));
            ui.horizontal_wrapped(|ui|{
                ui.selectable_value(&mut self.draft.ease,None,t("Skip","Atla"));
                for n in 1..=5 {ui.selectable_value(&mut self.draft.ease,Some(n),n.to_string());}
            });
            choice(ui,t("Would you consider paying for a verified advanced lab pack?","Doğrulanmış gelişmiş deney paketi için ödeme yapmayı düşünür müsün?"),&mut self.draft.payment_interest,tr);
            ui.weak(t("Interest is not a purchase, subscription or binding commitment.","İlgi beyanı satın alma, abonelik veya bağlayıcı taahhüt değildir."));
        });
        ui.checkbox(&mut self.include_target,t("Include selected device target","Seçili cihaz hedefini ekle"));
        ui.small(t("Report includes IDE/compiler versions, OS/architecture and only your entered answers. No automatic logs, paths, source, device identifiers, IP, email or account details.",
            "Rapor IDE/derleyici sürümleri, işletim sistemi/mimari ve yalnızca girdiğin cevapları içerir. Otomatik log, yol, kaynak, cihaz kimliği, IP, e-posta veya hesap bilgisi yoktur."));
        let report=encode(&self.draft,self.include_target.then_some(target));
        // Invalidate stale preview on edits; never copy a report the user has not reviewed.
        if self.preview.as_ref().is_some_and(|p|report.as_ref().ok()!=Some(p)){self.preview=None;}
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(report.is_ok(),egui::Button::new(t("Preview report","Raporu önizle"))).clicked(){
                self.preview=report.ok();self.message.clear();
            }
            if ui.button(t("Clear draft","Taslağı temizle")).clicked(){*self=Self::default();}
        });
        if let Some(p)=&self.preview{
            ui.separator();ui.strong(t("Review exactly what will be copied","Kopyalanacak içeriğin tamamını incele"));
            egui::ScrollArea::vertical().id_salt("feedback_preview").max_height(220.).show(ui,|ui|{ui.monospace(p);});
            if ui.button(t("Copy reviewed JSON","İncelenen JSON'u kopyala")).clicked(){
                ui.ctx().copy_text(p.clone());self.message=t("Copied locally; nothing has been submitted.","Yerel panoya kopyalandı; hiçbir şey gönderilmedi.").into();
            }
        }
        if !self.message.is_empty(){ui.label(&self.message);}
        ui.separator();
        ui.hyperlink_to(t("Open GitHub issues (manual submission)","GitHub sorun kayıtlarını aç (manuel gönderim)"),"https://github.com/TunahanDso/pic_rust/issues");
        ui.hyperlink_to(t("Troubleshooting and pilot guide","Sorun giderme ve pilot kılavuzu"),"https://github.com/TunahanDso/pic_rust/blob/feature/device-lab-encyclopedia/docs/customer-pilot.md");
        ui.weak(t("Draft is not persisted; copy before closing. No analytics service or payment processing is connected.","Taslak kalıcı değildir; kapatmadan kopyala. Analitik veya ödeme hizmeti bağlı değildir."));
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn required_and_bounded(){
        let mut d=Draft::default();assert!(encode(&d,None).is_err());
        d.summary="compiler report".into();assert!(encode(&d,None).is_ok());
        d.steps="x".repeat(MAX_TEXT+1);assert!(encode(&d,None).is_err());
    }
    #[test]fn report_has_no_implicit_context(){
        let d=Draft{summary:"test".into(),..Default::default()};
        let j:serde_json::Value=serde_json::from_str(&encode(&d,None).unwrap()).unwrap();
        assert!(j["target"].is_null());assert!(j["feedback"]["payment_interest"].is_null());
        assert_eq!(j.as_object().unwrap().len(),8);
        assert!(j.get("source").is_none()&&j.get("logs").is_none()&&j.get("path").is_none());
        assert!(serde_json::from_str::<serde_json::Value>(&encode(&d,Some("private/path")).unwrap()).unwrap()["target"].is_null());
    }
}
