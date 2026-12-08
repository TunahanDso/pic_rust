//! Interactive projected assembly scene, derived from the supported electrical-intent model.
//! Coordinates are arbitrary layout units, not PCB fabrication dimensions.
use crate::hardware::{Board,Profile,Lcd,PINS};
use crate::custom_circuit::{Kind,Terminal};
pub enum Edit{Move(String,[f32;2]),Connect(Terminal,Terminal),Disconnect(Terminal)}
use eframe::egui::{self,Color32,Pos2,Stroke,Vec2};
use std::collections::{BTreeMap,BTreeSet};
use rustpic::simulator::Machine;
#[derive(Clone,Debug)]
struct Pin{name:String,net:String,xy:[f32;2],mcu:Option<u8>}
#[derive(Clone,Debug)]
struct Part{id:String,label:String,xy:[f32;2],size:[f32;2],height:f32,color:Color32,pins:Vec<Pin>}
fn part(id:&str,label:&str,xy:[f32;2],size:[f32;2],height:f32,color:Color32,nets:&[(&str,&str)])->Part{
 let n=nets.len().max(1);let pins=nets.iter().enumerate().map(|(i,(name,net))|Pin{name:(*name).into(),net:(*net).into(),xy:[(i as f32-(n-1)as f32/2.)*size[0]/n as f32,-size[1]/2.-1.5],mcu:None}).collect();
 Part{id:id.into(),label:label.into(),xy,size,height,color,pins}
}
fn parts(b:&Board)->Vec<Part>{
 let green=Color32::from_rgb(38,115,89);let metal=Color32::from_rgb(137,150,165);let resistor=Color32::from_rgb(175,130,78);let blue=Color32::from_rgb(53,96,153);
 let mut cpu=part("U1","PIC16F887",[0.,0.],[64.,17.],5.,Color32::from_rgb(43,48,57),&[]);
 for i in 0..20{for side in 0..2{let p=if side==0{i+1}else{40-i};cpu.pins.push(Pin{name:format!("{p} {}",PINS[p-1]),net:b.pins.get(&(p as u8)).cloned().unwrap_or_default(),xy:[(i as f32-9.5)*3.1,if side==0{11.5}else{-11.5}],mcu:Some(p as u8)});}}
 let mut v=vec![cpu,
 part("J1","ICSP",[-73.,-45.],[32.,8.],4.,blue,&[("VPP","MCLR"),("VDD","+5V"),("VSS","GND"),("PGD","PGD"),("PGC","PGC"),("AUX","")]),
 part("J2","5 V / GND",[-82.,-4.],[22.,10.],3.,green,&[("+","+5V"),("-","GND")]),
 part("Y1","4 MHz",[-49.,24.],[17.,8.],4.,metal,&[("1","XTAL1"),("2","XTAL2")]),
 ];
 if b.mclr_pullup{v.push(part("R1","10 kΩ",[-44.,-40.],[15.,5.],3.,resistor,&[("1","+5V"),("2","MCLR")]));}
 if b.decoupling{for (id,x)in [("C1",-82.),("C2",-58.)]{v.push(part(id,"100 nF",[x,14.],[10.,5.],4.,blue,&[("1","+5V"),("2","GND")]));}v.push(part("C5","10 µF",[-82.,30.],[12.,10.],7.,blue,&[("+","+5V"),("-","GND")]));}
 if b.crystal_caps{for (id,net,x)in [("C3","XTAL1",-62.),("C4","XTAL2",-36.)]{v.push(part(id,"XTAL cap",[x,43.],[12.,5.],3.,blue,&[("1",net),("2","GND")]));}}
 match b.profile{
 Profile::Blink=>{
 v.push(part("R2","330 Ω",[52.,-10.],[17.,5.],3.,resistor,&[("1","LED"),("2","LED_A")]));
 v.push(part("D1","LED",[78.,-10.],[9.,9.],8.,Color32::from_rgb(183,58,56),&[("A","LED_A"),("K","GND")]));
 },
 Profile::Calculator=>{
 let name=if b.lcd==Lcd::JhdNative{"JHD I²C LCD"}else{"PCF8574 LCD"};
 v.push(part("LCD1",name,[66.,-43.],[53.,23.],6.,green,&[("VDD","+5V"),("GND","GND"),("SCL","SCL"),("SDA","SDA")]));
 v.push(part("K1","4×4 keypad",[63.,35.],[44.,34.],3.,blue,&[("C1","C1"),("C2","C2"),("C3","C3"),("C4","C4"),("R1","R1"),("R2","R2"),("R3","R3"),("R4","R4")]));
 if b.i2c_pullups{for (id,net,x) in [("R2","SCL",42.),("R3","SDA",69.)]{v.push(part(id,"4.7 kΩ*",[x,-14.],[16.,5.],3.,resistor,&[("1","+5V"),("2",net)]));}}
 if b.row_pulldowns{for(i,net)in ["R1","R2","R3","R4"].iter().enumerate(){v.push(part(&format!("R{}",i+4),"10 kΩ",[32.+i as f32*18.,66.],[14.,5.],3.,resistor,&[("1",net),("2","GND")]));}}
 },Profile::Custom=>{}
 }
 for (i,c) in b.extra_components.iter().enumerate(){let (size,height,color)=match c.kind{Kind::Resistor|Kind::Diode=>([17.,6.],3.,resistor),Kind::Capacitor=>([11.,9.],7.,blue),Kind::Led=>([9.,9.],8.,Color32::from_rgb(183,58,56)),Kind::LcdI2c=>([53.,23.],6.,green),Kind::Keypad=>([44.,34.],3.,blue),Kind::Motor|Kind::Servo=>([24.,17.],10.,metal),_=>([22.,12.],5.,blue)};
 let ns:Vec<_>=c.kind.terminals().iter().map(|p|(*p,c.nets.get(*p).map(String::as_str).unwrap_or(""))).collect();let label=format!("{} {}",c.kind.label(false),c.value);v.push(part(&c.id,&label,[-80.+(i%6)as f32*30.,-66.+(i/6)as f32*24.],size,height,color,&ns));}
 for p in &mut v{if let Some(xy)=b.layout.get(&p.id){p.xy=*xy;}}
 v
}
type Endpoints=BTreeMap<String,Vec<(usize,usize)>>;
fn endpoints(v:&[Part])->Endpoints{let mut nets=Endpoints::new();for(i,p)in v.iter().enumerate(){for(j,pin)in p.pins.iter().enumerate(){if !pin.net.is_empty(){nets.entry(pin.net.clone()).or_default().push((i,j));}}}nets}
fn gpio(p:u8)->Option<(u16,u8)>{match p{2..=7=>Some((5,p-2)),15..=18=>Some((7,p-15)),19..=22=>Some((8,p-19)),23..=26=>Some((7,p-19)),27..=30=>Some((8,p-23)),33..=40=>Some((6,p-33)),_=>None}}
fn state(m:Option<&Machine>,p:Option<u8>)->Option<(&'static str,Color32)>{let m=m?;let(a,b)=gpio(p?)?;let input=m.memory(a+128)&(1<<b)!=0;let high=m.memory(a)&(1<<b)!=0;Some((match(input,high){(true,true)=>"IN 1",(true,false)=>"IN 0",(false,true)=>"OUT 1",_=>"OUT 0"},if input{Color32::LIGHT_BLUE}else if high{Color32::LIGHT_GREEN}else{Color32::from_gray(145)}))}
fn net_color(n:&str)->Color32{if n=="+5V"{return Color32::from_rgb(229,96,91);}if n=="GND"{return Color32::from_gray(150);}let colors=[Color32::from_rgb(75,174,158),Color32::from_rgb(86,153,225),Color32::from_rgb(203,158,80),Color32::from_rgb(171,122,207),Color32::from_rgb(204,125,115)];let h=n.bytes().fold(0usize,|a,b|a.wrapping_mul(31).wrapping_add(b as usize));colors[h%colors.len()]}
#[derive(Clone,Copy)]
struct Camera{center:Pos2,scale:f32,yaw:f32,tilt:f32}
impl Camera{
 fn project(self,x:f32,y:f32,z:f32)->Pos2{let(c,s)=(self.yaw.cos(),self.yaw.sin());self.center+Vec2::new((x*c-y*s)*self.scale,((x*s+y*c)*self.tilt-z*(1.-self.tilt*self.tilt).max(0.).sqrt())*self.scale)}
 fn world_delta(self,d:Vec2)->[f32;2]{let x=d.x/self.scale;let y=d.y/(self.scale*self.tilt);let(c,s)=(self.yaw.cos(),self.yaw.sin());[x*c+y*s,-x*s+y*c]}
}
fn terminal(p:&Part,q:&Pin)->Option<Terminal>{if let Some(n)=q.mcu{Some(Terminal::Mcu(n))}else if p.id.starts_with('X'){Some(Terminal::Part(p.id.clone(),q.name.clone()))}else{None}}
pub struct View{guide:bool,programming:bool,confirmed:BTreeSet<String>,snapshot:Option<Board>,context:String,yaw:f32,tilt:f32,zoom:f32,selected:String,net:String,wires:bool,labels:bool,dragging:bool,wire_mode:bool,pending:Option<Terminal>}
impl Default for View{fn default()->Self{Self{guide:false,programming:false,confirmed:BTreeSet::new(),snapshot:None,context:String::new(),yaw:0.25,tilt:0.65,zoom:1.,selected:"U1".into(),net:String::new(),wires:true,labels:true,dragging:false,wire_mode:false,pending:None}}}
impl View{
 pub fn reset_confirmations(&mut self){self.confirmed.clear();self.snapshot=None;}
 pub fn confirmations_ready(&self,b:&Board,context:&str)->bool{self.snapshot.as_ref()==Some(b)&&self.context==context&&["MCLR","+5V","GND","PGD","PGC"].iter().all(|n|self.confirmed.contains(*n))}
 fn sync_guide(&mut self,b:&Board,context:&str){
  if self.snapshot.as_ref()!=Some(b)||self.context!=context{
   self.confirmed.clear();self.snapshot=Some(b.clone());self.context=context.into();
  }
 }
 pub fn programming(&mut self,ui:&mut egui::Ui,b:&Board,context:&str,tr:bool)->bool{
  self.sync_guide(b,context);self.programming=true;self.guide=true;if self.net.is_empty(){self.net="MCLR".into();}
  let _=self.show(ui,b,None,false,tr);
  ["MCLR","+5V","GND","PGD","PGC"].iter().all(|n|self.confirmed.contains(*n))
 }
 pub fn select(&mut self,id:&str){self.selected=id.into();self.pending=None;}
 pub fn clear_wire(&mut self){self.pending=None;}
 fn choose_terminal(&mut self,t:Terminal)->Option<Edit>{if let Some(a)=self.pending.take(){if a==t{None}else{Some(Edit::Connect(a,t))}}else{self.pending=Some(t);None}}
 pub fn show(&mut self,ui:&mut egui::Ui,b:&Board,m:Option<&Machine>,editable:bool,tr:bool)->Option<Edit>{
 let t=|en,translation|crate::loc(tr,en,translation);
 if self.snapshot.as_ref()!=Some(b){self.confirmed.clear();self.snapshot=Some(b.clone());}
 let v=parts(b);let nets=endpoints(&v);let mut changed=None;
 let can_wire=editable&&b.profile==Profile::Custom;if !can_wire{self.wire_mode=false;self.pending=None;}if self.pending.as_ref().is_some_and(|p|crate::custom_circuit::get(b,p).is_err()){self.pending=None;}
 if !v.iter().any(|p|p.id==self.selected){self.selected="U1".into();}
 if !self.net.is_empty()&&!nets.contains_key(&self.net){self.net.clear();}
 ui.heading(t("3D assembly workspace","3D montaj çalışma alanı"));
 ui.collapsing(t("View details","Görünüm bilgisi"), |ui| {
 ui.small(t("Projected reference components and declared nets, not a PCB layout or electrical simulation. Placement never changes connections; custom wire mode explicitly assigns nets.","İzdüşümlü referans bileşenler ve tanımlı hatlar; PCB çizimi veya elektriksel simülasyon değildir. Yerleşim bağlantıyı değiştirmez; özel kablo modu açıkça hat atar."));
 if m.is_some(){ui.small(t("MCU pin colors: virtual CPU state only; peripherals are not simulated here.","MCU pin renkleri yalnız sanal CPU durumudur; çevre birimleri burada simüle edilmez."));}
 });
 ui.horizontal_wrapped(|ui|{if ui.button(t("Top","Üst")).clicked(){self.yaw=0.;self.tilt=1.;}if ui.button(t("Perspective","Perspektif")).clicked(){self.yaw=0.25;self.tilt=0.65;}if ui.button(t("Fit / reset camera","Sığdır / kamerayı sıfırla")).clicked(){self.yaw=0.25;self.tilt=0.65;self.zoom=1.;}ui.checkbox(&mut self.wires,t("Nets","Hatlar"));ui.checkbox(&mut self.labels,t("Labels","Etiketler"));});
 ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut self.yaw,-3.14..=3.14).text(t("Rotate","Döndür")));ui.add(egui::Slider::new(&mut self.tilt,0.35..=1.).text(t("Tilt","Eğim")));ui.add(egui::Slider::new(&mut self.zoom,0.3..=3.).text(t("Zoom","Yakınlaştır")));});
 if self.programming{ui.strong(t("Programming connections · operator confirmation","Programlama bağlantıları · kullanıcı onayı"));}
 else{ui.checkbox(&mut self.guide,t("Step-by-step assembly","Adım adım devre kurulumu"));}
 if self.guide{
  ui.small(t("Select a net to highlight every endpoint. Confirm after checking the physical wiring.","Tüm uçları vurgulamak için hattı seç. Fiziksel bağlantıyı kontrol ettikten sonra onayla."));
  let names:Vec<String>=if self.programming{["MCLR","+5V","GND","PGD","PGC"].iter().map(|n|n.to_string()).collect()}else{nets.keys().cloned().collect()};
  if !names.contains(&self.net){self.net=names.first().cloned().unwrap_or_default();}
  ui.horizontal_wrapped(|ui|{
   egui::ComboBox::from_id_salt("assembly_step").selected_text(&self.net).show_ui(ui,|ui|{
    for name in &names{ui.selectable_value(&mut self.net,name.clone(),name);}
   });
   let mut checked=self.confirmed.contains(&self.net);
   if !self.net.is_empty() && ui.checkbox(&mut checked,t("Wiring checked","Bağlantı kontrol edildi")).changed(){
    if checked{self.confirmed.insert(self.net.clone());}else{self.confirmed.remove(&self.net);}
   }
   if let Some(next)=names.iter().find(|n|**n!=self.net && !self.confirmed.contains(*n)){
    if ui.button(t("Next unchecked","Kontrol edilmemiş hatta geç")).clicked(){self.net=next.clone();}
   }
   ui.label(format!("{} / {}",names.iter().filter(|n|self.confirmed.contains(*n)).count(),names.len()));
  });
  if let Some(ends)=nets.get(&self.net){
   ui.label(ends.iter().map(|&(i,j)|format!("{}.{}",v[i].id,v[i].pins[j].name)).collect::<Vec<_>>().join(" ↔ "));
  }
 }else{
  ui.horizontal_wrapped(|ui|{ui.label(format!("{}: {} | {}: {}",t("Components","Bileşenler"),v.len(),t("Named nets","Adlandırılmış hatlar"),nets.len()));egui::ComboBox::from_id_salt("assembly_net").selected_text(if self.net.is_empty(){t("All nets","Tüm hatlar")}else{&self.net}).show_ui(ui,|ui|{ui.selectable_value(&mut self.net,String::new(),t("All nets","Tüm hatlar"));for n in nets.keys(){ui.selectable_value(&mut self.net,n.clone(),n);}});});
 }

 if can_wire{ui.horizontal_wrapped(|ui|{if ui.checkbox(&mut self.wire_mode,t("Wire mode","Kablo modu")).changed(){self.pending=None;}if self.wire_mode{ui.label(self.pending.as_ref().map(|p|format!("{} → ?",p.label())).unwrap_or_else(||t("Choose first terminal","İlk terminali seç").into()));if ui.button(t("Cancel connection","Bağlantıyı iptal et")).clicked(){self.pending=None;}if ui.add_enabled(self.pending.is_some(),egui::Button::new(t("Disconnect selected terminal","Seçili ucu ayır"))).clicked(){if let Some(p)=self.pending.take(){changed=Some(Edit::Disconnect(p));}}}});}
 let height=ui.available_width().mul_add(0.55,0.).clamp(260.,580.);
 let (rect,response)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(120.),height),egui::Sense::click_and_drag());
 if response.hovered(){let scroll=ui.input(|i|i.smooth_scroll_delta.y);if scroll!=0.{self.zoom=(self.zoom*(scroll*0.002).exp()).clamp(0.3,3.);}}
 if response.dragged_by(egui::PointerButton::Secondary){let delta=ui.input(|i|i.pointer.delta());self.yaw+=delta.x*0.01;self.tilt=(self.tilt+delta.y*0.005).clamp(0.35,1.);}

 let cam=Camera{center:rect.center(),scale:(rect.width()/240.).min(height/200.)*self.zoom,yaw:self.yaw,tilt:self.tilt};
 let painter=ui.painter_at(rect);painter.rect_filled(rect,5.,ui.visuals().extreme_bg_color);
 for a in (-110..=110).step_by(10){let c=ui.visuals().widgets.noninteractive.bg_stroke.color.gamma_multiply(0.4);painter.line_segment([cam.project(a as f32,-90.,0.),cam.project(a as f32,90.,0.)],Stroke::new(0.5_f32,c));}
 for a in (-90..=90).step_by(10){let c=ui.visuals().widgets.noninteractive.bg_stroke.color.gamma_multiply(0.4);painter.line_segment([cam.project(-110.,a as f32,0.),cam.project(110.,a as f32,0.)],Stroke::new(0.5_f32,c));}
 let hit=|pos:Pos2|->Option<String>{v.iter().filter_map(|p|{let center=cam.project(p.xy[0],p.xy[1],p.height);let d=center.distance(pos);if d<cam.scale*p.size[0].max(p.size[1])*0.55+6.{Some((d,p.id.clone()))}else{None}}).min_by(|a,b|a.0.total_cmp(&b.0)).map(|x|x.1)};
 if self.wire_mode&&response.clicked(){if let Some(pos)=response.interact_pointer_pos(){let mut best:Option<(f32,Terminal,String)>=None;for p in &v{for q in &p.pins{if let Some(t)=terminal(p,q){let d=cam.project(p.xy[0]+q.xy[0],p.xy[1]+q.xy[1],0.3).distance(pos);if d<=9.&&best.as_ref().is_none_or(|x|d<x.0){best=Some((d,t,p.id.clone()));}}}}if let Some((_,t,id))=best{self.selected=id;changed=self.choose_terminal(t);}}}
 if !self.wire_mode&&(response.clicked()||response.drag_started_by(egui::PointerButton::Primary)){if let Some(pos)=response.interact_pointer_pos(){if let Some(id)=hit(pos){self.selected=id;self.dragging=response.drag_started();}else{self.dragging=false;}}}
 if editable&&!self.wire_mode&&self.dragging&&response.dragged_by(egui::PointerButton::Primary){if let Some(p)=v.iter().find(|p|p.id==self.selected){let delta=cam.world_delta(ui.input(|i|i.pointer.delta()));changed=Some(Edit::Move(p.id.clone(),[(p.xy[0]+delta[0]).clamp(-100.,100.),(p.xy[1]+delta[1]).clamp(-80.,80.)]));}}
 if response.drag_stopped(){self.dragging=false;}
 if self.wires{for(n,ends)in &nets{if ends.len()<2{continue;}let highlighted=self.net.is_empty()||self.net==*n;let color=net_color(n).gamma_multiply(if highlighted{0.85}else{0.11});let mut hub=[0.,0.];for &(i,j)in ends{let p=&v[i];let q=&p.pins[j];hub[0]+=p.xy[0]+q.xy[0];hub[1]+=p.xy[1]+q.xy[1];}hub[0]/=ends.len()as f32;hub[1]/=ends.len()as f32;
 for &(i,j)in ends{let p=&v[i];let q=&p.pins[j];let x=p.xy[0]+q.xy[0];let y=p.xy[1]+q.xy[1];painter.line_segment([cam.project(x,y,0.),cam.project(hub[0],y,0.)],Stroke::new(if highlighted{1.4_f32}else{0.6_f32},color));painter.line_segment([cam.project(hub[0],y,0.),cam.project(hub[0],hub[1],0.)],Stroke::new(if highlighted{1.4_f32}else{0.6_f32},color));}
 if self.net==*n{painter.circle_filled(cam.project(hub[0],hub[1],0.),3.,color);painter.text(cam.project(hub[0],hub[1],0.)+Vec2::new(4.,-5.),egui::Align2::LEFT_BOTTOM,n,egui::FontId::monospace(11.),color);}
 }}
 let mut order:Vec<_>=v.iter().collect();order.sort_by(|a,b|cam.project(a.xy[0],a.xy[1],0.).y.total_cmp(&cam.project(b.xy[0],b.xy[1],0.).y));
 for p in order{let [x,y]=p.xy;let [w,h]=p.size;let corners=[(x-w/2.,y-h/2.),(x+w/2.,y-h/2.),(x+w/2.,y+h/2.),(x-w/2.,y+h/2.)];let top:Vec<_>=corners.iter().map(|(x,y)|cam.project(*x,*y,p.height)).collect();let bot:Vec<_>=corners.iter().map(|(x,y)|cam.project(*x,*y,0.)).collect();
 for i in 0..4{let j=(i+1)%4;painter.add(egui::Shape::convex_polygon(vec![bot[i],bot[j],top[j],top[i]],p.color.gamma_multiply(0.65),Stroke::NONE));}
 painter.add(egui::Shape::convex_polygon(top,p.color,Stroke::new(if p.id==self.selected{2_f32}else{0.6_f32},if p.id==self.selected{Color32::YELLOW}else{Color32::from_gray(100)})));
 if self.labels||p.id==self.selected{painter.text(cam.project(x,y,p.height+0.5),egui::Align2::CENTER_CENTER,&p.id,egui::FontId::proportional(11.),Color32::WHITE);}
 for q in &p.pins{let color=state(m,q.mcu).map(|x|x.1).unwrap_or_else(||if q.net.is_empty(){Color32::DARK_GRAY}else{net_color(&q.net)});let pos=cam.project(x+q.xy[0],y+q.xy[1],0.3);painter.circle_filled(pos,if p.id==self.selected{2.9}else{2.1},color);if self.wire_mode{if let Some(t)=terminal(p,q){painter.circle_stroke(pos,if self.pending.as_ref()==Some(&t){6.}else{3.5},Stroke::new(1_f32,if self.pending.as_ref()==Some(&t){Color32::YELLOW}else{ui.visuals().text_color()}));}}}
 }
 // Paint selected terminals last so component bodies cannot cover the markers.
 if let Some(ends)=nets.get(&self.net){
  let accent=ui.visuals().selection.stroke.color;
  for &(i,j) in ends{
   let p=&v[i];
   let pin=&p.pins[j];
   let pos=cam.project(p.xy[0]+pin.xy[0],p.xy[1]+pin.xy[1],0.3);
   painter.circle_stroke(pos,5.,Stroke::new(2.,accent));
   if self.labels && (pin.mcu.is_some() || ends.len()<=2){
    painter.text(pos+Vec2::new(5.,-5.),egui::Align2::LEFT_BOTTOM,
     format!("{} · {}",p.id,pin.name),egui::FontId::monospace(11.),ui.visuals().text_color());
   }
  }
 }
 if let Some(pos)=response.hover_pos(){
  let nearest=v.iter().flat_map(|p|p.pins.iter().map(move |q|(p,q)))
   .map(|(p,q)|(cam.project(p.xy[0]+q.xy[0],p.xy[1]+q.xy[1],0.3).distance(pos),p,q))
   .filter(|(d,_,_)|*d<10.).min_by(|a,b|a.0.total_cmp(&b.0));
  if let Some((_,p,q))=nearest{
   let mut detail=format!("{}.{} · {}",p.id,q.name,if q.net.is_empty(){"—"}else{&q.net});
   if let Some((value,_))=state(m,q.mcu){detail.push_str(&format!(" · SIM {value}"));}
   if let Some(ends)=nets.get(&q.net){for &(i,j) in ends{detail.push_str(&format!("\n{}.{}",v[i].id,v[i].pins[j].name));}}
   response.clone().on_hover_text(detail);
   if response.clicked()&&!self.wire_mode{self.selected=p.id.clone();self.net=q.net.clone();}
  }
 }
 ui.small(t("Wheel to zoom · right drag to rotate","Tekerlekle yakınlaştır · sağ tuşla sürükleyerek döndür"));
 ui.horizontal_wrapped(|ui|{ui.small(if editable{t("Drag a component to move its visual position; save schematic to persist.","Bileşenin görsel konumunu sürükle; kalıcı olması için şemayı kaydet.")}else{t("Read-only build snapshot.","Salt okunur derleme kopyası.")});if m.is_some(){ui.colored_label(Color32::LIGHT_BLUE,t("MCU input","MCU girişi"));ui.colored_label(Color32::LIGHT_GREEN,t("MCU HIGH output","MCU HIGH çıkışı"));}});
 egui::ComboBox::from_id_salt("assembly_component").selected_text(&self.selected).show_ui(ui,|ui|{for p in &v{ui.selectable_value(&mut self.selected,p.id.clone(),format!("{} · {}",p.id,p.label));}});
 if let Some(p)=v.iter().find(|p|p.id==self.selected){ui.strong(format!("{} · {}",p.id,p.label));if editable{let [mut x,mut y]=p.xy;ui.horizontal(|ui|{let a=ui.add(egui::DragValue::new(&mut x).range(-100.0..=100.).prefix("X ")).changed();let b=ui.add(egui::DragValue::new(&mut y).range(-80.0..=80.).prefix("Y ")).changed();if a||b{changed=Some(Edit::Move(p.id.clone(),[x,y]));}});}
 egui::ScrollArea::vertical().id_salt("assembly_pins").max_height(160.).show(ui,|ui|{egui::Grid::new("assembly_pin_table").striped(true).show(ui,|ui|{ui.strong(t("Terminal","Uç"));ui.strong(t("Net","Hat"));ui.strong(t("State / endpoints","Durum / uç sayısı"));ui.end_row();for q in &p.pins{if self.wire_mode{if let Some(t)=terminal(p,q){if ui.selectable_label(self.pending.as_ref()==Some(&t),&q.name).clicked(){changed=self.choose_terminal(t);}}else{ui.label(&q.name);}}else{ui.label(&q.name);}if q.net.is_empty(){ui.weak("—");}else{if ui.selectable_label(self.net==q.net,&q.net).clicked(){self.net=if self.net==q.net{String::new()}else{q.net.clone()};}}let count=nets.get(&q.net).map(Vec::len).unwrap_or(0);if let Some((s,c))=state(m,q.mcu){ui.colored_label(c,format!("{s} · {count}"));}else{ui.label(count.to_string());}ui.end_row();}});});
 }
 if !self.net.is_empty(){if let Some(ends)=nets.get(&self.net){ui.strong(format!("{} · {}",self.net,ends.len()));ui.small(ends.iter().map(|&(i,j)|format!("{}.{}",v[i].id,v[i].pins[j].name)).collect::<Vec<_>>().join(" · "));if ends.len()==1{ui.colored_label(Color32::YELLOW,t("Only one modeled endpoint; check the design.","Yalnız bir modellenmiş uç var; tasarımı kontrol et."));}}}
 ui.small(t("* Pull-up value is a reference; existing module resistors and actual component values must be checked.","* Pull-up değeri referanstır; modül üzerindeki dirençler ve gerçek bileşen değerleri kontrol edilmelidir."));
 changed
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn scene_preserves_actual_pin_mapping(){let mut b=Board::new(Profile::Calculator);b.columns.reverse();b.sync_keypad();let p=parts(&b);let e=endpoints(&p);let c1=&e["C1"];assert!(c1.iter().any(|&(i,j)|p[i].pins[j].mcu==Some(22)));assert!(c1.iter().any(|&(i,_)|p[i].id=="K1"));b.pins.remove(&18);let p=parts(&b);let e=endpoints(&p);assert!(!e["SCL"].iter().any(|&(i,j)|p[i].pins[j].mcu==Some(18)));b.layout.insert("K1".into(),[12.,15.]);assert_eq!(parts(&b).iter().find(|p|p.id=="K1").unwrap().xy,[12.,15.]);assert!(b.findings(&b.target).iter().any(|f|f.error));}
 #[test]fn camera_delta_roundtrip(){let c=Camera{center:Pos2::ZERO,scale:2.,yaw:0.8,tilt:0.6};let d=c.project(10.,-4.,0.)-c.project(0.,0.,0.);let xy=c.world_delta(d);assert!((xy[0]-10.).abs()<0.001&&(xy[1]+4.).abs()<0.001);}
}

#[cfg(test)]
mod guide_tests {
 use super::*;
 #[test]
 fn confirmations_follow_schematic_and_programmer_context() {
  let mut view=View::default();
  let mut board=Board::new(Profile::Blink);
  view.sync_guide(&board,"project-a/PK3/external");
  view.confirmed.insert("MCLR".into());
  view.sync_guide(&board,"project-a/PK3/external");
  assert!(view.confirmed.contains("MCLR"));
  board.pins.insert(19,"changed".into());
  view.sync_guide(&board,"project-a/PK3/external");
  assert!(view.confirmed.is_empty());
  view.confirmed.insert("PGD".into());
  view.sync_guide(&board,"project-b/PK4/external");
  assert!(view.confirmed.is_empty());
 }
 #[test]
 fn programming_guide_requires_every_connection() {
  let ctx=egui::Context::default();
  let board=Board::new(Profile::Blink);
  let mut view=View::default();
  view.sync_guide(&board,"test");
  let mut ready=false;
  let _=ctx.run(Default::default(),|ctx|{
   egui::CentralPanel::default().show(ctx,|ui|{
    ready=view.programming(ui,&board,"test",true);
   });
  });
  assert!(!ready);
  for net in ["MCLR","+5V","GND","PGD","PGC"]{view.confirmed.insert(net.into());}
  let _=ctx.run(Default::default(),|ctx|{
   egui::CentralPanel::default().show(ctx,|ui|{
    ready=view.programming(ui,&board,"test",true);
   });
  });
  assert!(ready);
  assert!(view.confirmations_ready(&board,"test"));assert!(!view.confirmations_ready(&board,"changed context"));
  view.reset_confirmations();assert!(!view.confirmations_ready(&board,"test"));
  assert!(view.confirmed.is_empty());
 }
}
