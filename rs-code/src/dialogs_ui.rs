//! Document/project dialogs, learning view and command palette.
//! Mechanical extraction; application state remains owned by Ide.
use super::*;

impl Ide{
    pub(super) fn dialogs(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish; let t=|en,tr_text|loc(tr,en,tr_text);
        if self.new_project{
            let mut open=true;let mut create=false;let mut choose_parent=false;
            crate::workbench_style::window(ctx, t("Create a new project","Yeni proje oluştur")).open(&mut open).collapsible(false).default_width(540.0).resizable(true).show(ctx,|ui|{
                ui.heading(t("Target platform","Hedef platform"));ui.add_space(8.0);
                ui.horizontal_wrapped(|ui|{
                    if ui.add_sized([200.0,60.0],egui::Button::new("Microchip PIC16 / RustPIC").selected(!avr::is_avr(&self.new_target))).clicked(){self.new_target=rustpic::TARGET.into();}
                    if ui.add_sized([200.0,60.0],egui::Button::new("Arduino / AVR / Rust").selected(avr::is_avr(&self.new_target))).clicked(){self.new_target=avr::UNO.into();}
                });ui.separator();
                ui.label(t("Project name (ASCII letters, numbers, - or _)","Proje adı (ASCII harf, rakam, - veya _)"));
                ui.text_edit_singleline(&mut self.project_name);
                ui.label(t("Platform / board","Platform / kart"));
                egui::ComboBox::from_id_salt("new_target").selected_text(avr::label(&self.new_target)).show_ui(ui,|ui|{
                    if avr::is_avr(&self.new_target){for (id,name) in avr::BOARDS{ui.selectable_value(&mut self.new_target,(*id).into(),*name);}
                    }else{for d in rustpic::DEVICES{ui.selectable_value(&mut self.new_target,d.id.into(),d.id.to_uppercase());}}
                });
                ui.label(t("Starting template","Başlangıç şablonu"));
                if avr::is_avr(&self.new_target){ui.label("LED Blink (Rust / no_std / Cargo)");ui.small("ATmega328P • 16 MHz • D13 / PB5");}
                else{egui::ComboBox::from_id_salt("template").selected_text(template_name(self.template,tr)).show_ui(ui,|ui|{for i in 0..TEMPLATES.len(){ui.selectable_value(&mut self.template,i,template_name(i,tr));}});ui.small("XT 4 MHz / RustPIC");}
                ui.separator();
                ui.strong(t("Project location","Proje konumu"));
                ui.horizontal_wrapped(|ui|{ui.label(self.new_project_parent.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||t("No location selected","Henüz konum seçilmedi").into()));if ui.button(t("Choose parent folder","Üst klasörü seç")).clicked(){choose_parent=true;}});
                if let Some(parent)=&self.new_project_parent{ui.small(parent.join(&self.project_name).display().to_string());}
                ui.separator();
                ui.collapsing(t("Project files","Proje dosyaları"),|ui|{for item in Project::scaffold_layout(&self.new_target,&self.project_name){ui.monospace(item);}ui.small(format!("build/{}.hex — {}",self.project_name,t("after successful F5 build","başarılı F5 derlemesinden sonra")));});
                if let Some(e)=&self.new_project_error{ui.colored_label(Color32::LIGHT_RED,localization::message(e,tr));}
                let compatible=avr::is_avr(&self.new_target)||match self.template{5=>self.new_target=="pic16f887",3|4=>rustpic::device_info(&self.new_target).is_some_and(|d|d.port_d),_=>true};
                if !compatible{ui.label(RichText::new(if self.template==5{t("Select PIC16F887 for this lab.","Bu deney için PIC16F887 seç.")}else{t("Calculator template requires PORTD; choose a 40-pin target.","Hesap makinesi şablonu PORTD gerektirir; 40 pinli hedef seç.")}).color(Color32::LIGHT_RED));}
                let collision=self.new_project_parent.as_ref().is_some_and(|p|p.join(&self.project_name).exists());
                if collision{ui.colored_label(Color32::LIGHT_RED,t("Project folder already exists; choose another name or location.","Proje klasörü zaten var; başka ad veya konum seç."));}
                create=ui.add_enabled(project::valid_name(&self.project_name)&&compatible&&self.new_project_parent.is_some()&&!collision,egui::Button::new(t("Create and open project","Projeyi oluştur ve aç"))).clicked();
            });
            if !open{self.new_project=false;}
            if choose_parent{let mut dialog=FileDialog::new();if let Some(p)=&self.new_project_parent{dialog=dialog.set_directory(p);}if let Some(p)=dialog.pick_folder(){self.new_project_parent=Some(p);self.new_project_error=None;}}
            if create{if let Some(parent)=self.new_project_parent.clone(){
                if self.hardware.dirty(){self.hardware.open=true;self.new_project_error=Some("Save or reload hardware draft before changing project".into());}
                else{
                    let result=Project::create_target(&parent,&self.project_name,if avr::is_avr(&self.new_target){avr::BLINK}else{TEMPLATES[self.template].1},&self.new_target).and_then(|p|self.attach_project(p));
                    match result{Ok(())=>{self.new_project=false;self.new_project_error=None;self.log(t("Project scaffold created; main.rs opened. F5 creates HEX.","Proje yapısı oluşturuldu; main.rs açıldı. F5 ile HEX üret."),false);},Err(e)=>{self.new_project_error=Some(e.clone());self.log(e,true);}}
                }
            }}
        }
        if let Some(mut m)=self.editing_manifest.take(){
            let mut open=true;let mut save=false;
            crate::workbench_style::window(ctx, t("Project settings","Proje ayarları")).open(&mut open).collapsible(false).show(ctx,|ui|{
                ui.label(format!("{} | .trs schema {}",m.name,m.schema_version));
                ui.label(t("Project version (MAJOR.MINOR.PATCH)","Proje sürümü (MAJOR.MINOR.PATCH)"));ui.text_edit_singleline(&mut m.version);
                ui.label(t("Entry source (relative .rs path)","Giriş kaynağı (göreli .rs yolu)"));ui.text_edit_singleline(&mut m.entry);
                ui.label(t("Output (relative .hex path)","Çıktı (göreli .hex yolu)"));ui.text_edit_singleline(&mut m.output);
                ui.label(t("Extra .rs files (one relative path per line)","Ek .rs dosyaları (her satıra göreli bir yol)"));
                let mut paths=m.sources.join("\n");if ui.text_edit_multiline(&mut paths).changed(){m.sources=paths.lines().map(str::trim).filter(|l|!l.is_empty()).map(str::to_owned).collect();}
                ui.small(t("Flat function namespace; no Rust mod/use resolution.","Ortak fonksiyon alanı; Rust mod/use çözümlemesi yok."));
                if avr::is_avr(&m.target){egui::ComboBox::from_id_salt("manifest_target").selected_text(avr::label(&m.target)).show_ui(ui,|ui|{for (id,name) in avr::BOARDS{ui.selectable_value(&mut m.target,(*id).into(),*name);}});}
                else{egui::ComboBox::from_id_salt("manifest_target").selected_text(m.target.to_uppercase()).show_ui(ui,|ui|{for d in rustpic::DEVICES{ui.selectable_value(&mut m.target,d.id.into(),d.id.to_uppercase());}});}
                ui.label(format!("{} MHz",m.clock_hz/1_000_000));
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
            crate::workbench_style::window(ctx, t("Unsaved changes","Kaydedilmemiş değişiklikler")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER,[0.0,0.0]).show(ctx,|ui|{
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
            crate::workbench_style::window(ctx, t("About RS Code","RS Code hakkında")).open(&mut self.about).collapsible(false).show(ctx,|ui|{
                ui.label(RichText::new("TUNIX / RS CODE").color(ACCENT).size(24.0).strong());
                ui.label(format!("IDE {IDE_VERSION} | RustPIC {}",rustpic::VERSION));
                ui.label(t("Native PIC16 code generation without C or external compiler processes.","C veya harici derleyici süreci olmadan native PIC16 kodu üretir."));
                ui.label(t("Experimental Rust subset, not rustc. Nine classic PIC16 profiles, 4 MHz, paged flash.","Deneysel Rust alt kümesi; rustc değildir. Dokuz klasik PIC16 profili, 4 MHz, sayfalı flash."));
                ui.hyperlink_to(t("RustPIC repository","RustPIC deposu"),"https://github.com/TunahanDso/pic_rust");
            });
        }
    }
    pub(super) fn learning(&mut self,ctx:&egui::Context){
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
                if ui.selectable_label(self.book==Some(Book::Arduino),"Arduino / AVR").clicked(){next_book=Some(Book::Arduino);}
                if ui.button(t("Reload pages","Sayfaları yenile")).clicked(){next_book=self.book;}
                if ui.selectable_label(self.book==Some(Book::Pic),t("02  PIC programming with Rust","02  Rust ile PIC programlama")).clicked(){next_book=Some(Book::Pic);}
                if ui.selectable_label(self.book==Some(Book::Reference),t("04  Archived handbooks","04  Arşiv kılavuzları")).clicked(){next_book=Some(Book::Reference);}
            });
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.lesson_query).hint_text(t("Search all books in both languages...","Tüm kitaplarda iki dilde ara...")).desired_width(f32::INFINITY));
            for error in &self.page_errors {ui.colored_label(egui::Color32::RED,error);}
            let global_search=!self.lesson_query.trim().is_empty();
            let found:Vec<usize>=self.pages.iter().enumerate().filter(|(_,l)|(global_search||Some(l.book)==self.book) && l.matches(self.lesson_query.trim())).map(|(i,_)|i).collect();
            ui.label(RichText::new(format!("{} {}",found.len(),t("pages","sayfa"))).small().weak());
            if !found.contains(&self.lesson) {if let Some(i)=found.first(){self.lesson=*i;}}
            if found.is_empty(){ui.label(t("No matching chapters.","Eşleşen bölüm yok."));return;}
            let total=ui.available_width();
            ui.horizontal_top(|ui|{
                ui.vertical(|ui|{
                    ui.set_width((total*0.29).clamp(140.0,250.0));
                    egui::ScrollArea::vertical().id_salt("lesson_list").max_height(ui.available_height()).show(ui,|ui|{
                        let mut previous=None;
                        for &i in &found{
                            let l=&self.pages[i];
                            let section=(l.book,l.chapter.as_str());if previous!=Some(section){ui.add_space(8.);ui.small(format!("{} / {}",l.book.label(tr),l.chapter_title(tr)));previous=Some(section);}
                            if ui.selectable_label(self.lesson==i,format!("{}  {}",l.number,l.title(tr))).clicked(){self.lesson=i;}
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui|{
                    ui.set_width(ui.available_width());
                    let l=&self.pages[self.lesson];
                    egui::ScrollArea::vertical().id_salt(("lesson_content",self.lesson)).show(ui,|ui|{
                        ui.label(RichText::new(format!("{} / {}",t("CHAPTER","BÖLÜM"),l.number)).color(ACCENT).strong().small());
                        ui.label(RichText::new(l.title(tr)).size(28.0).strong());
                        ui.add_space(9.0);
                        ui.small(format!("{} / {}",l.book.label(tr),l.chapter_title(tr)));
                        ui.small(format!("docs/encyclopedia/{}/{}.md",l.path,if tr{"tr"}else{"en"}));
                        if l.archived{ui.colored_label(Color32::YELLOW,t("Archived source: older claims may be superseded by current releases.","Arşiv kaynağı: eski bilgiler güncel sürümlerle değişmiş olabilir."));}
                        learn::render(ui,l.body(tr),17.0);
                        if !l.detail(tr).is_empty(){ui.add_space(12.0);ui.label(RichText::new(t("PRACTICAL NOTES","UYGULAMA NOTLARI")).color(ACCENT).strong().small());learn::render(ui,l.detail(tr),15.0);}
                        ui.add_space(15.0);
                        if let Some(code)=l.code.as_deref(){
                            ui.horizontal_wrapped(|ui|{
                                if ui.button(t("Open example in editor","Örneği editörde aç")).clicked(){open_code=Some(code.to_owned());}
                                if ui.add_enabled(!avr::is_avr(&self.selected_target),egui::Button::new(t("Compile example","Örneği derle"))).clicked(){build_code=Some(code.to_owned());}
                                if ui.button(t("Copy code","Kodu kopyala")).clicked(){ctx.copy_text(code.into());}
                            });
                            ui.add_space(4.0);
                            egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(8.0).inner_margin(14.0).show(ui,|ui|{
                                egui::ScrollArea::horizontal().id_salt("lesson_code").show(ui,|ui|{
                                    let job=highlight::highlight(code,self.settings.font_size,!self.settings.theme.light(),ui.visuals().text_color());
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
        let compile=build_code.is_some();
        if let Some(code)=open_code.or(build_code){self.add_doc(None,code.into(),String::new());self.invalidate();if compile{self.action(Action::Build);}}
    }
    pub(super) fn command_palette(&mut self,ctx:&egui::Context){
        if !self.palette{return;}
        let tr=self.settings.turkish;
        let t=|en,tr_text|loc(tr,en,tr_text);
        let mut open=true;
        let mut action=None;
        crate::workbench_style::window(ctx, t("Command palette","Komut paleti")).open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP,[0.0,8.0]).default_width(470.0).show(ctx,|ui|{
            let r=ui.add(egui::TextEdit::singleline(&mut self.command_query).hint_text(t("Type a command...","Komut yaz...")).desired_width(f32::INFINITY));
            if self.command_query.is_empty() && !r.has_focus(){r.request_focus();}
            let commands=[(t("New project","Yeni proje"),Action::NewProject),(t("Open project","Proje aç"),Action::OpenProject),(t("New source","Yeni kaynak"),Action::NewFile),(t("Open source","Kaynak aç"),Action::OpenFile),(t("Save","Kaydet"),Action::Save),(t("Save all","Tümünü kaydet"),Action::SaveAll),(t("Build project F5","Projeyi derle F5"),Action::BuildProject),(t("Build file F7","Dosyayı derle F7"),Action::Build),(t("Export HEX","HEX dışa aktar"),Action::Export),(t("Hardware Designer","Donanım Tasarımcısı"),Action::Hardware),(t("Proteus Bridge","Proteus Köprüsü"),Action::Proteus),(t("Open output folder","Çıktı klasörünü aç"),Action::OpenOutput),(t("User guide","Kullanım kılavuzu"),Action::Guide),(t("PIC programming course","PIC programlama eğitimi"),Action::Course),(t("Focus mode F11","Odak modu F11"),Action::Focus),(t("Change language","Dili değiştir"),Action::ToggleLanguage),(t("Product Doctor","Ürün teşhis merkezi"),Action::Doctor),(t("Release archive","Sürüm güncelleme arşivi"),Action::Archive),(t("PIC Bench Studio","PIC fiziksel deney stüdyosu"),Action::Bench),(t("Guided Lab Pack","Rehberli deney paketi"),Action::GuidedLab),(t("Go to line Ctrl+G","Satıra git Ctrl+G"),Action::GoTo),(t("Getting started","İlk kullanım rehberi"),Action::GettingStarted),(t("Feedback & support","Geri bildirim ve destek"),Action::Feedback),(t("Home","Başlangıç"),Action::Home)];
            let q=self.command_query.to_lowercase();
            let matches:Vec<_>=commands.into_iter().filter(|(label,_)|label.to_lowercase().contains(&q)).collect();
            if ctx.input(|i|i.key_pressed(Key::Enter)){action=matches.first().map(|x|x.1);}
            egui::ScrollArea::vertical().max_height(ui.available_height().min(320.)).show(ui,|ui|{
                for (label,a) in matches{if ui.button(label).clicked(){action=Some(a);}}
            });
        });
        if !open||ctx.input(|i|i.key_pressed(Key::Escape)){self.palette=false;}
        if let Some(a)=action{self.palette=false;self.action(a);}
    }

}
