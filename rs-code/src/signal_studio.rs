//! Instruction-boundary digital trace viewer. Not an analog or bus-protocol simulator.
use eframe::egui::{self,Color32,RichText,Stroke};
use rustpic::simulator::Machine;
pub struct View{capture:bool,port:usize,mask:u8,window:u64,offset:u64,status:String}
impl Default for View{fn default()->Self{Self{capture:true,port:2,mask:0xff,window:10000,offset:0,status:String::new()}}}
impl View{
 pub fn capturing(&self)->bool{self.capture}
 pub fn sync(&self,m:&mut Machine){m.capture_signals(self.capture);}
 pub fn show(&mut self,ui:&mut egui::Ui,m:&mut Machine,tr:bool){
 let t=|en,translation|crate::loc(tr,en,translation);
 ui.heading(t("Digital signal studio","Dijital sinyal stüdyosu"));
 ui.small(t("Virtual pin samples at instruction boundaries; short sub-instruction pulses may be missed. 4 MHz XT: one instruction cycle = 1 µs.","Komut sınırlarında sanal pin örnekleri; komut çevriminden kısa darbeler kaçabilir. 4 MHz XT: bir komut çevrimi = 1 µs."));
 ui.horizontal_wrapped(|ui|{ui.checkbox(&mut self.capture,t("Capture transitions","Geçişleri kaydet"));if ui.button(t("Clear capture","Kaydı temizle")).clicked(){m.clear_signals();}if ui.button(t("Export CSV","CSV dışa aktar")).clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("simulation-signals.csv").save_file(){self.status=match std::fs::write(p,csv(m)){Ok(())=>t("CSV exported","CSV dışa aktarıldı").into(),Err(e)=>e.to_string()};}}});
 self.sync(m);
 if self.port==3&&!m.device.port_d{self.port=0;}
 ui.horizontal_wrapped(|ui|{for (i,n) in ["PORTA","PORTB","PORTC","PORTD"].iter().enumerate(){if i!=3||m.device.port_d{ui.selectable_value(&mut self.port,i,*n);}}});
 ui.horizontal_wrapped(|ui|{for i in 0..8{let mut enabled=self.mask&(1<<i)!=0;if ui.checkbox(&mut enabled,format!("R{}{}",(b'A'+self.port as u8)as char,i)).changed(){if enabled{self.mask|=1<<i;}else{self.mask&=!(1<<i);}}}});
 ui.add(egui::Slider::new(&mut self.window,100..=1_000_000).logarithmic(true).text(t("Window (µs)","Pencere (µs)")));
 let first=m.signals.front().map(|s|s.cycle).unwrap_or(m.cycles);
 let last=if self.capture{m.cycles}else{m.signals.back().map(|s|s.cycle).unwrap_or(first)};let available=last.saturating_sub(first);self.offset=self.offset.min(available);
 if available>0{ui.add(egui::Slider::new(&mut self.offset,0..=available).text(t("Scroll back (µs)","Geri kaydır (µs)")));}
 let end=last.saturating_sub(self.offset).max(first);let start=end.saturating_sub(self.window).max(first);let span=(end-start).max(1);
 let samples:Vec<_>=m.signals.iter().filter(|s|s.cycle<=end).collect();
 let lanes=self.mask.count_ones().max(1) as f32;
 let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(260.),lanes*31.+32.),egui::Sense::hover());
 let p=ui.painter_at(rect);p.rect_filled(rect,6.,ui.visuals().extreme_bg_color);let x0=rect.left()+54.;let x1=rect.right()-12.;
 let x=|cycle:u64|x0+(x1-x0)*(cycle.saturating_sub(start) as f32/span as f32);
 for j in 0..=5{let xx=x0+(x1-x0)*j as f32/5.;p.line_segment([egui::pos2(xx,rect.top()+18.),egui::pos2(xx,rect.bottom()-8.)],Stroke::new(1.,ui.visuals().widgets.noninteractive.bg_stroke.color));p.text(egui::pos2(xx,rect.top()+3.),egui::Align2::CENTER_TOP,format!("{}",start+span*j/5),egui::FontId::monospace(9.),ui.visuals().text_color());}
 let mut lane=0;
 for bit in 0..8{if self.mask&(1<<bit)==0{continue;}let top=rect.top()+25.+lane as f32*31.;lane+=1;
 p.text(egui::pos2(rect.left()+5.,top+9.),egui::Align2::LEFT_CENTER,format!("R{}{}",(b'A'+self.port as u8)as char,bit),egui::FontId::monospace(12.),ui.visuals().text_color());
 let y=|level:bool|if level{top}else{top+19.};let mask=1<<bit;
 let mut prev=samples.iter().rev().find(|s|s.cycle<=start).map(|s|(s.levels[self.port]&mask!=0,s.directions[self.port]&mask!=0));
 let mut px=x0;let mut edges=0;
 for sample in samples.iter().filter(|s|s.cycle>start){
  let state=(sample.levels[self.port]&mask!=0,sample.directions[self.port]&mask!=0);let xx=x(sample.cycle);
  if let Some(old)=prev{let stroke=Stroke::new(2.,if old.1{Color32::LIGHT_BLUE}else{Color32::LIGHT_GREEN});p.line_segment([egui::pos2(px,y(old.0)),egui::pos2(xx,y(old.0))],stroke);if old.0!=state.0{edges+=1;p.line_segment([egui::pos2(xx,y(old.0)),egui::pos2(xx,y(state.0))],stroke);}}
  prev=Some(state);px=xx;
 }
 if let Some(old)=prev{p.line_segment([egui::pos2(px,y(old.0)),egui::pos2(x1,y(old.0))],Stroke::new(2.,if old.1{Color32::LIGHT_BLUE}else{Color32::LIGHT_GREEN}));}
 if edges>0{p.text(egui::pos2(x1,top+21.),egui::Align2::RIGHT_TOP,format!("{edges} {}",t("edges","kenar")),egui::FontId::monospace(9.),ui.visuals().weak_text_color());}
 }
 ui.horizontal_wrapped(|ui|{ui.colored_label(Color32::LIGHT_BLUE,t("Blue: input","Mavi: giriş"));ui.colored_label(Color32::LIGHT_GREEN,t("Green: output","Yeşil: çıkış"));ui.small(format!("{}: {} | {}: {}",t("Samples","Örnek"),m.signals.len(),t("Discarded old samples","Atılan eski örnek"),m.signal_dropped));});
 if !self.capture{ui.small(t("Capture paused; the interval after the last sample is not recorded.","Kayıt duraklatıldı; son örnek sonrası aralık kaydedilmiyor."));}
 if let Some((period,high,_))=m.ccp2_pwm(){ui.group(|ui|{ui.strong("CCP2 / RC1 PWM");ui.label(format!("{:.2} Hz | {:.2}% | HIGH {:.2} µs",1_000_000./period as f32,100.*high/period as f32,high));ui.add(egui::ProgressBar::new(high/period as f32).show_percentage());});}
 ui.small(&self.status);
 }
}
fn csv(m:&Machine)->String{use std::fmt::Write;let mut s=String::from("cycle,time_us,PORTA,PORTB,PORTC,PORTD,TRISA,TRISB,TRISC,TRISD\n");for p in &m.signals{let _=writeln!(s,"{},{},{},{},{},{},{},{},{},{}",p.cycle,p.cycle,p.levels[0],p.levels[1],p.levels[2],p.levels[3],p.directions[0],p.directions[1],p.directions[2],p.directions[3]);}s}
