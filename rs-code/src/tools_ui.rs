//! Editor tooling windows and hardware editor integration.
//! Mechanical extraction; application state remains owned by Ide.
use super::*;

impl Ide{
    pub(super) fn tools_windows(&mut self,ctx:&egui::Context){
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

    pub(super) fn hardware_window(&mut self,ctx:&egui::Context){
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
}
