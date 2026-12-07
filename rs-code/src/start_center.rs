use crate::{loc, Action, Ide, ACCENT, IDE_VERSION};
use eframe::egui::{self, Color32, RichText};

#[derive(Default,PartialEq,Clone,Copy)]
pub(super) enum Page { #[default] Projects, Welcome, Account, Notes }

#[derive(Default)]
pub(super) struct Start {
    pub page: Page,
    filter: String,
    sample_result: Option<Result<usize,String>>,
    #[cfg(windows)]
    previous: Option<Option<std::path::PathBuf>>,
}
impl Ide {
    pub(super) fn welcome(&mut self, ctx: &egui::Context) {
        let tr = self.settings.turkish;
        let t = |en, tr_text| loc(tr, en, tr_text);
        let mut action = None;
        let mut open = None;
        let mut recover=None;
        let mut theme_changed=false;
        egui::SidePanel::left("start_navigation")
            .exact_width(208.)
            .resizable(false)
            .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(18))
            .show(ctx, |ui| {
                ui.add_space(18.);
                ui.label(RichText::new("TUNIX").strong().size(24.).color(ACCENT));
                ui.label(RichText::new("RS Code").size(15.).weak());
                ui.add_space(22.);
                ui.selectable_value(&mut self.start.page, Page::Projects, t("Projects", "Projeler"));
                ui.selectable_value(&mut self.start.page, Page::Welcome, t("Getting started","İlk kullanım"));
                ui.selectable_value(
                    &mut self.start.page,
                    Page::Account,
                    t("YTÜ CORE account", "YTÜ CORE hesabı"),
                );
                ui.selectable_value(&mut self.start.page,Page::Notes,t("Release archive","Sürüm arşivi"));
                crate::workbench_style::section(ui,t("WORKBENCH","ÇALIŞMA ALANI"));
                egui::ScrollArea::vertical().id_salt("start_tools").max_height(230.).show(ui,|ui|{
                for (label, a) in [
                    (t("Learning center", "Eğitim merkezi"), Action::Guide),
                    (t("Guided Lab Pack", "Rehberli deney paketi"), Action::GuidedLab),
                    (t("Simulator studio","Simülasyon stüdyosu"),Action::Debug),
                    (t("Hardware designer","Donanım tasarımcısı"),Action::Hardware),
                    (t("Proteus bridge","Proteus köprüsü"),Action::Proteus),
                    (t("Extension library","Eklenti kütüphanesi"),Action::Market),
                    (t("Preferences", "Tercihler"), Action::Preferences),
                    (t("Product Doctor", "Ürün teşhis merkezi"), Action::Doctor),
                    (t("PIC Bench Studio", "PIC deney stüdyosu"), Action::Bench),
                    (t("Updates", "Güncellemeler"), Action::Updates),
                    (t("Feedback & support","Geri bildirim ve destek"),Action::Feedback),
                ] {
                    if crate::workbench_style::row(ui,label).clicked() {
                        action = Some(a);
                    }
                }
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.small(format!("RS Code  {IDE_VERSION}"));
                    ui.weak(t("Local workspace", "Yerel çalışma alanı"));
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&ctx.style()).inner_margin(28)).show(ctx,|ui|{
          egui::ScrollArea::vertical().show(ui,|ui|{
            ui.add_space(12.);
            if self.start.page==Page::Welcome {
                ui.label(RichText::new(t("Welcome to Tunix RS Code","Tunix RS Code'a hoş geldin")).size(28.).strong());
                ui.label(t("Embedded development, experiments and device tools in one local workspace.","Gömülü geliştirme, deneyler ve cihaz araçları tek yerel çalışma alanında."));
                ui.label(format!("RS Code {IDE_VERSION} · RustPIC {}",rustpic::VERSION));
                ui.add_space(12.);
                ui.group(|ui|{
                    ui.heading(t("1. Make it yours","1. Çalışma alanını kişiselleştir"));
                    ui.horizontal_wrapped(|ui|{ui.radio_value(&mut self.settings.turkish,true,"Türkçe");ui.radio_value(&mut self.settings.turkish,false,"English");});
                    ui.horizontal_wrapped(|ui|{
                        for theme in [crate::Theme::Tunix,crate::Theme::Light,crate::Theme::Dark,crate::Theme::HighContrast]{
                            theme_changed|=ui.selectable_value(&mut self.settings.theme,theme,theme.name()).changed();
                        }
                    });
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.ui_font_size,12.0..=22.0).text(t("Interface text size","Arayüz yazı boyutu"))).changed();
                });
                ui.add_space(8.);
                ui.group(|ui|{
                    ui.heading(t("2. Try a safe offline build","2. Güvenli çevrimdışı derlemeyi dene"));
                    ui.label(t("Compile bundled PIC16F887 blink in memory. No project, device, disk write or external compiler.","Gömülü PIC16F887 LED örneğini bellekte derle. Proje, cihaz, diske yazma veya harici derleyici yok."));
                    if ui.button(t("Compile blink sample","LED örneğini derle")).clicked(){
                        self.start.sample_result=Some(rustpic::build(crate::BLINK,rustpic::TARGET,rustpic::CLOCK_HZ).map(|b|b.words));
                    }
                    match &self.start.sample_result{
                        Some(Ok(words))=>{ui.label(format!("{}: {words} {}",t("Build succeeded","Derleme başarılı"),t("words","sözcük")));},
                        Some(Err(e))=>{ui.colored_label(ui.visuals().error_fg_color,e);},
                        None=>{},
                    }
                    ui.weak(t("RustPIC supports a restricted Rust dialect; build success is not hardware validation.","RustPIC sınırlı Rust lehçesi destekler; derleme başarısı donanım doğrulaması değildir."));
                });
                ui.add_space(8.);
                ui.group(|ui|{
                    ui.heading(t("3. Choose your next step","3. Sonraki adımını seç"));
                    ui.horizontal_wrapped(|ui|{
                        for (label,a) in [(t("New project","Yeni proje"),Action::NewProject),(t("Guided labs","Rehberli deneyler"),Action::GuidedLab),(t("Product Doctor","Teşhis merkezi"),Action::Doctor)]{
                            if ui.button(label).clicked(){action=Some(a);}
                        }
                    });
                    ui.label(t("Ctrl+Shift+P commands · Ctrl+G line/column · F7 file build · F5 project build · Ctrl+S save","Ctrl+Shift+P komutlar · Ctrl+G satır/sütun · F7 dosya derle · F5 proje derle · Ctrl+S kaydet"));
                });
                if ui.button(t("Continue to projects / recovery","Projelere / kurtarmaya devam et")).clicked(){self.start.page=Page::Projects;}
                return;
            }
            if self.start.page==Page::Notes {
                ui.heading(t("Release notes","Sürüm notları"));
                #[cfg(windows)]
                if let Some(path) = self.start.previous.get_or_insert_with(crate::updates::previous_installation) {
                    if ui.button(t("Open previous installed version", "Önceki kurulu sürümü aç")).clicked() {
                        if let Err(error) = std::process::Command::new(path.as_path()).spawn() {
                            self.log(error.to_string(), true);
                        }
                    }
                }
                self.shell.archive.ui(ui,tr);
                return
            }
            if self.start.page==Page::Account {
                ui.label(RichText::new(t("Account","Hesap")).size(32.).strong());
                ui.add_space(20.);
                egui::Frame::group(ui.style()).inner_margin(20).show(ui,|ui|{
                    ui.set_max_width(400.);
                    ui.heading("YTÜ CORE");
                    ui.label(t("Portal email and password sign-in is planned.","Portal e-postası ve şifresiyle giriş henüz kullanıma açılmadı."));
                    ui.add_space(12.);
                    ui.add_enabled_ui(false,|ui|{
                        for label in [t("Portal email","Portal e-postası"),t("Password","Şifre")] {
                            ui.label(label);ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(310.));
                        }
                        ui.button(t("Sign in","Giriş yap")).on_disabled_hover_text(t("Integration pending","Entegrasyon bekleniyor"));
                    });
                });
                ui.add_space(16.);
                if ui.button(t("Continue as guest","Misafir olarak devam et")).clicked(){self.start.page=Page::Projects;}
                return
            }
            ui.label(RichText::new(t("Projects","Projeler")).size(28.).strong());
            ui.weak(t("Create a workspace or continue your work.","Yeni çalışma alanı oluştur veya kaldığın yerden devam et."));
            ui.add_space(18.);
            ui.horizontal_wrapped(|ui|{
                if ui.add(egui::Button::new(RichText::new(t("+  New project","+  Yeni proje")).strong().color(Color32::WHITE)).fill(Color32::from_rgb(28,96,112)).min_size([142.,38.].into())).clicked(){action=Some(Action::NewProject);}
                if ui.add(egui::Button::new(t("Open project…","Proje aç…")).min_size([132.,38.].into())).clicked(){action=Some(Action::OpenProject);}
                ui.menu_button(t("Source file","Kaynak dosyası"),|ui|{for (label,a) in [(t("New file","Yeni dosya"),Action::NewFile),(t("Open file…","Dosya aç…"),Action::OpenFile)]{if ui.button(label).clicked(){action=Some(a);ui.close_menu();}}});
                if !self.docs.is_empty() && ui.button(t("Resume editing","Editöre dön")).clicked(){self.home=false;}
            });
            if !self.recovery_choices.is_empty(){
                ui.add_space(18.);ui.heading(t("Recover unsaved work","Kaydedilmemiş çalışmayı kurtar"));
                for (i,path) in self.recovery_choices.iter().enumerate(){if ui.button(format!("{} {}",t("Restore session","Oturumu geri yükle"),i+1)).clicked(){recover=Some(path.clone());}}
            }
            ui.add_space(32.);ui.heading(t("Recent projects","Son projeler"));
            if self.settings.recent.is_empty(){ui.add_space(10.);ui.weak(t("Projects you open will appear here.","Açtığın projeler burada listelenecek."));}
            else{
                ui.add_space(8.);ui.add(egui::TextEdit::singleline(&mut self.start.filter).hint_text(t("Filter by name or folder","Ad veya klasöre göre filtrele")).desired_width(320.));ui.add_space(8.);
                let q=self.start.filter.to_lowercase();let mut count=0;
                for path in self.settings.recent.iter().filter(|p|p.to_string_lossy().to_lowercase().contains(&q)){
                    count+=1;ui.separator();
                    let name=path.file_stem().unwrap_or_default().to_string_lossy();
                    if ui.link(RichText::new(name).strong().size(17.)).clicked(){open=Some(path.clone());}
                    ui.weak(path.display().to_string());
                }
                if count==0{ui.weak(t("No matching project","Eşleşen proje bulunamadı"));}
            }
            if self.logs.last().is_some_and(|x|x.1){ui.colored_label(ui.visuals().error_fg_color,&self.last_status);}
          });
        });
        if theme_changed{self.apply_theme(ctx);}
        if let Some(path)=recover {
            let result=self.recovery.as_ref().ok_or_else(||std::io::Error::other("Recovery unavailable")).and_then(|r|r.restore(&path,&self.docs));
            match result {
                Err(e)=>self.log(e.to_string(),true),
                Ok((drafts,removed))=>{
                    for draft in drafts{let i=self.add_doc(None,draft.text,String::new());self.docs[i].recovered=true;self.log(format!("{} · {}",t("Restored","Kurtarıldı"),draft.name),false);}
                    self.invalidate();self.recovery_choices.retain(|p|p!=&path);
                    if !removed{self.log(t("Recovered and staged; original snapshot could not be removed. It may appear again next launch.","Kurtarıldı ve güvenli kayıt oluşturuldu; eski kayıt silinemedi. Sonraki açılışta yeniden görünebilir."),true);}
                }
            }
        }
        if let Some(path) = open {
            if let Err(e) = self.load_project(&path) {
                self.log(e, true);
            }
        }
        if let Some(a) = action {
            self.action(a);
        }
    }
}
