//! Operator-entered physical bench evidence. Never controls a device or qualifies silicon.
use eframe::egui;
use serde::Serialize;
use sha2::{Digest,Sha256};
use std::io::Write;
const DEFAULT_TARGET: &str = "pic16f887";
const MAX_TEXT: usize = 512;

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct Snapshot {
    target: String, hex_sha256: String, hex_bytes: usize, words: usize, clock_hz: u32,
    flash_words: usize, ram_bytes: usize, gpio_pin: &'static str, legacy: bool,
    configuration_words: Vec<(u16,u16)>,
}
impl Snapshot {
    fn capture(build: &rustpic::Build, target: &str) -> Option<Self> {
        let d=rustpic::device_info(target)?;
        if build.target != d.id || build.flash_words != d.flash_words ||
            build.words != build.image.len() || build.words > d.flash_words { return None; }
        Some(Self {target:d.id.into(),hex_sha256:format!("{:x}",Sha256::digest(build.hex.as_bytes())),
            hex_bytes:build.hex.len(),words:build.words,clock_hz:rustpic::CLOCK_HZ,
            flash_words:d.flash_words,ram_bytes:d.ram_bytes,gpio_pin:d.gpio_pin(),legacy:d.legacy,
            configuration_words:d.config()})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Default)]
#[serde(rename_all="snake_case")]
enum Outcome { #[default] NotRecorded, ObservedPass, Fail, Blocked }
impl Outcome {
    fn label(self,tr:bool)->&'static str {
        use Outcome::*;
        match (self,tr) {
            (NotRecorded,false)=>"Not recorded",(NotRecorded,true)=>"Kaydedilmedi",
            (ObservedPass,false)=>"Operator-reported pass",(ObservedPass,true)=>"Operatör başarılı bildirdi",
            (Fail,false)=>"Fail",(Fail,true)=>"Başarısız",
            (Blocked,false)=>"Blocked",(Blocked,true)=>"Engellendi",
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Default)]
#[serde(rename_all="snake_case")]
enum Experiment { #[default] Blink, Button, Keypad, Lcd, Pwm, Uart }
impl Experiment {
    const ALL:[Self;6]=[Self::Blink,Self::Button,Self::Keypad,Self::Lcd,Self::Pwm,Self::Uart];
    fn label(self,tr:bool)->&'static str {
        use Experiment::*;
        match (self,tr) {
            (Blink,false)=>"GPIO blink",(Blink,true)=>"GPIO LED",
            (Button,false)=>"Button input",(Button,true)=>"Buton girişi",
            (Keypad,false)=>"Keypad scan",(Keypad,true)=>"Tuş takımı",
            (Lcd,_)=>"LCD",
            (Pwm,false)=>"Timer / PWM",(Pwm,true)=>"Zamanlayıcı / PWM",
            (Uart,_)=>"UART",
        }
    }
    fn prompt(self,tr:bool)->&'static str {
        use Experiment::*;
        match (self,tr) {
            (Blink,false)=>"Record measured period and expected period with units.",(Blink,true)=>"Beklenen ve ölçülen periyodu birimleriyle kaydet.",
            (Button,false)=>"Record input transition and output response.",(Button,true)=>"Giriş geçişi ve çıkış tepkisini kaydet.",
            (Keypad,false)=>"Record tested keys, scan result and any ghost/missed keys.",(Keypad,true)=>"Denenen tuşları, tarama sonucunu ve hataları kaydet.",
            (Lcd,false)=>"Record expected and observed text/behavior.",(Lcd,true)=>"Beklenen ve gözlenen metin/davranışı kaydet.",
            (Pwm,false)=>"Record frequency, duty cycle and expected values with units.",(Pwm,true)=>"Frekans, duty cycle ve beklenen değerleri birimleriyle kaydet.",
            (Uart,false)=>"Record baud, expected/received payload and framing errors.",(Uart,true)=>"Baud, beklenen/alınan veriyi ve çerçeve hatalarını kaydet.",
        }
    }
}
#[derive(Debug,Default,Serialize)]
struct Trial {
    outcome:Outcome,
    wiring_reviewed:bool,
    matching_hex_reviewed:bool,
    identity_before_after:bool,
    program_success:bool,
    independent_verify:bool,
    observed:String,
    evidence_ref:String,
}
fn valid_text(s:&str)->bool { !s.trim().is_empty() && s.chars().count()<=MAX_TEXT }
impl Trial {
    fn complete_pass(&self)->bool {
        self.outcome==Outcome::ObservedPass && self.wiring_reviewed && self.matching_hex_reviewed &&
            self.identity_before_after && self.program_success && self.independent_verify &&
            valid_text(&self.observed) && valid_text(&self.evidence_ref)
    }
    fn recorded(&self)->bool {
        match self.outcome {
            Outcome::ObservedPass=>self.complete_pass(),
            Outcome::Fail|Outcome::Blocked=>valid_text(&self.observed),
            Outcome::NotRecorded=>false,
        }
    }
}
#[derive(Debug,Default,Serialize)]
struct Draft {
    snapshot:Option<Snapshot>,
    experiment:Experiment,
    date:String, board:String, programmer:String, ipe_version:String,
    config_and_supply:String, expected:String, instrument:String,
    trials:[Trial;3],
}
impl Draft {
    fn metadata_complete(&self)->bool {
        self.snapshot.is_some() && [&self.date,&self.board,&self.programmer,&self.ipe_version,
            &self.config_and_supply,&self.expected,&self.instrument].iter().all(|s|valid_text(s))
    }
    fn status(&self)->&'static str {
        if !self.metadata_complete() { "incomplete" }
        else if self.trials.iter().any(|t|t.outcome==Outcome::Fail) { "operator_reported_failure" }
        else if self.trials.iter().any(|t|t.outcome==Outcome::Blocked) { "operator_reported_blocked" }
        else if self.trials.iter().all(Trial::complete_pass) { "three_operator_reported_passes_review_required" }
        else { "incomplete" }
    }
    fn any_trial(&self)->bool {self.trials.iter().any(|t|t.outcome!=Outcome::NotRecorded || t.wiring_reviewed ||
        t.matching_hex_reviewed || t.identity_before_after || t.program_success || t.independent_verify ||
        !t.observed.is_empty() || !t.evidence_ref.is_empty())}
}
#[derive(Serialize)]
struct Record<'a> {
    schema_version:u8, selected_target:&'a str, ide_version:&'static str, rustpic_version:&'static str,
    evidence_source:&'static str, status:&'static str, hardware_qualified:bool,
    draft:&'a Draft,
}
fn encode(draft:&Draft,target:&str)->Result<String,serde_json::Error> {
    serde_json::to_string_pretty(&Record{schema_version:2,selected_target:target,ide_version:crate::project::IDE_VERSION,
        rustpic_version:rustpic::VERSION,evidence_source:"operator_entered_unverified",
        status:draft.status(),hardware_qualified:false,draft})
}
fn field(ui:&mut egui::Ui,label:&str,value:&mut String) {
    ui.label(label);
    ui.add(egui::TextEdit::singleline(value).char_limit(MAX_TEXT).desired_width(f32::INFINITY));
}
#[derive(Default)]
struct Session { draft:Draft, confirm_clear:bool, message:String }
pub struct View {
    selected:String,
    sessions:std::collections::BTreeMap<String,Session>,
}
impl Default for View {
    fn default()->Self { Self { selected:DEFAULT_TARGET.into(),sessions:Default::default() } }
}
impl View {
    fn session(&mut self)->&mut Session {self.sessions.entry(self.selected.clone()).or_default()}
    pub fn ui(&mut self,ui:&mut egui::Ui,tr:bool,build:Option<&rustpic::Build>) {
        let t=|en,tr_text|crate::loc(tr,en,tr_text);
        ui.heading(t("PIC device bench profiles","PIC cihaz deney profilleri"));
        ui.horizontal_wrapped(|ui|{
            egui::ComboBox::from_id_salt("bench_target").selected_text(self.selected.to_ascii_uppercase()).show_ui(ui,|ui|{
                for d in rustpic::DEVICES.iter() {ui.selectable_value(&mut self.selected,d.id.to_owned(),d.id.to_ascii_uppercase());}
            });
            if let Some(b)=build.filter(|b|rustpic::device_info(&b.target).is_some()) {
                if ui.button(t("Select current build target","Son derlemenin hedefini seç")).clicked(){self.selected=b.target.clone();}
            }
        });
        let Some(d)=rustpic::device_info(&self.selected) else {return};
        ui.monospace(format!("{} · {} flash words · {} RAM bytes · GPIO {}",d.id.to_ascii_uppercase(),d.flash_words,d.ram_bytes,d.gpio_pin()));
        ui.label(if d.port_d {t("PORTD available in compiler profile","Derleyici profilinde PORTD mevcut")} else {t("PORTD not available; GPIO helper uses RB0","PORTD yok; GPIO yardımcısı RB0 kullanır")});
        ui.label(if d.legacy {t("Classic F87xA configuration layout","Klasik F87xA konfigürasyon düzeni")} else {t("F88x configuration layout","F88x konfigürasyon düzeni")});
        ui.horizontal_wrapped(|ui|{for (address,value) in d.config(){ui.monospace(format!("CONFIG 0x{address:04X} = 0x{value:04X}"));}});
        ui.weak(t("Compiler profile only, not an electrical pinout or physical qualification. Consult the exact device/package datasheet.",
            "Yalnızca derleyici profili; elektriksel pin dizilimi veya fiziksel yeterlilik değildir. Kesin cihaz/paket veri sayfasını kontrol et."));
        egui::CollapsingHeader::new(t("Profile overview","Profil özeti")).id_salt("bench_profile_overview").show(ui,|ui|{
            egui::Grid::new("bench_profile_matrix").striped(true).num_columns(4).show(ui,|ui|{
                for label in [t("Target","Hedef"),"Flash","GPIO",t("Local records","Yerel kayıtlar")]{ui.strong(label);}ui.end_row();
                for d in rustpic::DEVICES.iter() {
                    ui.monospace(d.id);ui.label(d.flash_words.to_string());ui.label(d.gpio_pin());
                    let count=self.sessions.get(d.id).map(|s|s.draft.trials.iter().filter(|r|r.recorded()).count()).unwrap_or(0);
                    ui.label(format!("{count}/3"));ui.end_row();
                }
            });
            ui.weak(t("Record counts are not verified device support.","Kayıt sayıları doğrulanmış cihaz desteği değildir."));
        });
        ui.separator();
        let selected=self.selected.clone();
        self.session().ui(ui,tr,build,&selected);
    }
}
impl Session {
    fn ui(&mut self,ui:&mut egui::Ui,tr:bool,build:Option<&rustpic::Build>,target:&str) {
        let t=|en,tr_text|crate::loc(tr,en,tr_text);
        ui.heading(t("PIC Bench Studio","PIC fiziksel deney stüdyosu"));
        ui.label(t("Record observations from an isolated, low-energy bench. This panel never programs, powers or opens a device. All evidence is operator-entered and requires independent review.",
            "İzole, düşük enerjili deney düzeneğindeki gözlemleri kaydet. Bu panel cihaz programlamaz, beslemez veya açmaz. Kanıtların tamamı operatör beyanıdır ve bağımsız inceleme gerektirir."));
        ui.small(t("Draft stays in memory until you export or copy it. Free-text fields may contain personal data; use non-identifying evidence references and review before sharing.",
            "Taslak dışa aktarılana veya kopyalanana kadar bellekte kalır. Serbest metin kişisel veri içerebilir; kimlik içermeyen kanıt referansları kullan ve paylaşmadan önce incele."));
        let available=build.filter(|b|b.target==target);
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(available.is_some() && !self.draft.any_trial(),egui::Button::new(t("Capture latest matching build","Son eşleşen derlemeyi al"))).clicked() {
                self.draft.snapshot=available.and_then(|b|Snapshot::capture(b,target));
                self.message.clear();
            }
            ui.checkbox(&mut self.confirm_clear,t("Confirm reset","Sıfırlamayı onayla"));
            if ui.add_enabled(self.confirm_clear,egui::Button::new(t("Clear draft","Taslağı sil"))).clicked() {
                self.draft=Draft::default();self.confirm_clear=false;self.message.clear();
            }
        });
        if let Some(s)=&self.draft.snapshot {
            ui.monospace(format!("{} · {} Hz · {} words · {} bytes",s.target,s.clock_hz,s.words,s.hex_bytes));
            ui.monospace(&s.hex_sha256);
            ui.monospace(format!("{} / {} flash words · {} RAM bytes · GPIO {}",s.words,s.flash_words,s.ram_bytes,s.gpio_pin));
            ui.small(t("SHA-256 covers the captured in-memory HEX bytes; it is not a readback hash. Compare with the exact file used at the bench.",
                "SHA-256 bellekte alınan HEX baytlarını kapsar; cihazdan okuma özeti değildir. Deneyde kullanılan dosyayla karşılaştır."));
            let matches=available.and_then(|b|Snapshot::capture(b,target)).as_ref()==Some(s);
            if !matches {ui.colored_label(ui.visuals().warn_fg_color,t("Latest build is absent or different. This is a historical snapshot, not fresh programming approval.",
                "Son derleme yok veya farklı. Bu tarihsel bir anlık kayıttır; güncel programlama onayı değildir."));}
        } else {ui.weak(t("Build firmware for the selected target first and capture the snapshot.","Önce seçilen hedef için firmware derle ve anlık kaydı al."));}
        ui.separator();
        let locked=self.draft.any_trial();
        ui.add_enabled_ui(!locked,|ui|{
            egui::ComboBox::from_id_salt(("bench_experiment",target)).selected_text(self.draft.experiment.label(tr)).show_ui(ui,|ui|{
                for e in Experiment::ALL {ui.selectable_value(&mut self.draft.experiment,e,e.label(tr));}
            });
            field(ui,t("Test date / time (operator entry)","Test tarihi / saati (operatör girişi)"),&mut self.draft.date);
            field(ui,t("Board / exact target (no serial number needed)","Kart / kesin hedef (seri numarası gerekmez)"),&mut self.draft.board);
            field(ui,t("Programmer model / firmware","Programlayıcı modeli / firmware"),&mut self.draft.programmer);
            field(ui,t("IPE version","IPE sürümü"),&mut self.draft.ipe_version);
            field(ui,t("Configuration, measured supply and setup","Konfigürasyon, ölçülen besleme ve düzenek"),&mut self.draft.config_and_supply);
            field(ui,t("Expected behavior and tolerances","Beklenen davranış ve toleranslar"),&mut self.draft.expected);
            field(ui,t("Instrument / settings","Ölçüm cihazı / ayarlar"),&mut self.draft.instrument);
        });
        if locked {ui.weak(t("Setup locked while trials contain data. Clear draft to change setup; export first if needed.",
            "Deney tekrarlarında veri varken düzenek kilitli. Değiştirmek için taslağı temizle; gerekiyorsa önce dışa aktar."));}
        ui.label(self.draft.experiment.prompt(tr));
        let ready=self.draft.metadata_complete();
        ui.add_enabled_ui(ready,|ui|{
            for (i,trial) in self.draft.trials.iter_mut().enumerate() {
                egui::CollapsingHeader::new(format!("{} {} · {}",t("Trial","Tekrar"),i+1,trial.outcome.label(tr)))
                    .id_salt(("bench_trial",target,i)).default_open(i==0).show(ui,|ui|{
                    egui::ComboBox::from_id_salt(("bench_outcome",target,i)).selected_text(trial.outcome.label(tr)).show_ui(ui,|ui|{
                        for state in [Outcome::NotRecorded,Outcome::ObservedPass,Outcome::Fail,Outcome::Blocked] {
                            ui.selectable_value(&mut trial.outcome,state,state.label(tr));
                        }
                    });
                    ui.checkbox(&mut trial.wiring_reviewed,t("Isolated supply/wiring reviewed","İzole besleme ve bağlantılar incelendi"));
                    ui.checkbox(&mut trial.matching_hex_reviewed,t("Actual programmed HEX matches captured hash","Programlanan HEX alınan özetle eşleşiyor"));
                    ui.checkbox(&mut trial.identity_before_after,t("Device identity checked before and after","Cihaz kimliği önce ve sonra kontrol edildi"));
                    ui.checkbox(&mut trial.program_success,t("Explicit programming success observed","Açık programlama başarısı gözlendi"));
                    ui.checkbox(&mut trial.independent_verify,t("Independent verify observed","Bağımsız doğrulama gözlendi"));
                    field(ui,t("Observed measurement / failure reason","Gözlenen ölçüm / hata nedeni"),&mut trial.observed);
                    field(ui,t("Evidence reference (trace/log/photo ID, not contents)","Kanıt referansı (iz/kayıt/fotoğraf kimliği, içerik değil)"),&mut trial.evidence_ref);
                    if ui.small_button(t("Clear this trial","Bu tekrarı temizle")).clicked(){*trial=Trial::default();}
                    if trial.outcome==Outcome::ObservedPass && !trial.complete_pass() {
                        ui.colored_label(ui.visuals().warn_fg_color,t("Pass record incomplete; all checks, measurement and reference are required.","Başarı kaydı eksik; tüm kontroller, ölçüm ve referans gerekli."));
                    }
                });
            }
        });
        if !ready {ui.weak(t("Complete snapshot and setup fields to enter trials.","Tekrarları girmek için anlık kayıt ve düzenek alanlarını tamamla."));}
        ui.separator();
        let recorded=self.draft.trials.iter().filter(|r|r.recorded()).count();
        ui.label(format!("{}: {recorded}/3",t("Complete records","Tam kayıt")));
        ui.label(match self.draft.status(){
            "three_operator_reported_passes_review_required"=>t("Three operator-reported passes; independent review required.","Üç operatör başarısı bildirildi; bağımsız inceleme gerekli."),
            "operator_reported_failure"=>t("Failure reported; stop and inspect.","Hata bildirildi; dur ve incele."),
            "operator_reported_blocked"=>t("Blocked; resolve the cause before another attempt.","Engellendi; yeni denemeden önce nedeni çöz."),
            _=>t("Evidence incomplete","Kanıt eksik"),
        });
        ui.strong(t("Hardware qualification: NOT ESTABLISHED","Fiziksel yeterlilik: KANITLANMADI"));
        ui.horizontal_wrapped(|ui|{
            if ui.button(t("Copy evidence JSON","Kanıt JSON'unu kopyala")).clicked(){
                match encode(&self.draft,target){Ok(s)=>ui.ctx().copy_text(s),Err(e)=>self.message=e.to_string()}
            }
            if ui.button(t("Export new evidence file","Yeni kanıt dosyası oluştur")).clicked(){
                if let Some(path)=rfd::FileDialog::new().add_filter("JSON",&["json"]).set_file_name(format!("TRS-{}-Bench.json",target)).save_file(){
                    let result=(||->Result<(),String>{
                        let json=encode(&self.draft,target).map_err(|e|e.to_string())?;
                        let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
                        file.write_all(json.as_bytes()).map_err(|e|e.to_string())
                    })();
                    self.message=match result {Ok(())=>t("Evidence file created.","Kanıt dosyası oluşturuldu.").into(),
                        Err(e)=>format!("{}: {e}",t("Export failed (existing files are never overwritten)","Dışa aktarma başarısız (mevcut dosyaların üzerine yazılmaz)"))};
                }
            }
        });
        ui.label(&self.message);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot()->Snapshot {
        let b=rustpic::build("fn main(){gpio_high();loop{}}",DEFAULT_TARGET,rustpic::CLOCK_HZ).unwrap();
        let a=Snapshot::capture(&b,DEFAULT_TARGET).unwrap();
        assert_eq!(a.hex_sha256.len(),64);
        assert_eq!(a.hex_sha256,format!("{:x}",Sha256::digest(b.hex.as_bytes())));
        assert_eq!(a,Snapshot::capture(&b,DEFAULT_TARGET).unwrap());
        let other=rustpic::build("fn main(){gpio_high();loop{}}","pic16f877a",rustpic::CLOCK_HZ).unwrap();
        assert!(Snapshot::capture(&other,DEFAULT_TARGET).is_none());
        assert!(Snapshot::capture(&other,"pic16f877a").is_some());a
    }
    fn pass()->Trial { Trial{outcome:Outcome::ObservedPass,wiring_reviewed:true,matching_hex_reviewed:true,
        identity_before_after:true,program_success:true,independent_verify:true,observed:"500 ms".into(),evidence_ref:"trace-01".into()} }
    fn draft()->Draft { Draft{snapshot:Some(snapshot()),date:"test date".into(),board:"F887 fixture".into(),
        programmer:"test tool".into(),ipe_version:"test IPE".into(),config_and_supply:"isolated fixture".into(),
        expected:"500 ms".into(),instrument:"test scope".into(),trials:[pass(),pass(),pass()],..Default::default()} }
    #[test] fn capture_only_named_target(){let _=snapshot();}
    #[test] fn three_passes_still_not_qualification(){
        let d=draft();assert_eq!(d.status(),"three_operator_reported_passes_review_required");
        let json:serde_json::Value=serde_json::from_str(&encode(&d,DEFAULT_TARGET).unwrap()).unwrap();
        assert_eq!(json["hardware_qualified"],false);assert_eq!(json["evidence_source"],"operator_entered_unverified");
    }
    #[test] fn missing_verify_or_evidence_blocks_pass(){
        let mut d=draft();d.trials[0].independent_verify=false;assert_eq!(d.status(),"incomplete");
        d.trials[0]=pass();d.trials[0].evidence_ref.clear();assert_eq!(d.status(),"incomplete");
        d.trials[0]=pass();d.trials[0].matching_hex_reviewed=false;assert_eq!(d.status(),"incomplete");
    }
    #[test] fn failure_and_blocked_take_precedence(){
        let mut d=draft();d.trials[1].outcome=Outcome::Blocked;assert_eq!(d.status(),"operator_reported_blocked");
        d.trials[2].outcome=Outcome::Fail;assert_eq!(d.status(),"operator_reported_failure");
        assert_eq!(Draft::default().status(),"incomplete");
    }
    #[test] fn all_nine_profiles_capture_exact_metadata() {
        for d in rustpic::DEVICES.iter() {
            let b=rustpic::build("fn main(){gpio_high();loop{}}",d.id,rustpic::CLOCK_HZ).unwrap();
            let s=Snapshot::capture(&b,d.id).unwrap();
            assert_eq!(s.target,d.id);assert_eq!(s.flash_words,d.flash_words);assert_eq!(s.ram_bytes,d.ram_bytes);
            assert_eq!(s.configuration_words,d.config());assert_eq!(s.gpio_pin,d.gpio_pin());
            assert!(Snapshot::capture(&b,"pic18f4550").is_none());
            for other in rustpic::DEVICES.iter().filter(|x|x.id!=d.id){assert!(Snapshot::capture(&b,other.id).is_none());}
        }
    }
    #[test] fn profile_sessions_are_isolated() {
        let mut view=View::default();
        view.session().draft.expected="F887 fixture".into();
        view.selected="pic16f877a".into();assert!(view.session().draft.expected.is_empty());
        view.session().draft.expected="F877A fixture".into();
        view.selected=DEFAULT_TARGET.into();assert_eq!(view.session().draft.expected,"F887 fixture");
        view.selected="pic16f877a".into();assert_eq!(view.session().draft.expected,"F877A fixture");
    }
    #[test] fn partial_trial_locks_setup(){
        let mut d=Draft::default();assert!(!d.any_trial());d.trials[0].observed="partial".into();assert!(d.any_trial());
    }
}
