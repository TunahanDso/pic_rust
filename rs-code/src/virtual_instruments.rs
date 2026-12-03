//! Virtual instruments over the instruction-boundary GPIO transition history.
//! The voltage model is an optional ideal logic mapping, never an analog solver.
use eframe::egui::{self,Color32,Stroke};
use rustpic::simulator::{Machine,SignalSample};
use std::collections::VecDeque;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Pin{port:usize,bit:u8}
impl Pin{
 fn name(self)->String{format!("R{}{}",(b'A'+self.port as u8)as char,self.bit)}
 fn read(self,s:&SignalSample)->bool{s.levels[self.port]&(1u8<<self.bit)!=0}
 fn direction(self,s:&SignalSample)->bool{s.directions[self.port]&(1u8<<self.bit)!=0}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Trigger{Free,Rising,Falling}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Point{cycle:u64,high:bool,input:bool}
fn points(samples:&VecDeque<SignalSample>,pin:Pin)->Vec<Point>{
 let mut out:Vec<Point>=Vec::new();
 for s in samples{
  let v=Point{cycle:s.cycle,high:pin.read(s),input:pin.direction(s)};
  if let Some(last)=out.last_mut(){if last.cycle==v.cycle{*last=v;continue;}}
  out.push(v);
 }
 // Coalesce unrelated channel transitions after resolving same-cycle samples.
 let mut last=None;
 out.retain(|p|{let state=(p.high,p.input);if last==Some(state){false}else{last=Some(state);true}});
 out
}
fn bounds(samples:&VecDeque<SignalSample>,cycles:u64,capture:bool)->Option<(u64,u64)>{
 let start=samples.front()?.cycle;
 let end=if capture{cycles}else{samples.back()?.cycle};
 (end>=start).then_some((start,end))
}
fn window(p:&[Point],first:u64,end:u64,width:u64,trigger:Trigger)->(u64,u64,bool){
 if trigger!=Trigger::Free{
  let pre=width/4;let post=width-pre;
  for w in p.windows(2).rev(){
   let old=w[0];let new=w[1];let at=new.cycle;
   let hit=match trigger{Trigger::Rising=>!old.high&&new.high,Trigger::Falling=>old.high&&!new.high,_=>false};
   if hit&&at>=first.saturating_add(pre)&&at.saturating_add(post)<=end{return(at-pre,at+post,true);}
  }
 }
 (end.saturating_sub(width).max(first),end,false)
}
/// Closed intervals at the window bounds, including a held state at the right edge.
/// Returns no data if no baseline is known.
fn clip(p:&[Point],start:u64,end:u64)->Vec<Point>{
 if end<start{return vec![];}
 let Some(initial)=p.iter().rev().find(|x|x.cycle<=start)else{return vec![];};
 let mut out=vec![Point{cycle:start,..*initial}];
 out.extend(p.iter().copied().filter(|x|x.cycle>start&&x.cycle<=end));
 if let Some(last)=out.last().copied(){if last.cycle<end{out.push(Point{cycle:end,..last});}}
 out
}
#[derive(Default,Debug)]
struct Stats{span:u64,high:u64,rises:usize,falls:usize,period:Option<f64>,high_width:Option<f64>,low_width:Option<f64>,direction_changes:usize}
fn mean(values:&[u64])->Option<f64>{if values.is_empty(){None}else{Some(values.iter().map(|&x|x as f64).sum::<f64>()/values.len() as f64)}}
fn stats(p:&[Point])->Stats{
 let mut s=Stats::default();let(mut last_rise,mut last_fall)=(None,None);
 let(mut periods,mut highs,mut lows)=(Vec::new(),Vec::new(),Vec::new());
 for w in p.windows(2){
  let a=w[0];let b=w[1];let dt=b.cycle.saturating_sub(a.cycle);
  s.span+=dt;if a.high{s.high+=dt;}
  if a.input!=b.input{s.direction_changes+=1;}
  if a.high==b.high{continue;}
  if b.high{
   s.rises+=1;if let Some(r)=last_rise{if b.cycle>r{periods.push(b.cycle-r);}}
   if let Some(f)=last_fall{if b.cycle>f{lows.push(b.cycle-f);}}last_rise=Some(b.cycle);
  }else{
   s.falls+=1;if let Some(r)=last_rise{if b.cycle>r{highs.push(b.cycle-r);}}last_fall=Some(b.cycle);
  }
 }
 // Mixed input/output windows still report observed duty and edge count, but
 // don't present a periodic waveform characterization across direction changes.
 if s.direction_changes==0{s.period=mean(&periods);s.high_width=mean(&highs);s.low_width=mean(&lows);}
 s
}
fn metric(x:Option<f64>,unit:&str)->String{x.map(|v|format!("{v:.2} {unit}")).unwrap_or_else(||"—".into())}
fn duty(s:&Stats)->Option<f64>{(s.span>0).then(||s.high as f64/s.span as f64)}
fn csv(a:&[Point],b:&[Point],pa:Pin,pb:Pin)->String{
 use std::fmt::Write;
 let mut out=String::from("channel,pin,time_us,logic,direction\n");
 for (channel,pin,data) in [("A",pa,a),("B",pb,b)]{for p in data{let _=writeln!(out,"{channel},{},{},{},{}",pin.name(),p.cycle,u8::from(p.high),if p.input{"IN"}else{"OUT"});}}
 out
}
pub struct View{a:Pin,b:Pin,dual:bool,width:u64,offset:u64,trigger:Trigger,ideal:bool,vdd:f64,status:String}
impl Default for View{fn default()->Self{Self{a:Pin{port:2,bit:1},b:Pin{port:3,bit:0},dual:true,width:20000,offset:0,trigger:Trigger::Free,ideal:false,vdd:5.,status:String::new()}}}
fn choose(ui:&mut egui::Ui,id:&str,p:&mut Pin,m:&Machine){
 if p.port==3&&!m.device.port_d{p.port=0;}
 egui::ComboBox::from_id_salt(id).selected_text(p.name()).show_ui(ui,|ui|{
  for port in 0..if m.device.port_d{4}else{3}{for bit in 0..8{let pin=Pin{port,bit};ui.selectable_value(p,pin,pin.name());}}
 });
}
impl View{
 pub fn show(&mut self,ui:&mut egui::Ui,m:&Machine,capture:bool,tr:bool){
  let t=|en,translation|crate::loc(tr,en,translation);
  ui.heading(t("RS Virtual Instruments","RS Sanal Ölçüm Araçları"));
  ui.small(t("Instruction-boundary digital scope. 4 MHz XT: 1 cycle = 1 µs. Sub-cycle pulses and analog behavior are not modeled.","Komut sınırında dijital osiloskop. 4 MHz XT: 1 çevrim = 1 µs. Çevrim altı darbeler ve analog davranış modellenmez."));
  ui.horizontal_wrapped(|ui|{ui.strong("CH A");choose(ui,"instrument_a",&mut self.a,m);ui.checkbox(&mut self.dual,"CH B");if self.dual{choose(ui,"instrument_b",&mut self.b,m);}});
  ui.horizontal_wrapped(|ui|{ui.label(t("Trigger A","A tetikleme"));for (v,n) in [(Trigger::Free,t("Free","Serbest")),(Trigger::Rising,t("Rising","Yükselen")),(Trigger::Falling,t("Falling","Düşen"))]{ui.selectable_value(&mut self.trigger,v,n);}});
  ui.add(egui::Slider::new(&mut self.width,10..=1_000_000).logarithmic(true).text(t("Time window (µs)","Zaman penceresi (µs)")));
  let Some((first,last))=bounds(&m.signals,m.cycles,capture)else{ui.label(t("No capture. Enable transition capture in Signals.","Kayıt yok. Sinyaller sekmesinde geçiş kaydını aç."));return;};
  if !capture{ui.colored_label(Color32::YELLOW,t("Capture paused: analysis ends at last retained sample.","Kayıt duraklatıldı: analiz son saklanan örnekte biter."));}
  self.offset=self.offset.min(last-first);
  ui.horizontal_wrapped(|ui|{if ui.button(t("Latest","En son")).clicked(){self.offset=0;}if last>first{ui.add(egui::Slider::new(&mut self.offset,0..=last-first).text(t("History (µs)","Geçmiş (µs)")));}});
  let a=points(&m.signals,self.a);let b=points(&m.signals,self.b);
  let (start,end,locked)=window(&a,first,last-self.offset,self.width,self.trigger);
  let ca=clip(&a,start,end);let cb=if self.dual{clip(&b,start,end)}else{vec![]};
  ui.horizontal_wrapped(|ui|{ui.monospace(format!("{start} – {end} µs"));ui.label(if self.trigger==Trigger::Free{t("Free running","Serbest")}else if locked{t("Triggered","Tetiklendi")}else{t("No complete trigger window","Tam tetikleme penceresi yok")});ui.small(format!("{}: {}",t("Dropped samples","Atılan örnekler"),m.signal_dropped));});
  let lanes=if self.dual{2}else{1};
  let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(260.),if lanes==2{166.}else{106.}),egui::Sense::hover());
  let painter=ui.painter_at(rect);painter.rect_filled(rect,5.,ui.visuals().extreme_bg_color);
  let left=rect.left()+55.;let right=rect.right()-12.;let span=(end-start).max(1);
  let x=|c:u64|left+(right-left)*((c-start)as f64/span as f64)as f32;
  for i in 0..=5{let xx=left+(right-left)*i as f32/5.;painter.line_segment([egui::pos2(xx,rect.top()+20.),egui::pos2(xx,rect.bottom()-10.)],Stroke::new(1.,ui.visuals().widgets.noninteractive.bg_stroke.color));painter.text(egui::pos2(xx,rect.top()+3.),egui::Align2::CENTER_TOP,format!("{}",start+(end-start)*i/5),egui::FontId::monospace(9.),ui.visuals().text_color());}
  if locked{let xx=x(start+self.width/4);painter.line_segment([egui::pos2(xx,rect.top()+20.),egui::pos2(xx,rect.bottom()-10.)],Stroke::new(1.5,Color32::YELLOW));}
  for (i,(pin,data,color)) in [(self.a,&ca,Color32::LIGHT_GREEN),(self.b,&cb,Color32::LIGHT_BLUE)].into_iter().take(lanes).enumerate(){
   let top=rect.top()+31.+i as f32*60.;let y=|high:bool|if high{top}else{top+32.};
   painter.text(egui::pos2(rect.left()+5.,top+15.),egui::Align2::LEFT_CENTER,pin.name(),egui::FontId::monospace(12.),color);
   for w in data.windows(2){let a=w[0];let b=w[1];let stroke=Stroke::new(2.,color);painter.line_segment([egui::pos2(x(a.cycle),y(a.high)),egui::pos2(x(b.cycle),y(a.high))],stroke);if a.high!=b.high{painter.line_segment([egui::pos2(x(b.cycle),y(a.high)),egui::pos2(x(b.cycle),y(b.high))],stroke);}}
  }
  ui.separator();ui.heading(t("Digital multimeter / timing","Dijital multimetre / zamanlama"));
  ui.checkbox(&mut self.ideal,t("Ideal logic voltage model (0 / VDD)","İdeal lojik gerilim modeli (0 / VDD)"));
  if self.ideal{ui.add(egui::Slider::new(&mut self.vdd,1.0..=5.5).text("VDD (V)"));ui.small(t("Calculated equivalent only; not a measured voltage, current or resistance.","Yalnız hesaplanan eşdeğer; ölçülen gerilim, akım veya direnç değildir."));}
  egui::Grid::new("instrument_stats").striped(true).show(ui,|ui|{
   ui.strong(t("Quantity","Büyüklük"));ui.strong("CH A");if self.dual{ui.strong("CH B");}ui.end_row();
   let sa=stats(&ca);let sb=stats(&cb);
   let rows=[(t("Observed time","Gözlenen süre"),metric((sa.span>0).then_some(sa.span as f64),"µs"),metric((sb.span>0).then_some(sb.span as f64),"µs")),
    ("Duty HIGH",metric(duty(&sa).map(|d|d*100.),"%"),metric(duty(&sb).map(|d|d*100.),"%")),
    (t("Period (rise to rise)","Periyot (yükselenden yükselene)"),metric(sa.period,"µs"),metric(sb.period,"µs")),
    (t("Frequency","Frekans"),metric(sa.period.map(|p|1_000_000./p),"Hz"),metric(sb.period.map(|p|1_000_000./p),"Hz")),
    (t("Mean complete HIGH","Tam HIGH darbe ort."),metric(sa.high_width,"µs"),metric(sb.high_width,"µs")),
    (t("Mean complete LOW","Tam LOW darbe ort."),metric(sa.low_width,"µs"),metric(sb.low_width,"µs")),
    (t("Rising / falling edges","Yükselen / düşen kenar"),format!("{} / {}",sa.rises,sa.falls),format!("{} / {}",sb.rises,sb.falls)),
    (t("Direction changes","Yön değişimi"),sa.direction_changes.to_string(),sb.direction_changes.to_string())];
   for (name,a,b) in rows{ui.label(name);ui.monospace(a);if self.dual{ui.monospace(b);}ui.end_row();}
   if self.ideal{for (name,a,b) in [(t("Ideal DC mean","İdeal DC ort."),duty(&sa).map(|d|self.vdd*d),duty(&sb).map(|d|self.vdd*d)),("Ideal RMS",duty(&sa).map(|d|self.vdd*d.sqrt()),duty(&sb).map(|d|self.vdd*d.sqrt()))]{ui.label(name);ui.monospace(metric(a,"V"));if self.dual{ui.monospace(metric(b,"V"));}ui.end_row();}}
  });
  ui.small(t("Duty is time-weighted over the displayed window. Period and pulse width require complete observed edges; no periodicity claim for irregular signals. Mixed direction windows suppress period/pulse metrics.","Duty görüntülenen pencerenin süre ağırlıklı oranıdır. Periyot ve darbe genişliği tam gözlenen kenarlar gerektirir; düzensiz sinyallerde periyodiklik iddiası yoktur. Yön değişimli pencerede periyot/darbe ölçümleri gösterilmez."));
  if ui.add_enabled(end>start&&!ca.is_empty(),egui::Button::new(t("Export window CSV","Pencereyi CSV aktar"))).clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("virtual-instruments.csv").save_file(){self.status=match std::fs::write(p,csv(&ca,&cb,self.a,self.b)){Ok(())=>t("CSV exported","CSV dışa aktarıldı").into(),Err(e)=>e.to_string()};}}
  ui.small(&self.status);
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn p(cycle:u64,high:bool)->Point{Point{cycle,high,input:false}}
 #[test]fn time_weighted_and_complete_pulses(){
  let s=stats(&[p(0,false),p(2,true),p(5,false),p(12,true),p(15,false),p(20,false)]);
  assert_eq!((s.span,s.high,s.rises,s.falls),(20,6,2,2));assert_eq!(duty(&s),Some(0.3));assert_eq!(s.period,Some(10.));assert_eq!(s.high_width,Some(3.));assert_eq!(s.low_width,Some(7.));
 }
 #[test]fn clipping_and_trigger(){
  let a=[p(0,false),p(10,true),p(15,false),p(20,true),p(25,false)];
  assert_eq!(window(&a,0,30,12,Trigger::Rising),(17,29,true));
  let c=clip(&a,12,18);assert_eq!(c,vec![p(12,true),p(15,false),p(18,false)]);
  let s=stats(&c);assert_eq!(s.high,3);assert_eq!(s.period,None);assert_eq!(s.high_width,None);
  assert!(clip(&a[..0],0,5).is_empty());
 }
 #[test]fn same_cycle_and_paused_capture(){
  let sample=|cycle,high|SignalSample{cycle,levels:[u8::from(high),0,0,0],directions:[0;4]};
  let q=VecDeque::from([sample(0,false),sample(2,true),sample(2,false),sample(5,true)]);
  assert_eq!(points(&q,Pin{port:0,bit:0}),vec![p(0,false),p(5,true)]);
  assert_eq!(bounds(&q,20,false),Some((0,5)));assert_eq!(bounds(&q,20,true),Some((0,20)));
 }
 #[test]fn direction_changes_disable_timing(){
  let s=stats(&[p(0,false),p(2,true),Point{cycle:3,high:true,input:true},p(4,false),p(6,true)]);
  assert_eq!(s.period,None);assert_eq!(s.high_width,None);assert_eq!(s.direction_changes,2);
 }
}
