//! Programmer event polling and hardware authorization window. False prevents later optional window rendering in this frame.
use super::*;

impl Ide{
    pub(super) fn poll_programmer_job(&mut self,ctx:&egui::Context){
        if self.suite.programming.program_job.is_some(){
            let mut finished=None;
            if let Some(job)=&self.suite.programming.program_job{while let Some(event)=job.poll(){match event{programmer::Event::Progress(msg)=>{self.suite.programming.program_log.push_str(&msg);self.suite.programming.program_log.push('\n');},programmer::Event::Live(s)=>{self.suite.programming.program_live=s;},programmer::Event::Phase(p,passed)=>{if let Some(s)=&mut self.suite.programming.program_dashboard{s.phase(p,passed);}},programmer::Event::Evidence(e)=>{match e{programmer::Evidence::MemoryRead(image)=>{self.suite.programming.program_readback=Some(image);self.suite.programming.program_memory_page=0;},other=>{if let Some(s)=&mut self.suite.programming.program_dashboard{s.evidence(other);}}}},programmer::Event::Done(report)=>{finished=Some(report);break;}}}}
            if let Some(report)=finished{if let Some(s)=&mut self.suite.programming.program_dashboard{s.finish(&report);}self.suite.programming.program_live.clear();self.settings.program_history.push(memory_tools::History::new(&report,&self.selected_target));if self.settings.program_history.len()>100{let excess=self.settings.program_history.len()-100;self.settings.program_history.drain(..excess);}self.suite.programming.program_log=report.log.clone();self.suite.programming.program_report=Some(report);self.suite.programming.program_job=None;self.suite.programming.program_runtime=false;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}
        }
    }

    pub(super) fn programmer_window(&mut self,ctx:&egui::Context)->bool{
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.suite.programming.programmer && !avr::is_avr(&self.selected_target){
            let mut open=true;let mut choose=false;let mut scan=false;let mut run=None;let mut save_report=false;let mut save_backup=false;let mut rebuild=false;let mut requested_mode=self.suite.programming.firmware_only;
            let busy=self.suite.programming.program_job.is_some();
            let output=self.artifact.as_ref().and_then(|a|a.output.as_ref().map(|p|(a.build.target.clone(),p.clone(),a.build.hex.clone())));
            let firmware_only=self.firmware_only_active();
            let hardware_electrical=if firmware_only{true}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.programming.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty(),Err(_)=>false},None=>true}};
            let hardware_ready=if firmware_only{self.firmware_only_ready()}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.as_ref()==Some(&b))&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.programming.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.is_none()),Err(_)=>false},None=>true}};
            let mut assembly_ready=true;
            let ready=hardware_ready&&output.as_ref().is_some_and(|(target,path,hex)|target==&self.selected_target&&fs::read_to_string(path).ok().as_deref()==Some(hex.as_str())&&programmer::validate_hex(hex,target).is_ok());
            crate::workbench_style::window(ctx, t("Device programmer","Cihaz programlayıcı")).open(&mut open).default_width(720.0).show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{ui.heading(self.selected_target.to_uppercase());ui.separator();ui.label(&self.suite.programming.tool);});
                if (busy||self.suite.programming.program_report.is_some())&&self.suite.programming.program_dashboard.is_some(){
                    if let Some(s)=&self.suite.programming.program_dashboard{programmer_dashboard::show(ui,s,self.suite.programming.program_report.as_ref(),self.suite.programming.program_runtime,tr);}
                    if let Some(report)=&self.suite.programming.program_report{
                        if report.ok&&matches!(report.mode,programmer::Mode::Program|programmer::Mode::Verify){ui.checkbox(&mut self.suite.programming.program_runtime,t("Operator observed expected physical behavior (not measured by IDE)","Beklenen fiziksel davranışı gözlemledim (IDE ölçümü değildir)"));}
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
                    if requested_mode!=self.suite.programming.firmware_only||rebuild{return;}
                }
                ui.heading(t("Safe programming session","Güvenli programlama oturumu"));
                ui.label(t("External 5 V recommended. PICkit 3 power for isolated low-current target only. Never power from two sources. Close MPLAB IPE/IDE before connecting. Tool firmware may be updated by Microchip during connection; no automatic RS Code retry.","Harici 5 V önerilir. PICkit 3 beslemesi yalnız izole düşük akımlı hedef içindir. İki kaynaktan besleme yapma. MPLAB IPE/IDE'yi kapat. Microchip bağlantıda programlayıcı firmware'ini güncelleyebilir; RS Code otomatik tekrar denemez."));
                ui.add_enabled_ui(!busy,|ui|{
                    ui.label(t("1 / Installed IPECMD","1 / Kurulu IPECMD"));
                    ui.collapsing(t("Tool compatibility","Araç uyumluluğu"), |ui| {ui.small(t("PICkit 3: MPLAB X IPE 3.10–6.20; capabilities detected from installed help. Standalone PICkit 3 Programmer v3.10 is a different application.","PICkit 3: MPLAB X IPE 3.10–6.20; yetenekler kurulu CLI yardımından belirlenir. Bağımsız PICkit 3 Programmer v3.10 farklı bir uygulamadır."));});
                    ui.horizontal(|ui|{if ui.text_edit_singleline(&mut self.suite.programming.ipe_path).changed(){self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}if ui.button(t("Choose","Seç")).clicked(){choose=true;}if ui.button(t("Find installations","Kurulumları bul")).clicked(){scan=true;}});
                    for p in &self.suite.programming.program_paths{if ui.selectable_label(self.suite.programming.ipe_path==p.to_string_lossy(),p.display().to_string()).clicked(){self.suite.programming.ipe_path=p.display().to_string();self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}}
                    egui::ComboBox::from_id_salt("programmer_tool").selected_text(&self.suite.programming.tool).show_ui(ui,|ui|{for tool in ["PK3","PK4","PK5"]{if ui.selectable_value(&mut self.suite.programming.tool,tool.into(),tool).changed(){self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}}});
                    ui.label(format!("{} · {}",self.selected_target.to_uppercase(),self.suite.programming.tool));
                    if ui.add_enabled(!self.suite.programming.ipe_path.is_empty(),egui::Button::new(t("Discover USB programmer (no target access)","USB programlayıcıyı tara (hedefe erişmez)"))).clicked(){run=Some(programmer::Mode::Discover);}
                    ui.separator();ui.strong(t("2 / Power management and electrical check","2 / Besleme yönetimi ve elektrik kontrolü"));
                    let old_power=self.suite.programming.program_tool_power;
                    ui.horizontal_wrapped(|ui|{
                        ui.radio_value(&mut self.suite.programming.program_tool_power,false,t("External regulated 5 V","Harici regüle 5 V"));
                        ui.radio_value(&mut self.suite.programming.program_tool_power,true,t("PICkit 3 target power","PICkit 3 hedef beslemesi"));
                    });
                    if old_power!=self.suite.programming.program_tool_power{
                        self.suite.programming.program_voltage.clear();self.suite.programming.program_wiring=false;self.suite.programming.program_low_load=false;self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;
                    }
                    if self.suite.programming.program_tool_power{
                        ui.colored_label(Color32::YELLOW,t("PICkit 3 maximum 30 mA; RS Code isolated target policy <=20 mA. No LCD/backlight, motor or external supply.","PICkit 3 en çok 30 mA; RS Code izole hedef politikası <=20 mA. LCD/arka ışık, motor veya harici kaynak bağlama."));
                        ui.horizontal(|ui|{ui.label(t("Requested VDD (V)","İstenen VDD (V)"));if ui.text_edit_singleline(&mut self.suite.programming.program_setpoint).changed(){self.suite.programming.program_voltage.clear();self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}});
                        ui.small(t("4.75–5.00 V setpoint; not measured voltage. Probe power may stop after IPECMD exits.","4,75–5,00 V ayar değeri; ölçüm değildir. IPECMD kapanınca besleme kesilebilir."));
                        if ui.checkbox(&mut self.suite.programming.program_low_load,t("Isolated target, load known <=20 mA; all other power sources disconnected","İzole hedef, yükün <=20 mA olduğu doğrulandı; diğer güç kaynakları ayrıldı")).changed(){self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}
                    }
                    ui.horizontal(|ui|{ui.label(if self.suite.programming.program_tool_power{t("Measured VDD (V), optional","Ölçülen VDD (V), isteğe bağlı")}else{t("Measured VDD (V), required","Ölçülen VDD (V), zorunlu")});if ui.text_edit_singleline(&mut self.suite.programming.program_voltage).changed(){self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}});
                    if ui.checkbox(&mut self.suite.programming.program_wiring,t("Only selected supply, common ground, correct VPP/PGC/PGD, no conflicting client","Yalnız seçili besleme, ortak GND, doğru VPP/PGC/PGD, başka programlayıcı istemcisi kapalı")).changed(){self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}
                    if self.suite.programming.program_tool_power{
                        ui.small(t("IPECMD/PICkit manages voltage protection for every target operation. Leave manual reading blank if unavailable. Reported faults block success; no independent numeric measurement is implied.","Her hedef işleminde IPECMD/PICkit gerilim koruması kullanılır. Ölçümün yoksa manuel alanı boş bırak. Bildirilen hatalar başarıyı engeller; bağımsız sayısal ölçüm varsayılmaz."));
                    }else{ui.small(t("External supply: measured 4.75–5.25 V required. Never enter guessed voltage.","Harici besleme: ölçülen 4,75–5,25 V zorunlu. Tahmini voltaj girme."));}
                    // Preserve main's five physical ICSP confirmations for modeled
                    // projects without weakening the explicit firmware-only path.
                    if !firmware_only {
                        if let Some(board)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()){
                            let context=format!("{:?}|{}|{}|{}|{}|{}|{}|{}",self.project.as_ref().map(|p|&p.path),self.selected_target,self.suite.programming.tool,self.suite.programming.program_tool_power,self.suite.programming.program_setpoint,self.suite.programming.ipe_path,self.suite.programming.program_voltage,self.suite.programming.program_wiring);
                            ui.push_id("programming_assembly",|ui|{
                                ui.collapsing(t("ICSP connection checklist","ICSP bağlantı kontrol listesi"),|ui|{
                                    assembly_ready=self.suite.programming.wiring_guide.programming(ui,board,&context,tr);
                                });
                                // The checklist must be visibly evaluated this frame.
                                // A collapsed checklist cannot authorize a write.
                            });
                            if !self.suite.programming.wiring_guide.confirmations_ready(board,&context){assembly_ready=false;}
                            if !assembly_ready{self.suite.programming.confirm_program=false;self.lab.erase_confirm=false;ui.colored_label(Color32::YELLOW,t("Complete all five ICSP confirmations before target operations.","Hedef işlemlerinden önce beş ICSP bağlantı onayını tamamla."));}
                        }
                    }else{
                        self.suite.programming.wiring_guide.reset_confirmations();
                    }
                    let check=|mode|programmer::electrical_check(&programmer::Request{exe:PathBuf::new(),tool:self.suite.programming.tool.clone(),target:self.selected_target.clone(),mode,hex:None,voltage:self.suite.programming.program_voltage.clone(),tool_power:self.suite.programming.program_tool_power,setpoint:self.suite.programming.program_setpoint.clone(),low_load:self.suite.programming.program_low_load,wiring:self.suite.programming.program_wiring,confirmed:false,release:false,experimental_id:false}).is_ok();
                    let base=!self.suite.programming.ipe_path.is_empty()&&rustpic::device_info(&self.selected_target).is_some();
                    let enabled=base&&assembly_ready&&hardware_electrical&&check(programmer::Mode::Program);
                    if ui.add_enabled(base&&hardware_electrical&&check(programmer::Mode::Diagnose),egui::Button::new(t("Diagnose / read physical Device ID","Teşhis / fiziksel Device ID oku"))).clicked(){run=Some(programmer::Mode::Diagnose);}
                    ui.separator();ui.strong(t("3 / Firmware & authorization","3 / Firmware ve onay"));
                    if !hardware_ready{ui.colored_label(Color32::LIGHT_RED,if firmware_only{t("Build current project in firmware-only mode.","Güncel projeyi yalnız firmware modunda derle.")}else{t("Hardware model changed, invalid, or incompatible with selected power. Save model and rebuild F5, or explicitly select firmware-only mode.","Donanım modeli değişti, geçersiz veya beslemeyle uyumsuz. Şemayı kaydet ve F5 ile derle ya da açıkça yalnız firmware modunu seç.")});}
                    if let Some((target,path,_))=&output{ui.label(format!("{} | {}",target.to_uppercase(),path.display()));}
                    ui.colored_label(if ready{Color32::LIGHT_GREEN}else{Color32::YELLOW},if ready{t("Fresh native HEX passed checksum, bounds and config checks","Güncel HEX checksum, adres ve config denetiminden geçti")}else{t("Build F5 / export fresh HEX before writing","Yazmadan önce F5 ile derle / güncel HEX dışa aktar")});
                    ui.checkbox(&mut self.suite.programming.program_release,t("Request release from reset on verification (-OL); only with safe loads","Doğrulamada resetten çıkar (-OL); yalnız güvenli yüklerle"));
                    ui.collapsing(t("Advanced / experimental programming","Gelişmiş / deneysel programlama"),|ui|{
                        if ui.checkbox(&mut self.suite.programming.experimental_id,t("Attempt once if physical ID reads 0x0000 or 0x3FFF","Fiziksel ID 0x0000 veya 0x3FFF ise bir kez yazmayı dene")).changed(){self.suite.programming.confirm_program=false;}
                        if self.suite.programming.experimental_id{ui.colored_label(Color32::YELLOW,t("Only for a physically checked, isolated, known model and healthy target. Never use on a hot or suspected shorted device. Wrong model, supply faults and other errors still block. Identity remains unverified; no success claim or reset release without identity.","Yalnız fiziksel modeli doğrulanmış, izole ve sağlıklı hedefte kullan. Isınan veya kısa devre şüpheli hedefte kullanma. Yanlış model, besleme ve diğer hatalar yine engellenir. Kimlik doğrulanmamış kalır; kimlik yoksa başarı veya resetten çıkarma yok."));}
                    });
                    ui.checkbox(&mut self.suite.programming.confirm_program,if self.suite.programming.experimental_id{t("I verified the physical model, isolated healthy target and accept experimental write/erase risk","Fiziksel modeli, izole sağlıklı hedefi doğruladım; deneysel yazma/silme riskini kabul ediyorum")}else{t("Authorize program (may erase previous firmware/EEPROM)","Programlamayı onaylıyorum (önceki firmware/EEPROM silinebilir)")});
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(enabled&&ready&&self.suite.programming.confirm_program,egui::Button::new(if self.suite.programming.experimental_id{t("Experimental program attempt","Deneysel programlama denemesi")}else{t("Program + independent verify","Programla + bağımsız doğrula")})).clicked(){run=Some(programmer::Mode::Program);}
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
                if let Some(report)=&self.suite.programming.program_report{
                    if self.suite.programming.program_dashboard.is_none(){ui.colored_label(if report.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},localization::message(&report.summary,tr));}
                    if let Some((_,target_log))=report.log.split_once("=== Read physical Device ID"){show_program_diagnostics(ui,target_log,tr);}
                    else if !report.ok{ui.small(t("Target telemetry unavailable; inspect session result.","Hedef ölçümü yok; oturum sonucunu incele."));}
                }
                if let Some(image)=&self.suite.programming.program_readback{
                    ui.collapsing(t("Memory viewer / readback","Bellek görüntüleyicisi / okunan yedek"),|ui|{
                        ui.label(format!("{} | {} {}",image.target.to_uppercase(),image.bytes.len(),t("address bytes","adres baytı")));
                        ui.small(t("Readback snapshot, not live memory. Unreported addresses are not assumed blank.","Okuma anındaki kopya, canlı bellek değil. Bildirilmeyen adresler boş varsayılmaz."));
                        if ui.button(t("Export original readback HEX (new file)","Orijinal HEX yedeğini dışa aktar (yeni dosya)")).clicked(){save_backup=true;}
                        let rows:Vec<_>=image.bytes.keys().map(|a|a/2).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                        let pages=rows.len().div_ceil(64).max(1);self.suite.programming.program_memory_page=self.suite.programming.program_memory_page.min(pages-1);
                        ui.horizontal(|ui|{if ui.add_enabled(self.suite.programming.program_memory_page>0,egui::Button::new("◀")).clicked(){self.suite.programming.program_memory_page-=1;}ui.label(format!("{} / {}",self.suite.programming.program_memory_page+1,pages));if ui.add_enabled(self.suite.programming.program_memory_page+1<pages,egui::Button::new("▶")).clicked(){self.suite.programming.program_memory_page+=1;}});
                        egui::ScrollArea::vertical().id_salt("readback_memory").max_height(240.).show(ui,|ui|{egui::Grid::new("readback_words").striped(true).show(ui,|ui|{
                            ui.strong(t("Word address","Sözcük adresi"));ui.strong(t("Raw word","Ham sözcük"));ui.end_row();
                            for a in rows.iter().skip(self.suite.programming.program_memory_page*64).take(64){ui.monospace(format!("0x{a:04X}"));ui.monospace(image.word(*a).map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into()));ui.end_row();}
                        });});
                    });
                }
                ui.collapsing(t("Configuration words / offline draft","Yapılandırma sözcükleri / çevrimdışı taslak"),|ui|{
                    if let Some(dev)=rustpic::device_info(&self.selected_target){
                        for (addr,value) in dev.config(){let read=self.suite.programming.program_readback.as_ref().filter(|i|i.target==self.selected_target).and_then(|i|i.word(addr as u32));ui.monospace(format!("0x{addr:04X} | {} 0x{value:04X} | {} {}",t("Compiler","Derleyici"),t("Readback","Okunan"),read.map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into())));}
                        ui.label(t("Draft raw 14-bit word (hex, analysis only)","Taslak ham 14 bit sözcük (hex, yalnız analiz)"));
                        ui.text_edit_singleline(&mut self.suite.programming.program_config_draft);
                        if let Ok(v)=u16::from_str_radix(self.suite.programming.program_config_draft.trim().trim_start_matches("0x"),16){if v<=0x3fff{ui.monospace(format!("{v:014b}"));ui.small(t("Draft does not change the compiler or hardware.","Taslak derleyiciyi veya donanımı değiştirmez."));}else{ui.colored_label(Color32::LIGHT_RED,t("Outside 14-bit range","14 bit aralığı dışında"));}}
                        ui.small(t("Device-specific fuse editing and hardware writes are not qualified; compiler safety profile remains enforced.","Cihaza özgü fuse düzenleme ve donanıma yazma doğrulanmadı; derleyicinin güvenli profili korunuyor."));
                    }
                });
                ui.collapsing(t("Session history (local, last 100)","Oturum geçmişi (yerel, son 100)"),|ui|{
                    let history=&self.settings.program_history;
                    let ok=history.iter().filter(|x|x.ok).count();ui.label(format!("{}: {} | {}: {ok} | {}: {}",t("Total","Toplam"),history.len(),t("Successful","Başarılı"),t("Unsuccessful","Başarısız"),history.len()-ok));
                    egui::ScrollArea::vertical().id_salt("program_history").max_height(200.).show(ui,|ui|{for x in history.iter().rev(){ui.horizontal_wrapped(|ui|{ui.colored_label(if x.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},format!("{} · {}",x.target.to_uppercase(),localization::message(&x.mode,tr)));ui.small(format!("{:.1} s | UTC epoch {}",x.seconds,x.epoch));});ui.small(localization::message(&x.summary,tr));ui.separator();}});
                    if ui.button(t("Copy history as JSON","Geçmişi JSON olarak kopyala")).clicked(){if let Ok(s)=serde_json::to_string_pretty(history){ui.ctx().copy_text(s);}}
                });
                if busy&&!self.suite.programming.program_live.is_empty(){egui::CollapsingHeader::new(t("Live tool output (when flushed)","Canlı araç çıktısı (yazıldıkça)")).default_open(true).show(ui,|ui|{egui::ScrollArea::vertical().id_salt("live_ipe").max_height(180.).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::message(&self.suite.programming.program_live,tr));});});}
                ui.collapsing(t("Analyze external MPLAB log (offline)","Harici MPLAB logunu analiz et (çevrimdışı)"),|ui|{
                    ui.add(egui::TextEdit::multiline(&mut self.suite.programming.program_pasted_log).desired_rows(4).hint_text(t("Paste Microchip log here","Microchip logunu buraya yapıştır")));
                    show_program_diagnostics(ui,&self.suite.programming.program_pasted_log,tr);
                });
                egui::CollapsingHeader::new(t("Detailed session output","Ayrıntılı oturum çıktısı")).default_open(false).show(ui,|ui|{
                    egui::ScrollArea::vertical().id_salt("localized_program_log").max_height(300.0).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::session(&self.suite.programming.program_log,tr));});
                });
                ui.collapsing(t("Raw Microchip / IPECMD technical log","Ham Microchip / IPECMD teknik kaydı"),|ui|{if ui.button(t("Copy raw log","Ham kaydı kopyala")).clicked(){ui.ctx().copy_text(self.suite.programming.program_log.clone());}egui::ScrollArea::vertical().id_salt("raw_program_log").max_height(240.0).show(ui,|ui|{ui.monospace(&self.suite.programming.program_log);});});
            });self.suite.programming.programmer=open||busy;
            if !busy&&requested_mode!=self.suite.programming.firmware_only{self.set_firmware_only(requested_mode);}
            if !busy&&rebuild{self.action(Action::BuildProject);}
            if !open{self.lab.erase_confirm=false;self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.suite.programming.wiring_guide.reset_confirmations();}
            if scan{self.suite.programming.program_paths=programmer::discover_paths();if self.suite.programming.program_paths.is_empty(){self.suite.programming.program_log="No standard installation found. Choose ipecmd.exe manually.".into();}}
            if choose{if let Some(p)=FileDialog::new().add_filter("IPECMD",&["exe"]).pick_file(){self.suite.programming.ipe_path=p.display().to_string();self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;}}
            if save_backup{if let Some(image)=&self.suite.programming.program_readback{if let Some(path)=FileDialog::new().add_filter("Intel HEX",&["hex"]).set_file_name("readback.hex").save_file(){if let Err(e)=image.save_new(&path){self.log(e,true);}else{self.log(t("Readback exported","Bellek yedeği dışa aktarıldı"),false);}}}}
            if save_report{if let Some(report)=&self.suite.programming.program_report{if let Some(p)=FileDialog::new().set_file_name("RS_Programmer_Session.txt").save_file(){let summary=self.suite.programming.program_dashboard.as_ref().map(|s|s.summary(Some(report),self.suite.programming.program_runtime,tr)).unwrap_or_default();let data=format!("{summary}\n\n=== RAW IPECMD LOG ===\n{}\nRuntime observation (manual): {}\n",report.log,self.suite.programming.program_runtime);if let Err(e)=fs::write(p,data){self.log(e.to_string(),true);}}}}
            if let Some(mode)=run{
                if !matches!(mode,programmer::Mode::Discover|programmer::Mode::Diagnose)&&(!assembly_ready||requested_mode!=firmware_only||rebuild){
                    self.log(t("Confirm current wiring and rebuild before target operations","Hedef işlemleri öncesi güncel bağlantıyı doğrula ve yeniden derle"),true);return false;
                }
                let hex=if ready{output.map(|(_,_,hex)|hex)}else{None};
                let confirmed=match mode{programmer::Mode::Program=>self.suite.programming.confirm_program,programmer::Mode::Erase=>self.lab.erase_confirm,_=>false};
                let request=programmer::Request{exe:PathBuf::from(&self.suite.programming.ipe_path),tool:self.suite.programming.tool.clone(),target:self.selected_target.clone(),mode,hex,voltage:self.suite.programming.program_voltage.clone(),tool_power:self.suite.programming.program_tool_power,setpoint:self.suite.programming.program_setpoint.clone(),low_load:self.suite.programming.program_low_load,wiring:self.suite.programming.program_wiring,confirmed,release:self.suite.programming.program_release&&matches!(mode,programmer::Mode::Program|programmer::Mode::Verify),experimental_id:mode==programmer::Mode::Program&&self.suite.programming.experimental_id};
                self.suite.programming.confirm_program=false;self.suite.programming.experimental_id=false;self.lab.erase_confirm=false;self.suite.programming.program_report=None;self.suite.programming.program_log.clear();self.suite.programming.program_runtime=false;
                self.suite.simulation.debug=false;self.suite.simulation.running=false;self.suite.integrations.market=false;self.suite.integrations.assistant=false;
                if mode==programmer::Mode::Read{self.suite.programming.program_readback=None;self.suite.programming.program_memory_page=0;}self.suite.programming.program_live.clear();
                self.suite.programming.program_dashboard=Some(programmer_dashboard::Session::new(&request));
                self.suite.programming.program_job=Some(programmer::start(request));
            }
        }
        true
    }
}
