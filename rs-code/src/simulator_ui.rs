//! Native simulator window and session stepping. Extracted without changing the render/run order.
use super::*;

impl Ide{
    pub(super) fn simulator_window(&mut self,ctx:&egui::Context){
        let tr=self.settings.turkish;let t=|en,tr_text|loc(tr,en,tr_text);
        if self.suite.simulation.debug{
            let mut open=true;let mut load=false;let mut step=false;let mut reset=false;let mut proteus=false;
            crate::workbench_style::window(ctx, t("RS Simulator Studio","RS Simülasyon Stüdyosu")).open(&mut open).default_width(920.0).default_height(570.0).show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let ready=self.suite.simulation.machine.is_some();
                    load=ui.add_enabled(self.artifact.is_some(),egui::Button::new(t("Load build","Derlemeyi yükle"))).clicked();
                    if ui.add_enabled(ready,egui::Button::new(if self.suite.simulation.running{t("Pause","Duraklat")}else{t("Run","Çalıştır")})).clicked(){self.suite.simulation.running=!self.suite.simulation.running;}
                    step=tool(ui,Icon::Step,t("Step one instruction","Bir komut ilerle"),ready);
                    reset=tool(ui,Icon::Reset,t("Reset simulated CPU","Sanal işlemciyi sıfırla"),ready);
                    if let Some(m)=&self.suite.simulation.machine{ui.separator();ui.monospace(format!("PC {:04X}   W {:02X}   STATUS {:02X}",m.pc,m.w,m.status()));}
                    if ui.button("Proteus").clicked(){proteus=true;}
                    ui.add(egui::Slider::new(&mut self.suite.simulation.sim_budget,100..=50000).logarithmic(true).text(t("Instructions/frame","Komut/kare")));
                });
                if self.suite.simulation.machine.is_none(){ui.label(if self.artifact.is_some(){t("Load the latest build to begin.","Başlamak için son derlemeyi yükle.")}else{t("Build the firmware first.","Önce yazılımı derle.")});}
                if let Some(m)=&mut self.suite.simulation.machine{
                    ui.horizontal_wrapped(|ui|{
                        for (i,label) in [t("Pins","Pinler"),"3D PIC","RAM",t("Trace","Komut izi"),t("Signals","Sinyaller"),t("CPU / Flash","CPU / Flash"),t("3D assembly","3D montaj"),t("Circuit lab","Devre laboratuvarı"),t("Instruments","Ölçüm araçları"),"ADC","UART"].iter().enumerate(){if i<9||m.device.id=="pic16f887"{ui.selectable_value(&mut self.suite.simulation.inspector,i,*label);}}
                    });
                    ui.separator();
                    egui::ScrollArea::both().id_salt(("inspector_body",self.suite.simulation.inspector)).auto_shrink([false,false]).show(ui,|ui|{
                    if self.suite.simulation.momentary && self.suite.simulation.inspector!=0 {self.suite.simulation.inputs=[0;4];}
                    match self.suite.simulation.inspector{
                    0=>{
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Input port","Giriş portu"));
                            for (i,name) in ["PORTA","PORTB","PORTC","PORTD"].iter().enumerate(){if m.device.register(name).is_some(){ui.selectable_value(&mut self.suite.simulation.input_port,i,*name);}}
                        });
                        if ui.checkbox(&mut self.suite.simulation.momentary,t("Hold to press","Basılı tut")).changed() || self.suite.simulation.momentary {self.suite.simulation.inputs=[0;4];}
                        let port=self.suite.simulation.input_port;
                        if port==3&&!m.device.port_d{self.suite.simulation.input_port=0;}
                        let port=self.suite.simulation.input_port;
                        let a=5+port as u16;
                        ui.horizontal_wrapped(|ui|{
                            for bit in 0..8{let mask=1<<bit;let pin=format!("R{}{}",(b'A'+port as u8)as char,bit);
                                let response=ui.add_enabled(m.memory(a+128)&mask!=0,egui::Button::new(pin).selected(self.suite.simulation.inputs[port]&mask!=0)).on_hover_text(t("Click to toggle input level","Giriş seviyesini değiştirmek için tıkla"));if self.suite.simulation.momentary{if response.is_pointer_button_down_on(){self.suite.simulation.inputs[port]|=mask;}}else if response.clicked(){self.suite.simulation.inputs[port]^=mask;}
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
                    10=>self.suite.simulation.uart_studio.show(ui,m,tr),
                    9=>adc_studio::show(ui,m,tr),
                    8=>self.suite.simulation.instruments.show(ui,m,self.suite.simulation.signal_view.capturing(),tr),
                    7=>self.suite.simulation.circuit_lab.show(ui,self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,tr),
                    1=>self.suite.simulation.package_view.show(ui,m,tr),
                    4=>self.suite.simulation.signal_view.show(ui,m,tr),
                    6=>{if let Some(b)=self.artifact.as_ref().and_then(|a|a.hardware.as_ref()).filter(|b|b.target==m.device.id){let _=self.suite.simulation.assembly_preview.show(ui,b,Some(m),false,tr);}else{ui.label(t("Save a supported hardware schematic and build F5 first.","Önce desteklenen donanım şemasını kaydet ve F5 ile derle."));}},
                    5=>{ui.heading(t("CPU state","İşlemci durumu"));for (n,v) in [("PC",m.pc),("WREG",m.w as u16),("STATUS",m.status() as u16),("PCLATH",m.memory(10) as u16),("FSR",m.memory(4) as u16)]{ui.monospace(format!("{n:8} 0x{v:04X}"));}ui.label(format!("{}: {} / 8",t("Stack depth","Yığın derinliği"),m.stack.len()));ui.label(format!("{}: {}",t("Instruction cycles","Komut çevrimleri"),m.cycles));ui.label(format!("{}: {} / {}",t("Image words","İmaj sözcükleri"),m.program.len(),m.device.flash_words));ui.add(egui::ProgressBar::new(m.program.len() as f32/m.device.flash_words as f32).show_percentage());ui.separator();ui.strong(t("Program words around PC","PC çevresindeki program sözcükleri"));for (a,w) in m.program.iter().enumerate().skip((m.pc as usize).saturating_sub(12)).take(25){ui.colored_label(if a==m.pc as usize{ACCENT}else{ui.visuals().text_color()},format!("{a:04X}  {w:04X}"));}},
                    3=>{
                    ui.label(format!("{}   ·   {:.3} ms",m.cycles,m.cycles as f64/1000.0));
                    ui.horizontal(|ui|{
                        ui.label("Breakpoint (HEX)");ui.text_edit_singleline(&mut self.suite.simulation.breakpoint);
                        if ui.button(t("Toggle","Ekle / kaldır")).clicked(){if let Ok(a)=u16::from_str_radix(self.suite.simulation.breakpoint.trim().trim_start_matches("0x"),16){if (a as usize)<m.program.len(){if !m.breakpoints.remove(&a){m.breakpoints.insert(a);}}}}
                        if ui.button(t("Clear","Temizle")).clicked(){m.breakpoints.clear();}
                    });
                    ui.label(format!("Breakpoints: {:?}",m.breakpoints));ui.label(format!("Stack: {:?}",m.stack));
                    ui.separator();
                    ui.collapsing(t("GPIO event trace","GPIO olay geçmişi"),|ui|{
                        for (cycle,v) in m.gpio_events.iter().rev().take(15){ui.monospace(format!("{cycle:>10}  {:08b}",v));}
                    });
                    ui.collapsing(t("Instruction trace","Komut geçmişi"),|ui|{for (cy,pc,w) in m.trace.iter().rev().take(24){ui.monospace(format!("{cy:>9}  {pc:04X}  {w:04X}"));}});
                    }
                    _=>{                        ui.add(egui::Slider::new(&mut self.suite.simulation.ram_bank,0..=3).text("Bank"));
                        egui::Grid::new("ram_values").striped(true).show(ui,|ui|{
                            for row in 0..16{let addr=self.suite.simulation.ram_bank*128+row*8;ui.monospace(format!("{addr:03X}"));for j in 0..8{ui.monospace(format!("{:02X}",m.memory((addr+j)as u16)));}ui.end_row();}
                        });
}
                    }
                    });
                    ui.label(&self.suite.simulation.sim_message);
                }
            });
            if proteus{self.suite.integrations.proteus.open=true;}
            if load{self.suite.simulation.running=false;match self.artifact.as_ref().map(|a|Machine::from_build(&a.build)){Some(Ok(m))=>{self.suite.simulation.inputs=[0;4];self.suite.simulation.circuit_lab.clear();self.suite.simulation.uart_studio=Default::default();self.suite.simulation.machine=Some(m);self.suite.simulation.sim_message.clear();},Some(Err(e))=>self.suite.simulation.sim_message=e,None=>{}}}
            if let Some(m)=&mut self.suite.simulation.machine{
                self.suite.simulation.signal_view.sync(m);if reset{self.suite.simulation.running=false;m.reset();self.suite.simulation.uart_studio=Default::default();self.suite.simulation.inputs=[0;4];self.suite.simulation.circuit_lab.clear();self.suite.simulation.sim_message.clear();}
                self.suite.simulation.circuit_lab.apply(self.artifact.as_ref().and_then(|a|a.hardware.as_ref()),m,self.suite.simulation.inputs);
                if step{self.suite.simulation.running=false;if let Err(e)=m.step(){self.suite.simulation.sim_message=e;}}
                if self.suite.simulation.running{match m.run(self.suite.simulation.sim_budget){Ok(n) if n<self.suite.simulation.sim_budget=>{self.suite.simulation.running=false;self.suite.simulation.sim_message=format!("Stopped at {:04X}",m.pc);},Err(e)=>{self.suite.simulation.running=false;self.suite.simulation.sim_message=e;},_=>{}}ctx.request_repaint_after(std::time::Duration::from_millis(16));}
            }
            self.suite.simulation.debug=open;if !open{self.suite.simulation.running=false;}
        }
    }
}
