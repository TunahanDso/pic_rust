//! Settings center, AVR requests, tool polling and AVR windows.
//! Mechanical extraction; application state remains owned by Ide.
use super::*;

impl Ide{
    pub(super) fn settings_center(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);let mut theme_changed=false;
        egui::SidePanel::left("settings_nav").default_width(200.0).resizable(false).show(ctx,|ui|{
            egui::ScrollArea::vertical().id_salt("settings_navigation").show(ui,|ui|{
            ui.heading(t("Control center","Kontrol merkezi"));ui.add_space(12.0);
            for (name,p) in [(t("Appearance & editor","Görünüm ve editör"),Panel::Settings),(t("Updates","Güncellemeler"),Panel::Updates),(t("Toolchains","Araç zincirleri"),Panel::Toolchains),(t("Product Doctor","Ürün teşhis merkezi"),Panel::Doctor),(t("Release archive","Sürüm arşivi"),Panel::Archive),(t("PIC Bench Studio","PIC deney stüdyosu"),Panel::Bench),(t("Guided Lab Pack","Rehberli deney paketi"),Panel::GuidedLab),(t("Feedback & support","Geri bildirim ve destek"),Panel::Feedback)]{ui.selectable_value(&mut self.shell.panel,p,name);}
            ui.separator();if ui.button(t("Back to workspace","Çalışma alanına dön")).clicked(){self.shell.panel=Panel::Workspace;}
            });
        });
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{
            match self.shell.panel{
                Panel::Settings=>{
                    ui.heading(t("Appearance & editor","Görünüm ve editör"));ui.label(t("Personalize your workspace.","Çalışma alanını kişiselleştir."));ui.add_space(12.0);
                    ui.strong(t("Color theme","Renk teması"));
                    let theme_columns=if ui.available_width()<420.{1}else{2};
                    egui::Grid::new("theme_cards").num_columns(theme_columns).spacing([12.0,10.0]).show(ui,|ui|{
                        for (i,theme) in THEMES.into_iter().enumerate(){
                            let active=self.settings.theme==theme;
                            let color=match theme{Theme::Tunix=>Color32::from_rgb(35,63,90),Theme::Dark=>Color32::from_gray(45),Theme::Light=>Color32::from_gray(235),Theme::Graphite=>Color32::from_rgb(62,65,72),Theme::Ocean=>Color32::from_rgb(23,66,92),Theme::Forest=>Color32::from_rgb(36,76,55),Theme::Paper=>Color32::from_rgb(236,228,210),Theme::HighContrast=>Color32::BLACK};
                            let text=RichText::new(format!("{}{}",if active{"●  "}else{""},theme.name())).color(if theme.light(){Color32::BLACK}else{Color32::WHITE}).strong();
                            if ui.add_sized([200.0,48.0],egui::Button::new(text).fill(color)).clicked(){self.settings.theme=theme;theme_changed=true;}
                            if (i+1)%theme_columns==0{ui.end_row();}
                        }
                    });
                    ui.separator();ui.strong(t("Editor","Editör"));
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.font_size,10.0..=26.0).text(t("Font size","Yazı boyutu"))).changed();
                    theme_changed|=ui.add(egui::Slider::new(&mut self.settings.ui_font_size,12.0..=22.0).text(t("Interface text size","Arayüz yazı boyutu"))).changed();
                    ui.checkbox(&mut self.settings.highlight,t("Syntax highlighting","Sözdizimi renkleri"));ui.checkbox(&mut self.settings.completion,t("PIC completion","PIC kod önerileri"));ui.checkbox(&mut self.settings.live_check,t("PIC live diagnostics","PIC canlı teşhis"));
                    ui.separator();ui.strong(t("Workspace","Çalışma alanı"));ui.checkbox(&mut self.settings.show_explorer,t("Explorer panel","Gezgin paneli"));ui.checkbox(&mut self.settings.show_console,t("Build output panel","Derleme konsolu"));
                    ui.horizontal(|ui|{ui.radio_value(&mut self.settings.turkish,true,"Türkçe");ui.radio_value(&mut self.settings.turkish,false,"English");});
                },
                Panel::Updates=>{
                    ui.heading(t("Updates & release channels","Güncellemeler ve sürüm kanalları"));ui.add_space(12.0);
                    ui.label(RichText::new(format!("RS Code {IDE_VERSION}")).size(25.0).strong());ui.label(format!("RustPIC {}",rustpic::VERSION));
                    if ui.add_enabled(self.shell.update_job.is_none(),egui::Checkbox::new(&mut self.settings.preview_updates,t("Windows development packages (launcher)", "Windows geliştirme paketleri (launcher)"))).changed(){self.shell.update_info=None;self.shell.update_status.clear();}
                    if ui.add_enabled(self.shell.update_job.is_none(),egui::Button::new(t("Check for updates","Güncellemeleri denetle"))).clicked(){self.shell.update_info=None;self.shell.update_status=t("Checking GitHub…","GitHub denetleniyor…").into();self.shell.update_job=Some(updates::check(self.settings.preview_updates));}
                    if self.shell.update_job.is_some(){ui.spinner();}
                    ui.label(&self.shell.update_status);
                    if let Some(i)=&self.shell.update_info{ui.label(format!("{}: {}",t("Available release","Yayımlanan sürüm"),i.version));if i.available{ui.strong(t("New version available","Yeni sürüm var"));}else{ui.label(t("No newer published release","Daha yeni yayımlanmış sürüm yok"));}if i.preview_build{ui.weak(t("Successful Windows build · GitHub sign-in may be required for direct download","Başarılı Windows derlemesi · Doğrudan indirmede GitHub girişi gerekebilir"));}ui.hyperlink_to(t("Open package / download","Paketi aç / indir"),&i.url);}
                    ui.hyperlink_to(t("All releases","Tüm sürümler"),"https://github.com/TunahanDso/pic_rust/releases");ui.hyperlink_to(t("Build artifacts","Derleme paketleri"),"https://github.com/TunahanDso/pic_rust/actions");
                    ui.separator();ui.small(t("Windows launcher checks development packages on each start. Save your work, close RS Code and reopen the launcher to update. Portable installations can use the download link.","Windows launcher her açılışta geliştirme paketlerini denetler. Çalışmanı kaydet, RS Code’u kapat ve güncellemek için launcher’ı yeniden aç. Taşınabilir kurulumda indirme bağlantısını kullanabilirsin."));
                },
                Panel::Toolchains=>{
                    ui.heading(t("Toolchain manager","Araç zinciri yöneticisi"));ui.add_space(10.0);
                    ui.strong("RustPIC / PIC16");ui.label(format!("{} · {}",rustpic::VERSION,t("Embedded in RS Code","RS Code içinde gömülü")));
                    ui.separator();ui.strong("Arduino / AVR");ui.label("Uno R3 • Nano Classic • ATmega328P • 16 MHz");
                    ui.label(t("Install Rust nightly + rust-src, AVR GCC / binutils / libc and avrdude. Tools must be on PATH.","Rust nightly + rust-src, AVR GCC / binutils / libc ve avrdude kur. Araçlar PATH üzerinde bulunmalı."));
                    ui.monospace("rustup toolchain install nightly --component rust-src");
                    ui.hyperlink_to("Rust AVR target documentation","https://doc.rust-lang.org/rustc/platform-support/avr-none.html");
                    ui.horizontal_wrapped(|ui|{for (name,exe,args) in [("Rust nightly","rustc",vec!["+nightly","--version"]),("AVR GCC","avr-gcc",vec!["--version"]),("AVR objcopy","avr-objcopy",vec!["--version"]),("AVRDUDE","avrdude",vec!["-?"])]{
                        if ui.add_enabled(self.shell.tool_job.is_none(),egui::Button::new(name)).clicked(){self.shell.tool_job=Some(suite::start(PathBuf::from(exe),args.into_iter().map(str::to_owned).collect()));}
                    }});if self.shell.tool_job.is_some(){ui.spinner();}ui.monospace(localization::message(&self.shell.tool_log,tr));
                    ui.separator();ui.label(t("More families (ARM, ESP32, RP2040): not implemented in this release.","Diğer aileler (ARM, ESP32, RP2040): bu sürümde henüz yok."));
                    ui.separator();ui.heading(t("Arduino learning path","Arduino öğrenme rehberi"));
                    ui.label(t("1. Create an Uno R3 or Nano Classic project. 2. Inspect the Rust no_std blink example (D13/PB5). 3. F5, trust the project, save and build. 4. Export HEX or use Upload with a verified serial port. The Timer0 example assumes a 16 MHz clock. PIC intrinsics are not Rust AVR APIs.","1. Uno R3 veya klasik Nano projesi oluştur. 2. Rust no_std blink örneğini incele (D13/PB5). 3. F5 ile projeye güven, kaydet ve derle. 4. HEX dışa aktar veya doğrulanmış seri portla Yükle. Timer0 örneği 16 MHz varsayar. PIC intrinsics AVR Rust API değildir."));
                    ui.hyperlink_to("avr-hal examples","https://github.com/Rahix/avr-hal");
                },Panel::Doctor=>self.shell.doctor.ui(ui,tr),Panel::Archive=>self.shell.archive.ui(ui,tr),Panel::Bench=>self.shell.bench.ui(ui,tr,self.artifact.as_ref().map(|a|&a.build)),Panel::GuidedLab=>self.shell.guided.ui(ui,tr),Panel::Feedback=>self.shell.feedback.ui(ui,tr,&self.selected_target),Panel::Workspace=>{}
            }
        });});
        if theme_changed{self.apply_theme(ctx);}
    }
    pub(super) fn request_avr_build(&mut self,project_build:bool)->R<()>{
        if !project_build{return Err("Arduino uses Cargo project builds (F5), not single-file F7".into());}
        if self.shell.avr_job.is_some()||self.shell.upload_job.is_some(){return Err("AVR operation already running".into());}
        if !self.project.as_ref().is_some_and(|p|avr::is_avr(&p.manifest.target)){return Err("Open an Arduino .trs project".into());}
        self.shell.trust_open=true;Ok(())
    }
    pub(super) fn poll_shell(&mut self,ctx:&egui::Context){
        if let Some(job)=&self.shell.avr_job{if let Some(result)=job.poll(){
            self.shell.avr_job=None;match result{Ok(path)=>{
                if !self.shell.avr_stale&&avr::is_avr(&self.selected_target){self.shell.avr_content=fs::read_to_string(&path).ok();if self.shell.avr_content.is_some(){self.shell.avr_hex=Some(path.clone());}self.log(format!("AVR HEX: {}",path.display()),false);}
                else{self.log("AVR build completed for previous workspace; rebuild active project",false);}
            },Err(e)=>self.log(e,true)}
        }else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
        if let Some(job)=&self.shell.update_job{match job.try_recv(){Ok(r)=>{self.shell.update_job=None;match r{Ok(info)=>{self.shell.update_status=if info.is_some(){loc(self.settings.turkish,"Update check completed","Güncelleme denetimi tamamlandı").into()}else{loc(self.settings.turkish,"No downloadable package found for this channel","Bu kanalda indirilebilir paket bulunamadı").into()};self.shell.update_info=info;},Err(e)=>self.shell.update_status=e}},Err(std::sync::mpsc::TryRecvError::Empty)=>ctx.request_repaint_after(std::time::Duration::from_millis(150)),Err(_)=>{self.shell.update_job=None;self.shell.update_status="Update worker disconnected".into();}}}
        if let Some(job)=&self.shell.tool_job{if let Some(r)=job.poll(){self.shell.tool_log=r;self.shell.tool_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
        if let Some(job)=&self.shell.upload_job{if let Some(r)=job.poll(){self.shell.upload_log=r;self.shell.upload_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}}
    }
    pub(super) fn avr_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.shell.trust_open{
            let mut open=true;let mut go=false;
            crate::workbench_style::window(ctx, t("Trust & build Arduino project","Arduino projesine güven ve derle")).open(&mut open).collapsible(false).show(ctx,|ui|{
                ui.label(t("Cargo can execute build scripts and download dependencies. Only build trusted projects. All open changes will be saved first.","Cargo derleme betiklerini çalıştırabilir ve bağımlılık indirebilir. Yalnızca güvendiğin projeleri derle. Önce açık değişiklikler kaydedilir."));
                if let Some(p)=&self.project{ui.monospace(p.root().display().to_string());}
                go=ui.button(t("Trust, save and build","Güven, kaydet ve derle")).clicked();
            });if !open||go{self.shell.trust_open=false;}
            if go{match self.save_all(){Ok(true)=>{if let Some(p)=self.project.clone(){if avr::is_avr(&p.manifest.target){self.invalidate();self.shell.avr_stale=false;self.shell.avr_job=Some(avr::build(p));self.log(t("Cargo AVR build running…","Cargo AVR derleniyor…"),false);}}},Ok(false)=>{},Err(e)=>self.log(e,true)}}
        }
        if self.shell.upload_open && avr::is_avr(&self.selected_target){
            let mut open=true;let mut upload=false;
            crate::workbench_style::window(ctx, t("Arduino upload","Arduino yükleme")).open(&mut open).show(ctx,|ui|{
                ui.label(avr::label(&self.selected_target));ui.label(t("Requires avrdude and a connected compatible board. This overwrites existing firmware.","avrdude ve bağlı uyumlu kart gerekir. Mevcut firmware'in üzerine yazılır."));
                ui.horizontal(|ui|{ui.label(t("Serial port","Seri port"));if ui.text_edit_singleline(&mut self.shell.serial_port).changed(){self.shell.upload_confirm=false;}});
                if self.selected_target==avr::NANO&&ui.checkbox(&mut self.shell.old_bootloader,t("Old Nano bootloader (57600)","Eski Nano bootloader (57600)")).changed(){self.shell.upload_confirm=false;}
                if let Some(p)=&self.shell.avr_hex{ui.small(p.display().to_string());}
                ui.checkbox(&mut self.shell.upload_confirm,t("I verified board and port; authorize upload","Kartı ve portu doğruladım; yüklemeyi onaylıyorum"));
                upload=ui.add_enabled(self.lab.stream.is_none()&&self.shell.upload_confirm&&self.shell.avr_hex.is_some()&&self.shell.upload_job.is_none()&&avr::is_avr(&self.selected_target),egui::Button::new(t("Upload firmware","Firmware yükle"))).clicked();
                ui.separator();
                ui.label(t("USBasp ISP erase removes firmware and bootloader. EEPROM depends on EESAVE.","USBasp ISP silme, yazılımı ve bootloader’ı siler. EEPROM’un korunması EESAVE ayarına bağlıdır."));
                ui.checkbox(&mut self.lab.erase_confirm,t("Authorize chip erase on the connected USBasp target","USBasp’a bağlı hedefte çip silmeyi onaylıyorum"));
                if ui.add_enabled(self.lab.erase_confirm && self.shell.upload_job.is_none() && self.lab.stream.is_none(),egui::Button::new(t("Erase ATmega328P via USBasp","ATmega328P’yi USBasp ile sil"))).clicked(){
                    self.lab.erase_confirm=false;
                    self.shell.upload_job=Some(suite::start("avrdude".into(),["-p","m328p","-c","usbasp","-e"].map(String::from).to_vec()));
                }
                if self.shell.upload_job.is_some(){ui.spinner();}ui.monospace(localization::message(&self.shell.upload_log,tr));
            });self.shell.upload_open=open;if !open{self.lab.erase_confirm=false;}
            if upload{self.shell.upload_confirm=false;if let Some(p)=&self.shell.avr_hex{if self.shell.avr_content.is_none()||fs::read_to_string(p).ok().as_ref()!=self.shell.avr_content.as_ref(){self.shell.upload_log="HEX changed; rebuild".into();}else{match avr::upload_args(&self.selected_target,&self.shell.serial_port,p,self.shell.old_bootloader){Ok(args)=>self.shell.upload_job=Some(suite::start(PathBuf::from("avrdude"),args)),Err(e)=>self.shell.upload_log=e}}}}
        }
    }

}
