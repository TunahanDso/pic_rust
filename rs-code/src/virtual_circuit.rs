//! Bounded, virtual digital circuit instruments. No current, analog voltage, or SPICE solver.
use crate::{custom_circuit::{Component,Kind},hardware::{Board,Profile,PINS}};
use eframe::egui::{self,Color32};
use rustpic::simulator::Machine;
use std::collections::BTreeSet;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Level { High, Low, Undriven, Conflict }
impl Level {
 fn label(self)->&'static str {match self{Self::High=>"HIGH",Self::Low=>"LOW",Self::Undriven=>"Z / ?",Self::Conflict=>"CONFLICT"}}
 fn color(self)->Color32{match self{Self::High=>Color32::LIGHT_GREEN,Self::Low=>Color32::GRAY,Self::Undriven=>Color32::LIGHT_BLUE,Self::Conflict=>Color32::LIGHT_RED}}
 fn bit(self)->Option<bool>{match self{Self::High=>Some(true),Self::Low=>Some(false),_=>None}}
}
fn gpio(pin:u8)->Option<(u16,u8)>{
 match pin{2..=7=>Some((5,pin-2)),15..=18=>Some((7,pin-15)),19..=22=>Some((8,pin-19)),23..=26=>Some((7,pin-19)),27..=30=>Some((8,pin-23)),33..=40=>Some((6,pin-33)),_=>None}
}
fn net<'a>(c:&'a Component,terminal:&str)->&'a str{c.nets.get(terminal).map(String::as_str).unwrap_or("")}
fn rail(n:&str)->Option<bool>{match n{"+5V"=>Some(true),"GND"=>Some(false),_=>None}}
fn supported(b:&Board,m:&Machine)->bool{
 b.target=="pic16f887"&&m.device.id=="pic16f887"&&b.shape().is_ok()
 &&[(11,"+5V"),(32,"+5V"),(12,"GND"),(31,"GND")].iter().all(|(p,n)|b.pins.get(p).is_some_and(|v|v.as_str()==*n))
}
fn gpio_on(b:&Board,n:&str)->Vec<(u8,u16,u8)>{
 if n.is_empty(){return vec![];}
 b.pins.iter().filter(|(_,v)|v.as_str()==n).filter_map(|(&p,_)|gpio(p).map(|(a,k)|(p,a,k))).collect()
}
fn terminals_on(b:&Board,n:&str)->usize{
 b.extra_components.iter().map(|c|c.nets.values().filter(|v|v.as_str()==n).count()).sum()
}
fn other_terminal<'a>(c:&'a Component,n:&str)->Option<&'a str>{
 let a=net(c,"1");let z=net(c,"2");
 if n.is_empty()||a.is_empty()||z.is_empty()||a==z{return None;}
 if a==n{Some(z)}else if z==n{Some(a)}else{None}
}
#[derive(Clone,Debug)]
struct Switch{pin:u8,port:u16,bit:u8,signal:String,closed_high:bool}
/// Supported switch: single GPIO, one button to a rail, one resistor to opposite rail.
/// Any extra terminal, second GPIO, or missing pull resistor makes the model unsupported.
fn switch_model(b:&Board,c:&Component)->Option<Switch>{
 if b.profile!=Profile::Custom||c.kind!=Kind::Button{return None;}
 let a=net(c,"1");let z=net(c,"2");
 let (signal,closed_high)=match(rail(a),rail(z)){(Some(h),None)=>(z,h),(None,Some(h))=>(a,h),_=>return None};
 if signal.is_empty()||terminals_on(b,signal)!=2{return None;}
 let pins=gpio_on(b,signal);
 let &[(pin,port,bit)]=pins.as_slice() else{return None;};
 if matches!(pin,39|40){return None;}
 if b.pins.values().filter(|v|v.as_str()==signal).count()!=1{return None;}
 let mut pulls=b.extra_components.iter().filter(|r|r.kind==Kind::Resistor&&other_terminal(r,signal).and_then(rail)==Some(!closed_high));
 pulls.next()?;if pulls.next().is_some(){return None;}
 Some(Switch{pin,port,bit,signal:signal.into(),closed_high})
}
#[derive(Default)]
pub struct View{closed:BTreeSet<String>}
impl View{
 pub fn clear(&mut self){self.closed.clear();}
 fn switch_level(&self,c:&Component,s:&Switch)->bool{self.closed.contains(&c.id)==s.closed_high}
 /// Preserve manual inputs on all other bits. Machine ignores input bits configured as outputs.
 pub fn apply(&self,b:Option<&Board>,m:&mut Machine,mut inputs:[u8;4]){
  if let Some(b)=b.filter(|b|supported(b,m)){
   for c in &b.extra_components{if let Some(s)=switch_model(b,c){let mask=1u8<<s.bit;let v=&mut inputs[(s.port-5)as usize];if self.switch_level(c,&s){*v|=mask;}else{*v&=!mask;}}}
  }
  for (i,v) in inputs.into_iter().enumerate(){if i!=3||m.device.port_d{let _=m.input(5+i as u16,v);}}
 }
 fn level(&self,b:&Board,m:&Machine,n:&str)->Level{
  if n.is_empty(){return Level::Undriven;}
  let mut high=rail(n)==Some(true);let mut low=rail(n)==Some(false);
  for (_,a,k) in gpio_on(b,n){let mask=1u8<<k;if m.memory(a+128)&mask==0{if m.memory(a)&mask!=0{high=true;}else{low=true;}}}
  // Explicit supported switch drive. Pull resistor is weak: output mismatch with
  // an open switch isn't treated as contention; a closed switch to a rail is.
  for c in &b.extra_components{if let Some(s)=switch_model(b,c){if s.signal==n&&(self.closed.contains(&c.id)||(!high&&!low)){if self.switch_level(c,&s){high=true;}else{low=true;}}}}
  match(high,low){(true,true)=>Level::Conflict,(true,false)=>Level::High,(false,true)=>Level::Low,_=>Level::Undriven}
 }
 fn led(&self,b:&Board,m:&Machine,c:&Component)->Option<bool>{
  // Only a single series resistor and an unbranched intermediate net. No LED
  // brightness, resistance value, forward voltage, or current calculation.
  if c.kind!=Kind::Led{return None;}
  let a=net(c,"A");let k=net(c,"K");if a.is_empty()||k.is_empty()||a==k{return None;}
  for (mid,outer,anode_mid) in [(a,k,true),(k,a,false)]{
   if rail(mid).is_some()||!gpio_on(b,mid).is_empty()||b.pins.values().any(|v|v.as_str()==mid)||terminals_on(b,mid)!=2{continue;}
   for r in b.extra_components.iter().filter(|r|r.kind==Kind::Resistor){
    let Some(far)=other_terminal(r,mid)else{continue;};
    // Exactly one side must terminate at a supply rail; the other at a GPIO.
    if far==outer||!((rail(outer).is_some()&&gpio_on(b,far).len()==1&&rail(far).is_none()&&terminals_on(b,far)==1&&b.pins.values().filter(|v|v.as_str()==far).count()==1)||(rail(far).is_some()&&gpio_on(b,outer).len()==1&&rail(outer).is_none()&&terminals_on(b,outer)==1&&b.pins.values().filter(|v|v.as_str()==outer).count()==1)){continue;}
    let x=self.level(b,m,far).bit()?;let y=self.level(b,m,outer).bit()?;
    return Some(if anode_mid{x&&!y}else{y&&!x});
   }
  }
  None
 }
 pub fn show(&mut self,ui:&mut egui::Ui,b:Option<&Board>,m:&Machine,tr:bool){
  let t=|en,translation|crate::loc(tr,en,translation);
  ui.heading(t("Virtual circuit lab","Sanal devre laboratuvarı"));
  ui.small(t("Digital topology model only. No analog voltage/current, LCD, motor, bounce or SPICE. Supply rails are ideal logical references; never use this as physical wiring approval.","Yalnız dijital topoloji modeli. Analog gerilim/akım, LCD, motor, kontak sıçraması veya SPICE yoktur. Besleme hatları ideal lojik referanstır; fiziksel bağlantı onayı değildir."));
  let Some(b)=b.filter(|b|supported(b,m))else{ui.label(t("Save a PIC16F887 hardware schematic, build F5 and load the build.","PIC16F887 donanım şemasını kaydet, F5 ile derle ve derlemeyi yükle."));return;};
  ui.horizontal_wrapped(|ui|{ui.strong("PIC16F887 · XT 4 MHz");if ui.button(t("Release all switches","Tüm butonları bırak")).clicked(){self.clear();}});
  ui.separator();
  ui.heading(t("Interactive peripherals","Etkileşimli çevre birimleri"));
  if b.profile==Profile::Blink{
   let level=self.level(b,m,"LED");ui.colored_label(level.color(),format!("D1 · LED · {}",match level{Level::High=>"ON",Level::Low=>"OFF",_=>level.label()}));
  }
  for c in &b.extra_components{
   ui.group(|ui|{ui.strong(format!("{} · {} {}",c.id,c.kind.label(tr),c.value));
    match c.kind{
     Kind::Button=>if let Some(s)=switch_model(b,c){
      let mut closed=self.closed.contains(&c.id);
      if ui.checkbox(&mut closed,t("Switch closed","Buton basılı")).changed(){if closed{self.closed.insert(c.id.clone());}else{self.closed.remove(&c.id);}}
      ui.label(format!("{} · {} · {}",PINS[(s.pin-1)as usize],s.signal,if self.switch_level(c,&s){"HIGH"}else{"LOW"}));
      if m.memory(s.port+128)&(1u8<<s.bit)==0{ui.colored_label(Color32::YELLOW,t("GPIO is an output: check contention; button does not overwrite output.","GPIO çıkış: çakışmayı kontrol et; buton çıkışı değiştirmez."));}
     }else{ui.label(t("Unsupported switch topology: requires one GPIO and opposite-rail pull resistor.","Desteklenmeyen buton topolojisi: tek GPIO ve karşı beslemeye pull direnci gerekir."));},
     Kind::Led=>match self.led(b,m,c){Some(on)=>{ui.colored_label(if on{Color32::LIGHT_GREEN}else{Color32::GRAY},if on{"● ON"}else{"○ OFF"});},None=>{ui.label(t("Unresolved / unsupported series circuit","Çözümlenemeyen / desteklenmeyen seri devre"));}},
     _=>{ui.small(t("No independent behavioral model","Bağımsız davranış modeli yok"));}
    }
   });
  }
  if b.extra_components.is_empty()&&b.profile!=Profile::Blink{ui.label(t("No supported interactive components in this profile.","Bu profilde desteklenen etkileşimli bileşen yok."));}
  ui.separator();
  ui.heading(t("Digital net probe","Dijital hat probu"));
  ui.small(t("Un-driven nets remain unknown; input register readings are not physical net voltages.","Sürülmeyen hatlar bilinmez; giriş yazmacı okumaları fiziksel hat gerilimi değildir."));
  let nets:BTreeSet<&str>=b.pins.values().chain(b.extra_components.iter().flat_map(|c|c.nets.values())).map(String::as_str).filter(|n|!n.is_empty()).collect();
  egui::Grid::new("virtual_net_probe").striped(true).show(ui,|ui|{
   for h in [t("Net","Hat"),t("Digital model","Dijital model"),"GPIO / TRIS"]{ui.strong(h);}ui.end_row();
   for n in nets{
    let l=self.level(b,m,n);ui.label(n);ui.colored_label(l.color(),l.label());
    let pins:Vec<_>=gpio_on(b,n).iter().map(|&(p,a,k)|{let mask=1u8<<k;format!("{} {} {}",PINS[(p-1)as usize],if m.memory(a+128)&mask!=0{"IN"}else{"OUT"},if m.memory(a)&mask!=0{"1"}else{"0"})}).collect();
    ui.monospace(pins.join(" · "));ui.end_row();
   }
  });
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 use crate::custom_circuit::{add,connect,Terminal};
 fn part(id:&str,p:&str)->Terminal{Terminal::Part(id.into(),p.into())}
 fn wire(b:&mut Board,a:Terminal,z:Terminal){connect(b,&a,&z).unwrap();}
 fn switch_board()->Board{
  let mut b=Board::new(Profile::Custom);let s=add(&mut b,Kind::Button).unwrap();let r=add(&mut b,Kind::Resistor).unwrap();
  wire(&mut b,Terminal::Mcu(2),part(&s,"1"));wire(&mut b,Terminal::Mcu(11),part(&s,"2"));wire(&mut b,part(&s,"1"),part(&r,"1"));wire(&mut b,Terminal::Mcu(12),part(&r,"2"));b
 }
 #[test]fn switch_drives_actual_cpu_input_and_preserves_manual_bits(){
  let b=switch_board();let mut v=View::default();let mut m=Machine::new("pic16f887",vec![0]).unwrap();
  assert!(switch_model(&b,&b.extra_components[0]).is_some());
  v.apply(Some(&b),&mut m,[0b11,0,0,0]);assert_eq!(m.memory(5)&3,2);
  v.closed.insert("X1".into());v.apply(Some(&b),&mut m,[0b10,0,0,0]);assert_eq!(m.memory(5)&3,3);
  assert_eq!(v.level(&b,&m,&b.pins[&2]),Level::High);
  v.clear();v.apply(Some(&b),&mut m,[0,0,0,0]);assert_eq!(m.memory(5)&1,0);
 }
 #[test]fn ambiguous_switch_is_not_modeled(){
  let mut b=switch_board();let id=add(&mut b,Kind::Capacitor).unwrap();wire(&mut b,part("X1","1"),part(&id,"1"));
  assert!(switch_model(&b,&b.extra_components[0]).is_none());
 }
 #[test]fn series_led_tracks_firmware_gpio_not_manual_input(){
  let mut b=Board::new(Profile::Custom);let r=add(&mut b,Kind::Resistor).unwrap();let l=add(&mut b,Kind::Led).unwrap();
  wire(&mut b,Terminal::Mcu(19),part(&r,"1"));wire(&mut b,part(&r,"2"),part(&l,"A"));wire(&mut b,Terminal::Mcu(12),part(&l,"K"));
  let build=rustpic::build("fn main(){write_reg(TRISD,254);gpio_high();loop{}}","pic16f887",4_000_000).unwrap();
  let mut m=Machine::from_build(&build).unwrap();let v=View::default();
  assert_eq!(v.led(&b,&m,&b.extra_components[1]),None);m.run(300).unwrap();assert_eq!(v.led(&b,&m,&b.extra_components[1]),Some(true));
  m.reset();assert_eq!(v.led(&b,&m,&b.extra_components[1]),None);
 }
}
