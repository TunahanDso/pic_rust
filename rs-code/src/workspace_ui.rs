//! Editor workspace, menu, explorer, console and central rendering.
//! Mechanical extraction; application state remains owned by Ide.
use super::*;

impl Ide{
    pub(super) fn menu(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut action=None;let mut theme_changed=false;
        egui::TopBottomPanel::top("menu").show(ctx,|ui|{
            egui::ScrollArea::horizontal().id_salt("main_menu_scroll").show(ui,|ui|{egui::menu::bar(ui,|ui|{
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
            });});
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
                if ui.button(t("Build","Derle")).on_hover_text(if project {"F5"} else {"F7"}).clicked(){
                    action=Some(if project{Action::BuildProject}else{Action::Build});
                }
                if ui.button(t("Simulate","Simüle et")).clicked(){action=Some(Action::Debug);}
                let circuit_available=self.project.as_ref().is_some_and(|p|p.manifest.target=="pic16f887");
                if ui.add_enabled(circuit_available, egui::Button::new(t("Circuit","Devre")))
                    .on_disabled_hover_text(t("Open a PIC16F887 project","Bir PIC16F887 projesi aç")).clicked(){
                    action=Some(Action::Hardware);
                }
                if ui.button(t("Program device","Cihaza yükle")).clicked(){action=Some(Action::Programmer);}
                if tool(ui,Icon::Monitor,t("Serial monitor","Seri monitör"),true){self.lab.open=true;}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if tool(ui,Icon::Search,t("Find command · Ctrl+Shift+P","Komut ara · Ctrl+Shift+P"),true){self.palette=true;self.command_query.clear();}
                });
            });
        });
        if theme_changed{self.apply_theme(ctx);}
        if let Some(a)=action{self.action(a);}
    }
    pub(super) fn sidebar(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        let mut open=None;let mut action=None;
        egui::SidePanel::left("explorer").resizable(true).default_width(245.0).min_width(180.0).show(ctx,|ui|{
            egui::ScrollArea::vertical().id_salt("explorer_body").show(ui,|ui|{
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
                workbench_style::section(ui,t("SOURCE FILES","KAYNAKLAR"));
                egui::ScrollArea::vertical().max_height(280.0).show(ui,|ui|{
                    for path in &self.files{
                        let relative=path.strip_prefix(p.root()).unwrap_or(path).display().to_string();
                        let entry=relative.replace('\\',"/")==p.manifest.entry;
                        if ui.selectable_label(self.active_doc().and_then(|d|d.path.as_ref())==Some(path),format!("{}{}",if entry{"[entry] "}else{"    "},relative)).clicked(){open=Some(path.clone());}
                    }
                });
                ui.collapsing(t("Project structure","Proje yapısı"),|ui|{
                    let manifest=p.path.file_name().unwrap_or_default().to_string_lossy();
                    if ui.small_button(format!("{manifest} · {}",t("settings","ayarlar"))).clicked(){action=Some(Action::ProjectSettings);}
                    for dir in ["src","build","docs","hardware","proteus",".cargo"]{if p.root().join(dir).is_dir(){ui.monospace(format!("{dir}/"));}}
                    for file in ["README.md",".gitignore","Cargo.toml",".cargo/config.toml","docs/README.md","hardware/README.md","hardware/schematic.json","proteus/README.md","proteus/link.json"]{if p.root().join(file).is_file(){ui.small(file);}}
                    if p.root().join(&p.manifest.output).is_file(){ui.small(&p.manifest.output);if ui.small_button(t("Open output folder","Çıktı klasörünü aç")).clicked(){action=Some(Action::OpenOutput);}}else{ui.small(t("HEX generated after F5","HEX, F5 sonrası oluşturulur"));}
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

        });
        if let Some(p)=open{if let Err(e)=self.open_doc(&p){self.log(e,true);}}
        if let Some(a)=action{self.action(a);}
    }
    pub(super) fn console(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.label("RS Code");ui.separator();ui.label(format!("{} / {} MHz",avr::label(&self.selected_target),avr::clock(&self.selected_target)/1_000_000));
                if let Some(d)=self.active_doc(){ui.separator();ui.label(format!("{} {} | {} {}{}",d.text.lines().count().max(1),t("lines","satır"),d.text.len(),t("bytes","bayt"),if d.dirty(){t(" | unsaved"," | kaydedilmedi")}else{""}));}
                ui.separator();let message=localization::message(&self.last_status,tr);ui.label(RichText::new(workbench_style::short_path(&message)).small()).on_hover_text(message);
            });
        });
        let mut reveal=None;
        workbench_style::output_panel(ctx,&mut self.settings.output_height,t("Drag to resize output","Çıktı yüksekliğini ayarlamak için sürükle"),|ui|{
            ui.horizontal_wrapped(|ui|{
                ui.selectable_value(&mut self.shell.errors_only,false,t("Output","Çıktı"));
                ui.selectable_value(&mut self.shell.errors_only,true,format!("{} · {}",t("Errors","Hatalar"),self.logs.iter().filter(|(_,err,_)|*err).count()));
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
            egui::ScrollArea::both().auto_shrink([false,false]).stick_to_bottom(true).show(ui,|ui|{
                if self.shell.errors_only && !self.logs.iter().any(|(_,err,_)|*err){ui.weak(t("No errors recorded","Kayıtlı hata yok"));}
                for (line,error,location) in self.logs.iter().filter(|(_,err,_)|!self.shell.errors_only || *err){
                    let text=RichText::new(localization::message(line,tr)).monospace().size(12.0);
                    if let Some(location)=location {
                        if ui.link(text).on_hover_text(t("Go to source","Kaynağa git")).clicked(){reveal=Some(location.clone());}
                        continue;
                    }
                    ui.label(if *error{text.color(if self.settings.theme.light(){Color32::DARK_RED}else{Color32::LIGHT_RED})}else{text});
                }
            });
        });
        if let Some(location)=reveal{if let Err(error)=self.reveal_source(location){self.log(error,true);}}
    }
    pub(super) fn center(&mut self,ctx:&egui::Context){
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
                ui.horizontal_wrapped(|ui|{
                    ui.label(t("Find","Bul"));ui.add(egui::TextEdit::singleline(&mut self.find).desired_width(120.));
                    let count=if self.find.is_empty(){0}else{self.docs[self.active].text.matches(&self.find).count()};
                    ui.label(format!("{count} {}",t("matches","eşleşme")));ui.label(t("Replace","Değiştir"));ui.add(egui::TextEdit::singleline(&mut self.replacement).desired_width(120.));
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
                    let message=RichText::new(localization::message(&c.message,tr)).color(ui.visuals().error_fg_color);
                    if let Some((line,col))=intelligence::diagnostic_location(&c.message){
                        if ui.link(message).on_hover_text(t("Go to source","Kaynağa git")).clicked(){
                            self.jump_line=Some(line);
                            self.jump_col=col;
                        }
                    }else{
                        ui.label(message);
                    }
                    if ui.button(t("Quick fix","Hızlı düzelt")).clicked(){let source=&self.docs[self.active].text;fix=intelligence::quick_fix(source,&self.selected_target);self.fix_notice=if fix.is_none(){intelligence::fix_guidance(source,&self.selected_target,tr)}else{String::new()};}
                });
                    ui.collapsing(t("Diagnostic details","Hata açıklaması"), |ui| {
                        ui.label(intelligence::diagnostic_guidance(&c,&self.selected_target,tr));
                    });
                }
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
                        crate::workbench_style::window(ctx, t("Suggestions","Kod önerileri")).id(egui::Id::new("completion")).collapsible(false).resizable(false).default_width(350.0).show(ctx,|ui|{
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
}
