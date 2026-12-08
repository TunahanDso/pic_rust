//! Existing optional integrations; no new platform or transport.
use super::*;

impl Ide{
    pub(super) fn proteus_window(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;
        let hex=if avr::is_avr(&self.selected_target){self.shell.avr_hex.as_deref().filter(|p|self.shell.avr_content.as_ref().is_some_and(|s|fs::read_to_string(p).ok().as_deref()==Some(s.as_str())))}else{self.artifact.as_ref().and_then(|a|a.output.as_deref().filter(|p|a.build.target==self.selected_target&&fs::read_to_string(p).ok().as_deref()==Some(a.build.hex.as_str())))};
        if let Some((nets,reference))=self.suite.integrations.proteus.show(ctx,self.project.as_ref(),hex,tr){self.suite.simulation.package_view.set_mapping(nets,reference);self.suite.simulation.debug=true;self.suite.simulation.inspector=1;}
    }

    pub(super) fn poll_optional_assistant(&mut self,ctx:&egui::Context){
        if let Some(job)=&self.suite.integrations.ai_job{if let Some(result)=job.poll(){self.suite.integrations.answer=result;self.suite.integrations.ai_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}
    }

    pub(super) fn extension_library_window(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.suite.integrations.market{
            let mut open=true;
            crate::workbench_style::window(ctx, t("RS Extension Library","RS Eklenti Kütüphanesi")).open(&mut open).default_width(680.0).show(ctx,|ui|{
                ui.label(t("Offline curated packages; no remote registry or executable plug-ins.","Çevrimdışı seçilmiş paketler; uzak mağaza veya çalıştırılabilir eklenti yok."));
                ui.add(egui::TextEdit::singleline(&mut self.suite.integrations.market_query).hint_text(t("Search packages","Paket ara")));
                let q=self.suite.integrations.market_query.to_lowercase();
                ui.label(format!("{}: {} | {}: {}",t("Official offline packages","Resmî çevrimdışı paketler"),suite::catalog().len(),t("Installed","Kurulu"),self.settings.extensions.len()));
                if ui.button(t("Manage installed / import local","Kurulu eklentileri yönet / yerel içe aktar")).clicked(){self.extensions_open=true;}
                for p in suite::catalog().into_iter().filter(|p|p.name.to_lowercase().contains(&q)||p.id.contains(&q)){
                    ui.separator();ui.heading(&p.name);ui.small(format!("{} · v{} · {} {}",p.id,p.version,p.snippets.len(),t("snippets","kod parçacığı")));ui.collapsing(t("Contents / examples","İçerik / örnekler"),|ui|{for s in &p.snippets{ui.strong(&s.prefix);ui.small(&s.description);}});
                    let installed=self.settings.extensions.iter().any(|e|e.id==p.id);
                    if ui.add_enabled(!installed,egui::Button::new(if installed{t("Installed","Kurulu")}else{t("Install package","Paketi kur")})).clicked(){self.settings.extensions.push(p);}
                }
                ui.separator();ui.label(t("Theme collection","Tema koleksiyonu"));
                for theme in THEMES{if ui.selectable_value(&mut self.settings.theme,theme,theme.name()).changed(){self.apply_theme(ctx);}}
            });self.suite.integrations.market=open;
        }
    }

    pub(super) fn assistant_window(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.suite.integrations.assistant{
            let mut open=true;let mut ask=false;
            crate::workbench_style::window(ctx, "RS Intelligence").open(&mut open).default_width(660.0).show(ctx,|ui|{
                ui.label(t("Optional Ollama CLI assistant. Requires installed Ollama and a local model. No automatic edits; model output can be wrong. Ollama configuration determines whether a model is local or remote.","İsteğe bağlı Ollama CLI asistanı. Ollama ve yerel model gerekir. Otomatik düzenleme yok; model yanılabilir. Yerel/uzak çalışma Ollama yapılandırmasına bağlıdır."));
                ui.horizontal(|ui|{ui.label("Model");ui.text_edit_singleline(&mut self.suite.integrations.model);});
                ui.checkbox(&mut self.suite.integrations.include_source,t("Include active source in prompt","Aktif kaynağı isteme dahil et"));
                ui.add(egui::TextEdit::multiline(&mut self.suite.integrations.prompt).desired_rows(4).hint_text(t("Ask about PIC code...","PIC kodu hakkında sor...")));
                if ui.add_enabled(self.suite.integrations.ai_job.is_none()&&!self.suite.integrations.prompt.trim().is_empty(),egui::Button::new(t("Ask Ollama","Ollama'ya sor"))).clicked(){ask=true;}
                if self.suite.integrations.ai_job.is_some(){ui.spinner();}
                if ui.button(t("Copy answer","Yanıtı kopyala")).clicked(){ctx.copy_text(self.suite.integrations.answer.clone());}
                egui::ScrollArea::vertical().max_height(350.0).show(ui,|ui|{ui.label(&self.suite.integrations.answer);});
            });self.suite.integrations.assistant=open;
            if ask{
                let model=self.suite.integrations.model.trim().to_owned();
                if model.is_empty()||model.starts_with('-')||model.contains("cloud")||!model.chars().all(|c|c.is_ascii_alphanumeric()||":._/-".contains(c)){self.suite.integrations.answer="Choose a valid local model name".into();}
                else{
                    let code=if self.suite.integrations.include_source{self.active_doc().map(|d|d.text.chars().take(20_000).collect::<String>()).unwrap_or_default()}else{String::new()};
                    let prompt=format!("You are an embedded programming assistant. RustPIC is a limited u8 Rust subset, not rustc. Target {} XT 4MHz. Use explicit u8 bindings, wrapping_add/sub, read_reg/write_reg, literal delay_ms, simple functions. Explain limitations and do not claim hardware verification.\nQuestion: {}\nSource (if opted in):\n{}",self.selected_target,self.suite.integrations.prompt,code);
                    self.suite.integrations.ai_job=Some(suite::start(PathBuf::from("ollama"),vec!["run".into(),model,prompt]));
                }
            }
        }
    }
}
