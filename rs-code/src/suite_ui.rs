//! Simulator, programmer and optional integrations; preserve frame ordering and early returns.
//! Mechanical extraction; application state remains owned by Ide.
use super::*;

impl Ide{
    pub(super) fn suite_windows(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        let hex=if avr::is_avr(&self.selected_target){self.shell.avr_hex.as_deref().filter(|p|self.shell.avr_content.as_ref().is_some_and(|s|fs::read_to_string(p).ok().as_deref()==Some(s.as_str())))}else{self.artifact.as_ref().and_then(|a|a.output.as_deref().filter(|p|a.build.target==self.selected_target&&fs::read_to_string(p).ok().as_deref()==Some(a.build.hex.as_str())))};
        if let Some((nets,reference))=self.suite.proteus.show(ctx,self.project.as_ref(),hex,tr){self.suite.package_view.set_mapping(nets,reference);self.suite.debug=true;self.suite.inspector=1;}
        if self.suite.program_job.is_some(){
            let mut finished=None;
            if let Some(job)=&self.suite.program_job{while let Some(event)=job.poll(){match event{programmer::Event::Progress(msg)=>{self.suite.program_log.push_str(&msg);self.suite.program_log.push('\n');},programmer::Event::Live(s)=>{self.suite.program_live=s;},programmer::Event::Phase(p,passed)=>{if let Some(s)=&mut self.suite.program_dashboard{s.phase(p,passed);}},programmer::Event::Evidence(e)=>{match e{programmer::Evidence::MemoryRead(image)=>{self.suite.program_readback=Some(image);self.suite.program_memory_page=0;},other=>{if let Some(s)=&mut self.suite.program_dashboard{s.evidence(other);}}}},programmer::Event::Done(report)=>{finished=Some(report);break;}}}}
            if let Some(report)=finished{if let Some(s)=&mut self.suite.program_dashboard{s.finish(&report);}self.suite.program_live.clear();self.settings.program_history.push(memory_tools::History::new(&report,&self.selected_target));if self.settings.program_history.len()>100{let excess=self.settings.program_history.len()-100;self.settings.program_history.drain(..excess);}self.suite.program_log=report.log.clone();self.suite.program_report=Some(report);self.suite.program_job=None;self.suite.program_runtime=false;}else{ctx.request_repaint_after(std::time::Duration::from_millis(150));}
        }
        if let Some(job)=&self.suite.ai_job{if let Some(result)=job.poll(){self.suite.answer=result;self.suite.ai_job=None;}else{ctx.request_repaint_after(std::time::Duration::from_millis(200));}}
        if self.suite.debug{
            let mut open=true;let mut load=false;let mut step=false;let mut reset=false;let mut proteus=false;
            egui::Window::new(t("RS Simulator Studio","RS Simülasyon Stüdyosu")).open(&mut open).default_width(920.0).default_height(570.0).max_size(ctx.screen_rect().size()-egui::vec2(32.,70.)).show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let ready=self.suite.machine.is_some();
                    load=ui.add_enabled(self.artifact.is_some(),egui::Button::new(t("Load build","Derlemeyi yükle"))).clicked();
                    if ui.add_enabled(ready,egui::Button::new(if self.suite.running{t("Pause","Duraklat")}else{t("Run","Çalıştır")})).clicked(){self.suite.running=!self.suite.running;}
                    step=tool(ui,Icon::Step,t("Step one instruction","Bir komut ilerle"),ready);
                    reset=tool(ui,Icon::Reset,t("Reset simulated CPU","Sanal işlemciyi sıfırla"),ready);
                    if let Some(m)=&self.suite.machine{ui.separator();ui.monospace(format!("PC {:04X}   W {:02X}   STATUS {:02X}",m.pc,m.w,m.status()));}
                    if ui.button("Proteus").clicked(){proteus=true;}
                    ui.add(egui::Slider::new(&mut self.suite.sim_budget,100..=50000).logarithmic(true).text(t("Instructions/frame","Komut/kare")));
                });
                if self.suite.machine.is_none(){ui.label(if self.artifact.is_some(){t("Load the latest build to begin.","Başlamak için son derlemeyi yükle.")}else{t("Build the firmware first.","Önce yazılımı derle.")});}
                if let Some(m)=&mut self.suite.machine{
                    ui.horizontal_wrapped(|ui|{
                        for (i,label) in [t("Pins","Pinler"),"3D PIC","RAM",t("Trace","Komut izi"),t("Signals","Sinyaller"),t("CPU / Flash","CPU / Flash"),t("3D assembly","3D montaj"),t("Circuit lab","Devre laboratuvarı"),t("Instruments","Ölçüm araçları"),"ADC","UART"].iter().enumerate(){if i<9||m.device.id=="pic16f887"{ui.selectable_value(&mut self.suite.inspector,i,*label);}}
                    });
                    ui.separator();
                    egui::ScrollArea::both().id_salt(("inspector_body",self.suite.inspector)).auto_shrink([false,false]).show(ui,|ui|{
                    if self.suite.momentary && self.suite.inspector!=0 {self.suite.inputs=[0;4];}
                    match self.suite.inspector{
                    0=>{
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Input port","Giriş portu"));
                            for (i,name) in ["PORTA","PORTB","PORTC","PORTD"].iter().enumerate(){if m.device.register(name).is_some(){ui.selectable_value(&mut self.suite.input_port,i,*name);}}
                        });
                        if ui.checkbox(&mut self.suite.momentary,t("Hold to press","Basılı tut")).changed() || self.suite.momentary {self.suite.inputs=[0;4];}
                        let port=self.suite.input_port;
                        if port==3&&!m.device.port_d{self.suite.input_port=0;}
                        let port=self.suite.input_port;
                        let a=5+port as u16;
                        ui.horizontal_wrapped(|ui|{
                            for bit in 0..8{let mask=1<<bit;let pin=format!("R{}{}",(b'A'+port as u8)as char,bit);
                                let response=ui.add_enabled(m.memory(a+128)&mask!=0,egui::Button::new(pin).selected(self.suite.inputs[port]&mask!=0)).on_hover_text(t("Click to toggle input level","Giriş seviyesini değiştirmek için tıkla"));if self.suite.momentary{if response.is_pointer_button_down_on(){self.suite.inputs[port]|=mask;}}else if response.clicked(){self.suite.inputs[port]^=mask;}
                            }
                        });
                        ui.small(t("Supported circuit switches override manual input bits in the virtual circuit lab.","Sanal devre laboratuvarındaki desteklenen butonlar manuel giriş bitlerine önceliklidir."));
                        ui.separator();
                        egui::Grid::new("port_values").striped(true).show(ui,|ui|{
                            for h in ["Port",t("Level","Seviye"),"TRIS"]{ui.strong(h);}ui.end_row();
                            for name in ["PORTA","PORTB","PORTC","PORTD"]{if let Some(a)=m.device.register(name){ui.label(name);ui.monospace(format!("{:08b}",m.memory(a)));ui.monospace(format!("{:08b}",m.memory(a+128)));ui.end_row();}}
                        });
                        ui.collapsing(t("Peripheral registers","Çevre birimi yazmaçları"),|ui|{
                           for name in ["CCPR2L","CCP2CON","PR2","T2CON"]{if let Some(a)=m.device.register(name){ui.monospace(format!("{name:8}  {:3}",m.memory(a)));}}
                           if let Some((period,high,level))=m.ccp2_pwm(){
                                ui.monospace(format!("RC1  {} Hz   {:.1}%   HIGH {:.2} µs   {}",1_000_000./period as f32,100.*high/period as f32,high,if level{"HIGH"}else{"LOW"}));
                                let (rect,_)=ui.allocate_exact_size(egui::vec2(280.,40.),egui::Sense::hover());
                                let width=rect.width()/2.;
                                for n in 0..2{let x=rect.left()+width*n as f32;let edge=x+width*high/period as f32;
                                    let top=rect.top()+5.;let low=rect.bottom()-5.;let stroke=egui::Stroke::new(2_f32,ACCENT);
                                    if high>0.{ui.painter().line_segment([egui::pos2(x,top),egui::pos2(edge,top)],stroke);}
                                    if high<period as f32{ui.painter().line_segment([egui::pos2(edge,low),egui::pos2(x+width,low)],stroke);}
                                    if high>0.&&high<period as f32{for xx in [x,edge]{ui.painter().line_segment([egui::pos2(xx,low),egui::pos2(xx,top)],stroke);}}
                                }
                           }
                        });
                    }
                    10=>self.suite.uart_studio.show(ui,m,tr),
                    9=>adc_studio::show(ui,m,tr),
                    8=>self.suite.instruments.show(ui,m,self.suite.signal_view.capturing(),tr),
                    7=>self.suite.circuit_lab.show(ui,self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,tr),
                    1=>self.suite.package_view.show(ui,m,tr),
                    4=>self.suite.signal_view.show(ui,m,tr),
                    6=>{if let Some(b)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()).filter(|b|b.target==m.device.id){let _=self.suite.assembly_preview.show(ui,b,Some(m),false,tr);}else{ui.label(t("Save a supported hardware schematic and build F5 first.","Önce desteklenen donanım şemasını kaydet ve F5 ile derle."));}},
                    5=>{ui.heading(t("CPU state","İşlemci durumu"));for (n,v) in [("PC",m.pc),("WREG",m.w as u16),("STATUS",m.status() as u16),("PCLATH",m.memory(10) as u16),("FSR",m.memory(4) as u16)]{ui.monospace(format!("{n:8} 0x{v:04X}"));}ui.label(format!("{}: {} / 8",t("Stack depth","Yığın derinliği"),m.stack.len()));ui.label(format!("{}: {}",t("Instruction cycles","Komut çevrimleri"),m.cycles));ui.label(format!("{}: {} / {}",t("Image words","İmaj sözcükleri"),m.program.len(),m.device.flash_words));ui.add(egui::ProgressBar::new(m.program.len() as f32/m.device.flash_words as f32).show_percentage());ui.separator();ui.strong(t("Program words around PC","PC çevresindeki program sözcükleri"));for (a,w) in m.program.iter().enumerate().skip((m.pc as usize).saturating_sub(12)).take(25){ui.colored_label(if a==m.pc as usize{ACCENT}else{ui.visuals().text_color()},format!("{a:04X}  {w:04X}"));}},
                    3=>{
                    ui.label(format!("{}   ·   {:.3} ms",m.cycles,m.cycles as f64/1000.0));
                    ui.horizontal(|ui|{
                        ui.label("Breakpoint (HEX)");ui.text_edit_singleline(&mut self.suite.breakpoint);
                        if ui.button(t("Toggle","Ekle / kaldır")).clicked(){if let Ok(a)=u16::from_str_radix(self.suite.breakpoint.trim().trim_start_matches("0x"),16){if (a as usize)<m.program.len(){if !m.breakpoints.remove(&a){m.breakpoints.insert(a);}}}}
                        if ui.button(t("Clear","Temizle")).clicked(){m.breakpoints.clear();}
                    });
                    ui.label(format!("Breakpoints: {:?}",m.breakpoints));ui.label(format!("Stack: {:?}",m.stack));
                    ui.separator();
                    ui.collapsing(t("GPIO event trace","GPIO olay geçmişi"),|ui|{
                        for (cycle,v) in m.gpio_events.iter().rev().take(15){ui.monospace(format!("{cycle:>10}  {:08b}",v));}
                    });
                    ui.collapsing(t("Instruction trace","Komut geçmişi"),|ui|{for (cy,pc,w) in m.trace.iter().rev().take(24){ui.monospace(format!("{cy:>9}  {pc:04X}  {w:04X}"));}});
                    }
                    _=>{                        ui.add(egui::Slider::new(&mut self.suite.ram_bank,0..=3).text("Bank"));
                        egui::Grid::new("ram_values").striped(true).show(ui,|ui|{
                            for row in 0..16{let addr=self.suite.ram_bank*128+row*8;ui.monospace(format!("{addr:03X}"));for j in 0..8{ui.monospace(format!("{:02X}",m.memory((addr+j)as u16)));}ui.end_row();}
                        });
}
                    }
                    });
                    ui.label(&self.suite.sim_message);
                }
            });
            if proteus{self.suite.proteus.open=true;}
            if load{self.suite.running=false;match self.artifact.as_ref().map(|a|Machine::from_build(&a.build)){Some(Ok(m))=>{self.suite.inputs=[0;4];self.suite.circuit_lab.clear();self.suite.uart_studio=Default::default();self.suite.machine=Some(m);self.suite.sim_message.clear();},Some(Err(e))=>self.suite.sim_message=e,None=>{}}}
            if let Some(m)=&mut self.suite.machine{
                self.suite.signal_view.sync(m);if reset{self.suite.running=false;m.reset();self.suite.uart_studio=Default::default();self.suite.inputs=[0;4];self.suite.circuit_lab.clear();self.suite.sim_message.clear();}
                self.suite.circuit_lab.apply(self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,self.suite.inputs);
                if step{self.suite.running=false;if let Err(e)=m.step(){self.suite.sim_message=e;}}
                if self.suite.running{match m.run(self.suite.sim_budget){Ok(n) if n<self.suite.sim_budget=>{self.suite.running=false;self.suite.sim_message=format!("Stopped at {:04X}",m.pc);},Err(e)=>{self.suite.running=false;self.suite.sim_message=e;},_=>{}}ctx.request_repaint_after(std::time::Duration::from_millis(16));}
            }
            self.suite.debug=open;if !open{self.suite.running=false;}
        }
        if self.suite.programmer && !avr::is_avr(&self.selected_target){
            let mut open=true;let mut choose=false;let mut scan=false;let mut run=None;let mut save_report=false;let mut save_backup=false;let mut rebuild=false;let mut requested_mode=self.suite.firmware_only;
            let busy=self.suite.program_job.is_some();
            let output=self.artifact.as_ref().and_then(|a|a.output.as_ref().map(|p|(a.build.target.clone(),p.clone(),a.build.hex.clone())));
            let firmware_only=self.firmware_only_active();
            let hardware_electrical=if firmware_only{true}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty(),Err(_)=>false},None=>true}};
            let hardware_ready=if firmware_only{self.firmware_only_ready()}else{match &self.project{Some(p)=>match hardware::load(p){Ok(Some(b))=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.as_ref()==Some(&b))&&!b.findings(&self.selected_target).iter().any(|f|f.error)&&(!self.suite.program_tool_power||b.probe_allowed()),Ok(None)=>!self.hardware.dirty()&&self.artifact.as_ref().is_some_and(|a|a.project_path.as_ref()==Some(&p.path)&&a.hardware.is_none()),Err(_)=>false},None=>true}};
            let mut assembly_ready=true;
            let ready=hardware_ready&&output.as_ref().is_some_and(|(target,path,hex)|target==&self.selected_target&&fs::read_to_string(path).ok().as_deref()==Some(hex.as_str())&&programmer::validate_hex(hex,target).is_ok());
            egui::Window::new(t("RS Hardware Diagnostics / Programmer","RS Donanım Teşhisi / Programlayıcı")).open(&mut open).default_width(720.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{ui.heading(self.selected_target.to_uppercase());ui.separator();ui.label(&self.suite.tool);});
                if (busy||self.suite.program_report.is_some())&&self.suite.program_dashboard.is_some(){
                    if let Some(s)=&self.suite.program_dashboard{programmer_dashboard::show(ui,s,self.suite.program_report.as_ref(),self.suite.program_runtime,tr);}
                    if let Some(report)=&self.suite.program_report{
                        if report.ok&&matches!(report.mode,programmer::Mode::Program|programmer::Mode::Verify){ui.checkbox(&mut self.suite.program_runtime,t("Operator observed expected physical behavior (not measured by IDE)","Beklenen fiziksel davranışı gözlemledim (IDE ölçümü değildir)"));}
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
                    if requested_mode!=self.suite.firmware_only||rebuild{return;}
                }
                ui.heading(t("Safe programming session","Güvenli programlama oturumu"));
                ui.label(t("External 5 V recommended. PICkit 3 power for isolated low-current target only. Never power from two sources. Close MPLAB IPE/IDE before connecting. Tool firmware may be updated by Microchip during connection; no automatic RS Code retry.","Harici 5 V önerilir. PICkit 3 beslemesi yalnız izole düşük akımlı hedef içindir. İki kaynaktan besleme yapma. MPLAB IPE/IDE'yi kapat. Microchip bağlantıda programlayıcı firmware'ini güncelleyebilir; RS Code otomatik tekrar denemez."));
                ui.add_enabled_ui(!busy,|ui|{
                    ui.label(t("1 / Installed IPECMD","1 / Kurulu IPECMD"));
                    ui.collapsing(t("Tool compatibility","Araç uyumluluğu"), |ui| {ui.small(t("PICkit 3: MPLAB X IPE 3.10–6.20; capabilities detected from installed help. Standalone PICkit 3 Programmer v3.10 is a different application.","PICkit 3: MPLAB X IPE 3.10–6.20; yetenekler kurulu CLI yardımından belirlenir. Bağımsız PICkit 3 Programmer v3.10 farklı bir uygulamadır."));});
                    ui.horizontal(|ui|{if ui.text_edit_singleline(&mut self.suite.ipe_path).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}if ui.button(t("Choose","Seç")).clicked(){choose=true;}if ui.button(t("Find installations","Kurulumları bul")).clicked(){scan=true;}});
                    for p in &self.suite.program_paths{if ui.selectable_label(self.suite.ipe_path==p.to_string_lossy(),p.display().to_string()).clicked(){self.suite.ipe_path=p.display().to_string();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}
                    egui::ComboBox::from_id_salt("programmer_tool").selected_text(&self.suite.tool).show_ui(ui,|ui|{for tool in ["PK3","PK4","PK5"]{if ui.selectable_value(&mut self.suite.tool,tool.into(),tool).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}});
                    ui.label(format!("{} · {}",self.selected_target.to_uppercase(),self.suite.tool));
                    if ui.add_enabled(!self.suite.ipe_path.is_empty(),egui::Button::new(t("Discover USB programmer (no target access)","USB programlayıcıyı tara (hedefe erişmez)"))).clicked(){run=Some(programmer::Mode::Discover);}
                    ui.separator();ui.strong(t("2 / Power management and electrical check","2 / Besleme yönetimi ve elektrik kontrolü"));
                    let old_power=self.suite.program_tool_power;
                    ui.horizontal_wrapped(|ui|{
                        ui.radio_value(&mut self.suite.program_tool_power,false,t("External regulated 5 V","Harici regüle 5 V"));
                        ui.radio_value(&mut self.suite.program_tool_power,true,t("PICkit 3 target power","PICkit 3 hedef beslemesi"));
                    });
                    if old_power!=self.suite.program_tool_power{
                        self.suite.program_voltage.clear();self.suite.program_wiring=false;self.suite.program_low_load=false;self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;
                    }
                    if self.suite.program_tool_power{
                        ui.colored_label(Color32::YELLOW,t("PICkit 3 maximum 30 mA; RS Code isolated target policy <=20 mA. No LCD/backlight, motor or external supply.","PICkit 3 en çok 30 mA; RS Code izole hedef politikası <=20 mA. LCD/arka ışık, motor veya harici kaynak bağlama."));
                        ui.horizontal(|ui|{ui.label(t("Requested VDD (V)","İstenen VDD (V)"));if ui.text_edit_singleline(&mut self.suite.program_setpoint).changed(){self.suite.program_voltage.clear();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}});
                        ui.small(t("4.75–5.00 V setpoint; not measured voltage. Probe power may stop after IPECMD exits.","4,75–5,00 V ayar değeri; ölçüm değildir. IPECMD kapanınca besleme kesilebilir."));
                        if ui.checkbox(&mut self.suite.program_low_load,t("Isolated target, load known <=20 mA; all other power sources disconnected","İzole hedef, yükün <=20 mA olduğu doğrulandı; diğer güç kaynakları ayrıldı")).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}
                    }
                    ui.horizontal(|ui|{ui.label(if self.suite.program_tool_power{t("Measured VDD (V), optional","Ölçülen VDD (V), isteğe bağlı")}else{t("Measured VDD (V), required","Ölçülen VDD (V), zorunlu")});if ui.text_edit_singleline(&mut self.suite.program_voltage).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}});
                    if ui.checkbox(&mut self.suite.program_wiring,t("Only selected supply, common ground, correct VPP/PGC/PGD, no conflicting client","Yalnız seçili besleme, ortak GND, doğru VPP/PGC/PGD, başka programlayıcı istemcisi kapalı")).changed(){self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}
                    if self.suite.program_tool_power{
                        ui.small(t("IPECMD/PICkit manages voltage protection for every target operation. Leave manual reading blank if unavailable. Reported faults block success; no independent numeric measurement is implied.","Her hedef işleminde IPECMD/PICkit gerilim koruması kullanılır. Ölçümün yoksa manuel alanı boş bırak. Bildirilen hatalar başarıyı engeller; bağımsız sayısal ölçüm varsayılmaz."));
                    }else{ui.small(t("External supply: measured 4.75–5.25 V required. Never enter guessed voltage.","Harici besleme: ölçülen 4,75–5,25 V zorunlu. Tahmini voltaj girme."));}
                    // Preserve main's five physical ICSP confirmations for modeled
                    // projects without weakening the explicit firmware-only path.
                    if !firmware_only {
                        if let Some(board)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()){
                            let context=format!("{:?}|{}|{}|{}|{}|{}|{}|{}",self.project.as_ref().map(|p|&p.path),self.selected_target,self.suite.tool,self.suite.program_tool_power,self.suite.program_setpoint,self.suite.ipe_path,self.suite.program_voltage,self.suite.program_wiring);
                            ui.push_id("programming_assembly",|ui|{
                                ui.collapsing(t("ICSP connection checklist","ICSP bağlantı kontrol listesi"),|ui|{
                                    assembly_ready=self.suite.wiring_guide.programming(ui,board,&context,tr);
                                });
                                // The checklist must be visibly evaluated this frame.
                                // A collapsed checklist cannot authorize a write.
                            });
                            if !self.suite.wiring_guide.confirmations_ready(board,&context){assembly_ready=false;}
                            if !assembly_ready{self.suite.confirm_program=false;self.lab.erase_confirm=false;ui.colored_label(Color32::YELLOW,t("Complete all five ICSP confirmations before target operations.","Hedef işlemlerinden önce beş ICSP bağlantı onayını tamamla."));}
                        }
                    }else{
                        self.suite.wiring_guide.reset_confirmations();
                    }
                    let check=|mode|programmer::electrical_check(&programmer::Request{exe:PathBuf::new(),tool:self.suite.tool.clone(),target:self.selected_target.clone(),mode,hex:None,voltage:self.suite.program_voltage.clone(),tool_power:self.suite.program_tool_power,setpoint:self.suite.program_setpoint.clone(),low_load:self.suite.program_low_load,wiring:self.suite.program_wiring,confirmed:false,release:false,experimental_id:false}).is_ok();
                    let base=!self.suite.ipe_path.is_empty()&&rustpic::device_info(&self.selected_target).is_some();
                    let enabled=base&&assembly_ready&&hardware_electrical&&check(programmer::Mode::Program);
                    if ui.add_enabled(base&&hardware_electrical&&check(programmer::Mode::Diagnose),egui::Button::new(t("Diagnose / read physical Device ID","Teşhis / fiziksel Device ID oku"))).clicked(){run=Some(programmer::Mode::Diagnose);}
                    ui.separator();ui.strong(t("3 / Firmware & authorization","3 / Firmware ve onay"));
                    if !hardware_ready{ui.colored_label(Color32::LIGHT_RED,if firmware_only{t("Build current project in firmware-only mode.","Güncel projeyi yalnız firmware modunda derle.")}else{t("Hardware model changed, invalid, or incompatible with selected power. Save model and rebuild F5, or explicitly select firmware-only mode.","Donanım modeli değişti, geçersiz veya beslemeyle uyumsuz. Şemayı kaydet ve F5 ile derle ya da açıkça yalnız firmware modunu seç.")});}
                    if let Some((target,path,_))=&output{ui.label(format!("{} | {}",target.to_uppercase(),path.display()));}
                    ui.colored_label(if ready{Color32::LIGHT_GREEN}else{Color32::YELLOW},if ready{t("Fresh native HEX passed checksum, bounds and config checks","Güncel HEX checksum, adres ve config denetiminden geçti")}else{t("Build F5 / export fresh HEX before writing","Yazmadan önce F5 ile derle / güncel HEX dışa aktar")});
                    ui.checkbox(&mut self.suite.program_release,t("Request release from reset on verification (-OL); only with safe loads","Doğrulamada resetten çıkar (-OL); yalnız güvenli yüklerle"));
                    ui.collapsing(t("Advanced / experimental programming","Gelişmiş / deneysel programlama"),|ui|{
                        if ui.checkbox(&mut self.suite.experimental_id,t("Attempt once if physical ID reads 0x0000 or 0x3FFF","Fiziksel ID 0x0000 veya 0x3FFF ise bir kez yazmayı dene")).changed(){self.suite.confirm_program=false;}
                        if self.suite.experimental_id{ui.colored_label(Color32::YELLOW,t("Only for a physically checked, isolated, known model and healthy target. Never use on a hot or suspected shorted device. Wrong model, supply faults and other errors still block. Identity remains unverified; no success claim or reset release without identity.","Yalnız fiziksel modeli doğrulanmış, izole ve sağlıklı hedefte kullan. Isınan veya kısa devre şüpheli hedefte kullanma. Yanlış model, besleme ve diğer hatalar yine engellenir. Kimlik doğrulanmamış kalır; kimlik yoksa başarı veya resetten çıkarma yok."));}
                    });
                    ui.checkbox(&mut self.suite.confirm_program,if self.suite.experimental_id{t("I verified the physical model, isolated healthy target and accept experimental write/erase risk","Fiziksel modeli, izole sağlıklı hedefi doğruladım; deneysel yazma/silme riskini kabul ediyorum")}else{t("Authorize program (may erase previous firmware/EEPROM)","Programlamayı onaylıyorum (önceki firmware/EEPROM silinebilir)")});
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(enabled&&ready&&self.suite.confirm_program,egui::Button::new(if self.suite.experimental_id{t("Experimental program attempt","Deneysel programlama denemesi")}else{t("Program + independent verify","Programla + bağımsız doğrula")})).clicked(){run=Some(programmer::Mode::Program);}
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
                if let Some(report)=&self.suite.program_report{
                    if self.suite.program_dashboard.is_none(){ui.colored_label(if report.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},localization::message(&report.summary,tr));}
                    if let Some((_,target_log))=report.log.split_once("=== Read physical Device ID"){show_program_diagnostics(ui,target_log,tr);}
                    else if !report.ok{ui.small(t("Target telemetry unavailable; inspect session result.","Hedef ölçümü yok; oturum sonucunu incele."));}
                }
                if let Some(image)=&self.suite.program_readback{
                    ui.collapsing(t("Memory viewer / readback","Bellek görüntüleyicisi / okunan yedek"),|ui|{
                        ui.label(format!("{} | {} {}",image.target.to_uppercase(),image.bytes.len(),t("address bytes","adres baytı")));
                        ui.small(t("Readback snapshot, not live memory. Unreported addresses are not assumed blank.","Okuma anındaki kopya, canlı bellek değil. Bildirilmeyen adresler boş varsayılmaz."));
                        if ui.button(t("Export original readback HEX (new file)","Orijinal HEX yedeğini dışa aktar (yeni dosya)")).clicked(){save_backup=true;}
                        let rows:Vec<_>=image.bytes.keys().map(|a|a/2).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                        let pages=rows.len().div_ceil(64).max(1);self.suite.program_memory_page=self.suite.program_memory_page.min(pages-1);
                        ui.horizontal(|ui|{if ui.add_enabled(self.suite.program_memory_page>0,egui::Button::new("◀")).clicked(){self.suite.program_memory_page-=1;}ui.label(format!("{} / {}",self.suite.program_memory_page+1,pages));if ui.add_enabled(self.suite.program_memory_page+1<pages,egui::Button::new("▶")).clicked(){self.suite.program_memory_page+=1;}});
                        egui::ScrollArea::vertical().id_salt("readback_memory").max_height(240.).show(ui,|ui|{egui::Grid::new("readback_words").striped(true).show(ui,|ui|{
                            ui.strong(t("Word address","Sözcük adresi"));ui.strong(t("Raw word","Ham sözcük"));ui.end_row();
                            for a in rows.iter().skip(self.suite.program_memory_page*64).take(64){ui.monospace(format!("0x{a:04X}"));ui.monospace(image.word(*a).map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into()));ui.end_row();}
                        });});
                    });
                }
                ui.collapsing(t("Configuration words / offline draft","Yapılandırma sözcükleri / çevrimdışı taslak"),|ui|{
                    if let Some(dev)=rustpic::device_info(&self.selected_target){
                        for (addr,value) in dev.config(){let read=self.suite.program_readback.as_ref().filter(|i|i.target==self.selected_target).and_then(|i|i.word(addr as u32));ui.monospace(format!("0x{addr:04X} | {} 0x{value:04X} | {} {}",t("Compiler","Derleyici"),t("Readback","Okunan"),read.map(|v|format!("0x{v:04X}")).unwrap_or_else(||"—".into())));}
                        ui.label(t("Draft raw 14-bit word (hex, analysis only)","Taslak ham 14 bit sözcük (hex, yalnız analiz)"));
                        ui.text_edit_singleline(&mut self.suite.program_config_draft);
                        if let Ok(v)=u16::from_str_radix(self.suite.program_config_draft.trim().trim_start_matches("0x"),16){if v<=0x3fff{ui.monospace(format!("{v:014b}"));ui.small(t("Draft does not change the compiler or hardware.","Taslak derleyiciyi veya donanımı değiştirmez."));}else{ui.colored_label(Color32::LIGHT_RED,t("Outside 14-bit range","14 bit aralığı dışında"));}}
                        ui.small(t("Device-specific fuse editing and hardware writes are not qualified; compiler safety profile remains enforced.","Cihaza özgü fuse düzenleme ve donanıma yazma doğrulanmadı; derleyicinin güvenli profili korunuyor."));
                    }
                });
                ui.collapsing(t("Session history (local, last 100)","Oturum geçmişi (yerel, son 100)"),|ui|{
                    let history=&self.settings.program_history;
                    let ok=history.iter().filter(|x|x.ok).count();ui.label(format!("{}: {} | {}: {ok} | {}: {}",t("Total","Toplam"),history.len(),t("Successful","Başarılı"),t("Unsuccessful","Başarısız"),history.len()-ok));
                    egui::ScrollArea::vertical().id_salt("program_history").max_height(200.).show(ui,|ui|{for x in history.iter().rev(){ui.horizontal_wrapped(|ui|{ui.colored_label(if x.ok{Color32::LIGHT_GREEN}else{Color32::LIGHT_RED},format!("{} · {}",x.target.to_uppercase(),localization::message(&x.mode,tr)));ui.small(format!("{:.1} s | UTC epoch {}",x.seconds,x.epoch));});ui.small(localization::message(&x.summary,tr));ui.separator();}});
                    if ui.button(t("Copy history as JSON","Geçmişi JSON olarak kopyala")).clicked(){if let Ok(s)=serde_json::to_string_pretty(history){ui.ctx().copy_text(s);}}
                });
                if busy&&!self.suite.program_live.is_empty(){egui::CollapsingHeader::new(t("Live tool output (when flushed)","Canlı araç çıktısı (yazıldıkça)")).default_open(true).show(ui,|ui|{egui::ScrollArea::vertical().id_salt("live_ipe").max_height(180.).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::message(&self.suite.program_live,tr));});});}
                ui.collapsing(t("Analyze external MPLAB log (offline)","Harici MPLAB logunu analiz et (çevrimdışı)"),|ui|{
                    ui.add(egui::TextEdit::multiline(&mut self.suite.program_pasted_log).desired_rows(4).hint_text(t("Paste Microchip log here","Microchip logunu buraya yapıştır")));
                    show_program_diagnostics(ui,&self.suite.program_pasted_log,tr);
                });
                egui::CollapsingHeader::new(t("Detailed session output","Ayrıntılı oturum çıktısı")).default_open(false).show(ui,|ui|{
                    egui::ScrollArea::vertical().id_salt("localized_program_log").max_height(300.0).stick_to_bottom(true).show(ui,|ui|{ui.monospace(localization::session(&self.suite.program_log,tr));});
                });
                ui.collapsing(t("Raw Microchip / IPECMD technical log","Ham Microchip / IPECMD teknik kaydı"),|ui|{if ui.button(t("Copy raw log","Ham kaydı kopyala")).clicked(){ui.ctx().copy_text(self.suite.program_log.clone());}egui::ScrollArea::vertical().id_salt("raw_program_log").max_height(240.0).show(ui,|ui|{ui.monospace(&self.suite.program_log);});});
            });self.suite.programmer=open||busy;
            if !busy&&requested_mode!=self.suite.firmware_only{self.set_firmware_only(requested_mode);}
            if !busy&&rebuild{self.action(Action::BuildProject);}
            if !open{self.lab.erase_confirm=false;self.suite.confirm_program=false;self.suite.experimental_id=false;self.suite.wiring_guide.reset_confirmations();}
            if scan{self.suite.program_paths=programmer::discover_paths();if self.suite.program_paths.is_empty(){self.suite.program_log="No standard installation found. Choose ipecmd.exe manually.".into();}}
            if choose{if let Some(p)=FileDialog::new().add_filter("IPECMD",&["exe"]).pick_file(){self.suite.ipe_path=p.display().to_string();self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;}}
            if save_backup{if let Some(image)=&self.suite.program_readback{if let Some(path)=FileDialog::new().add_filter("Intel HEX",&["hex"]).set_file_name("readback.hex").save_file(){if let Err(e)=image.save_new(&path){self.log(e,true);}else{self.log(t("Readback exported","Bellek yedeği dışa aktarıldı"),false);}}}}
            if save_report{if let Some(report)=&self.suite.program_report{if let Some(p)=FileDialog::new().set_file_name("RS_Programmer_Session.txt").save_file(){let summary=self.suite.program_dashboard.as_ref().map(|s|s.summary(Some(report),self.suite.program_runtime,tr)).unwrap_or_default();let data=format!("{summary}\n\n=== RAW IPECMD LOG ===\n{}\nRuntime observation (manual): {}\n",report.log,self.suite.program_runtime);if let Err(e)=fs::write(p,data){self.log(e.to_string(),true);}}}}
            if let Some(mode)=run{
                if !matches!(mode,programmer::Mode::Discover|programmer::Mode::Diagnose)&&(!assembly_ready||requested_mode!=firmware_only||rebuild){
                    self.log(t("Confirm current wiring and rebuild before target operations","Hedef işlemleri öncesi güncel bağlantıyı doğrula ve yeniden derle"),true);return;
                }
                let hex=if ready{output.map(|(_,_,hex)|hex)}else{None};
                let confirmed=match mode{programmer::Mode::Program=>self.suite.confirm_program,programmer::Mode::Erase=>self.lab.erase_confirm,_=>false};
                let request=programmer::Request{exe:PathBuf::from(&self.suite.ipe_path),tool:self.suite.tool.clone(),target:self.selected_target.clone(),mode,hex,voltage:self.suite.program_voltage.clone(),tool_power:self.suite.program_tool_power,setpoint:self.suite.program_setpoint.clone(),low_load:self.suite.program_low_load,wiring:self.suite.program_wiring,confirmed,release:self.suite.program_release&&matches!(mode,programmer::Mode::Program|programmer::Mode::Verify),experimental_id:mode==programmer::Mode::Program&&self.suite.experimental_id};
                self.suite.confirm_program=false;self.suite.experimental_id=false;self.lab.erase_confirm=false;self.suite.program_report=None;self.suite.program_log.clear();self.suite.program_runtime=false;
                self.suite.debug=false;self.suite.running=false;self.suite.market=false;self.suite.assistant=false;
                if mode==programmer::Mode::Read{self.suite.program_readback=None;self.suite.program_memory_page=0;}self.suite.program_live.clear();
                self.suite.program_dashboard=Some(programmer_dashboard::Session::new(&request));
                self.suite.program_job=Some(programmer::start(request));
            }
        }
        if self.suite.market{
            let mut open=true;
            egui::Window::new(t("RS Extension Library","RS Eklenti Kütüphanesi")).open(&mut open).default_width(680.0).max_height((ctx.screen_rect().height()-80.).max(200.)).vscroll(true).show(ctx,|ui|{
                ui.label(t("Offline curated packages; no remote registry or executable plug-ins.","Çevrimdışı seçilmiş paketler; uzak mağaza veya çalıştırılabilir eklenti yok."));
                ui.add(egui::TextEdit::singleline(&mut self.suite.market_query).hint_text(t("Search packages","Paket ara")));
                let q=self.suite.market_query.to_lowercase();
                ui.label(format!("{}: {} | {}: {}",t("Official offline packages","Resmî çevrimdışı paketler"),suite::catalog().len(),t("Installed","Kurulu"),self.settings.extensions.len()));
                if ui.button(t("Manage installed / import local","Kurulu eklentileri yönet / yerel içe aktar")).clicked(){self.extensions_open=true;}
                for p in suite::catalog().into_iter().filter(|p|p.name.to_lowercase().contains(&q)||p.id.contains(&q)){
                    ui.separator();ui.heading(&p.name);ui.small(format!("{} · v{} · {} {}",p.id,p.version,p.snippets.len(),t("snippets","kod parçacığı")));ui.collapsing(t("Contents / examples","İçerik / örnekler"),|ui|{for s in &p.snippets{ui.strong(&s.prefix);ui.small(&s.description);}});
                    let installed=self.settings.extensions.iter().any(|e|e.id==p.id);
                    if ui.add_enabled(!installed,egui::Button::new(if installed{t("Installed","Kurulu")}else{t("Install package","Paketi kur")})).clicked(){self.settings.extensions.push(p);}
                }
                ui.separator();ui.label(t("Theme collection","Tema koleksiyonu"));
                for theme in THEMES{if ui.selectable_value(&mut self.settings.theme,theme,theme.name()).changed(){self.apply_theme(ctx);}}
            });self.suite.market=open;
        }
        if self.suite.assistant{
            let mut open=true;let mut ask=false;
            egui::Window::new("RS Intelligence").open(&mut open).default_width(660.0).max_height((ctx.screen_rect().height()-80.).max(160.)).vscroll(true).show(ctx,|ui|{
                ui.label(t("Optional Ollama CLI assistant. Requires installed Ollama and a local model. No automatic edits; model output can be wrong. Ollama configuration determines whether a model is local or remote.","İsteğe bağlı Ollama CLI asistanı. Ollama ve yerel model gerekir. Otomatik düzenleme yok; model yanılabilir. Yerel/uzak çalışma Ollama yapılandırmasına bağlıdır."));
                ui.horizontal(|ui|{ui.label("Model");ui.text_edit_singleline(&mut self.suite.model);});
                ui.checkbox(&mut self.suite.include_source,t("Include active source in prompt","Aktif kaynağı isteme dahil et"));
                ui.add(egui::TextEdit::multiline(&mut self.suite.prompt).desired_rows(4).hint_text(t("Ask about PIC code...","PIC kodu hakkında sor...")));
                if ui.add_enabled(self.suite.ai_job.is_none()&&!self.suite.prompt.trim().is_empty(),egui::Button::new(t("Ask Ollama","Ollama'ya sor"))).clicked(){ask=true;}
                if self.suite.ai_job.is_some(){ui.spinner();}
                if ui.button(t("Copy answer","Yanıtı kopyala")).clicked(){ctx.copy_text(self.suite.answer.clone());}
                egui::ScrollArea::vertical().max_height(350.0).show(ui,|ui|{ui.label(&self.suite.answer);});
            });self.suite.assistant=open;
            if ask{
                let model=self.suite.model.trim().to_owned();
                if model.is_empty()||model.starts_with('-')||model.contains("cloud")||!model.chars().all(|c|c.is_ascii_alphanumeric()||":._/-".contains(c)){self.suite.answer="Choose a valid local model name".into();}
                else{
                    let code=if self.suite.include_source{self.active_doc().map(|d|d.text.chars().take(20_000).collect::<String>()).unwrap_or_default()}else{String::new()};
                    let prompt=format!("You are an embedded programming assistant. RustPIC is a limited u8 Rust subset, not rustc. Target {} XT 4MHz. Use explicit u8 bindings, wrapping_add/sub, read_reg/write_reg, literal delay_ms, simple functions. Explain limitations and do not claim hardware verification.\nQuestion: {}\nSource (if opted in):\n{}",self.selected_target,self.suite.prompt,code);
                    self.suite.ai_job=Some(suite::start(PathBuf::from("ollama"),vec!["run".into(),model,prompt]));
                }
            }
        }
    }

}
