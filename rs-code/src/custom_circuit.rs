//! Custom circuit intent. Explicit terminal assignments only; no circuit solver.
use crate::hardware::{Board,Profile};
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Kind{Resistor,Capacitor,Led,Button,Potentiometer,Diode,Motor,Servo,Buzzer,LcdI2c,Keypad,Ultrasonic,Header3,Header4}
impl Kind{
 pub const ALL:[Self;14]=[Self::Resistor,Self::Capacitor,Self::Led,Self::Button,Self::Potentiometer,Self::Diode,Self::Motor,Self::Servo,Self::Buzzer,Self::LcdI2c,Self::Keypad,Self::Ultrasonic,Self::Header3,Self::Header4];
 pub fn label(self,tr:bool)->&'static str{match (self,tr){(Self::Resistor,true)=>"Direnç",(Self::Resistor,false)=>"Resistor",(Self::Capacitor,true)=>"Kapasitör",(Self::Capacitor,false)=>"Capacitor",(Self::Led,_)=>"LED",(Self::Button,true)=>"Buton",(Self::Button,false)=>"Button",(Self::Potentiometer,true)=>"Potansiyometre",(Self::Potentiometer,false)=>"Potentiometer",(Self::Diode,true)=>"Diyot",(Self::Diode,false)=>"Diode",(Self::Motor,_)=>"DC motor",(Self::Servo,_)=>"Servo",(Self::Buzzer,_)=>"Buzzer",(Self::LcdI2c,_)=>"I²C LCD",(Self::Keypad,_)=>"4×4 keypad",(Self::Ultrasonic,_)=>"HC-SR04",(Self::Header3,true)=>"3 uçlu konnektör",(Self::Header3,false)=>"3-pin header",(Self::Header4,true)=>"4 uçlu konnektör",(Self::Header4,false)=>"4-pin header"}}
 pub fn terminals(self)->&'static [&'static str]{match self{Self::Resistor|Self::Capacitor|Self::Button|Self::Motor=>&["1","2"],Self::Led|Self::Diode=>&["A","K"],Self::Potentiometer=>&["1","W","3"],Self::Servo=>&["VDD","GND","PWM"],Self::Buzzer=>&["+","-"],Self::LcdI2c=>&["VDD","GND","SCL","SDA"],Self::Keypad=>&["C1","C2","C3","C4","R1","R2","R3","R4"],Self::Ultrasonic=>&["VCC","TRIG","ECHO","GND"],Self::Header3=>&["1","2","3"],Self::Header4=>&["1","2","3","4"]}}
 pub fn default_value(self)->&'static str{match self{Self::Resistor=>"4.7 kΩ",Self::Capacitor=>"100 nF",Self::Potentiometer=>"10 kΩ",_=>""}}
}
impl Default for Kind{fn default()->Self{Self::Resistor}}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component{pub id:String,pub kind:Kind,pub value:String,pub nets:BTreeMap<String,String>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Terminal{Mcu(u8),Part(String,String)}
impl Terminal{
 pub fn label(&self)->String{match self{Self::Mcu(p)=>format!("U1.{p}"),Self::Part(id,p)=>format!("{id}.{p}")}}
}
const MAX:usize=24;
fn id_ok(id:&str)->bool{id.strip_prefix('X').and_then(|s|s.parse::<u8>().ok()).is_some_and(|n|(1..=MAX as u8).contains(&n)&&id==format!("X{n}"))}
fn protected(p:u8)->bool{matches!(p,1|11|12|13|14|31|32|39|40)}
pub fn validate(b:&Board)->Result<(),String>{
 if b.extra_components.is_empty(){return Ok(());}
 if b.profile!=Profile::Custom||b.extra_components.len()>MAX{return Err("Custom components require Custom profile (maximum 24)".into());}
 let mut ids=BTreeSet::new();
 for c in &b.extra_components{if !id_ok(&c.id)||!ids.insert(&c.id)||c.value.len()>96||c.value.chars().any(char::is_control)||c.nets.iter().any(|(p,n)|!c.kind.terminals().contains(&p.as_str())||n.is_empty()||n.len()>48||n.chars().any(char::is_control)){return Err("Invalid custom component or terminal".into());}}
 Ok(())
}
pub fn add(b:&mut Board,kind:Kind)->Result<String,String>{
 if b.profile!=Profile::Custom{return Err("Choose Custom profile first".into());}
 let id=(1..=MAX).map(|i|format!("X{i}")).find(|id|!b.extra_components.iter().any(|c|c.id==*id)).ok_or("Component limit reached")?;
 b.extra_components.push(Component{id:id.clone(),kind,value:kind.default_value().into(),nets:BTreeMap::new()});
 let n=b.extra_components.len()-1;b.layout.insert(id.clone(),[-80.+(n%6)as f32*30.,-66.+(n/6)as f32*24.]);Ok(id)
}
pub fn remove(b:&mut Board,id:&str)->Result<(),String>{if b.profile!=Profile::Custom{return Err("Choose Custom profile first".into());}let i=b.extra_components.iter().position(|c|c.id==id).ok_or("Component not found")?;b.extra_components.remove(i);b.layout.remove(id);Ok(())}
pub fn get<'a>(b:&'a Board,t:&Terminal)->Result<&'a str,String>{match t{
 Terminal::Mcu(p) if (1..=40).contains(p)=>Ok(b.pins.get(p).map(String::as_str).unwrap_or("")),
 Terminal::Part(id,p)=>{let c=b.extra_components.iter().find(|c|c.id==*id).ok_or("Component not found")?;if !c.kind.terminals().contains(&p.as_str()){return Err("Unknown terminal".into());}Ok(c.nets.get(p).map(String::as_str).unwrap_or(""))},
 _=>Err("Invalid MCU terminal".into())
}}
fn can_assign(b:&Board,t:&Terminal,n:&str)->Result<(),String>{
 let old=get(b,t)?;if old==n{return Ok(());}
 if let Terminal::Mcu(p)=t{
  if protected(*p){return Err("Protected MCU supply/reset/clock/ICSP terminal cannot be reassigned".into());}
  if n=="+5V"||n=="GND"{return Err("Direct GPIO-to-supply connection rejected".into());}
  if !n.is_empty()&&b.pins.iter().any(|(q,v)|q!=p&&v==n){return Err("Connecting multiple MCU pins to a net requires explicit electrical review; rejected here".into());}
 }Ok(())
}
fn assign(b:&mut Board,t:&Terminal,n:&str){match t{Terminal::Mcu(p)=>{if n.is_empty(){b.pins.remove(p);}else{b.pins.insert(*p,n.into());}},Terminal::Part(id,p)=>{if let Some(c)=b.extra_components.iter_mut().find(|c|c.id==*id){if n.is_empty(){c.nets.remove(p);}else{c.nets.insert(p.clone(),n.into());}}}}}
pub fn connect(b:&mut Board,a:&Terminal,z:&Terminal)->Result<String,String>{
 if b.profile!=Profile::Custom{return Err("Choose Custom profile first".into());}
 if a==z{return Err("Choose two different terminals".into());}
 if matches!(a,Terminal::Mcu(_))&&matches!(z,Terminal::Mcu(_)){return Err("Direct MCU-to-MCU wiring is not supported by this editor".into());}
 let x=get(b,a)?;let y=get(b,z)?;
 let net=match(x.is_empty(),y.is_empty()){(false,false) if x!=y=>return Err("Different existing nets; disconnect an endpoint first. No automatic net merge".into()),(false,_)=>x.to_owned(),(_,false)=>y.to_owned(),_=>{
 let used:BTreeSet<&str>=b.pins.values().chain(b.extra_components.iter().flat_map(|c|c.nets.values())).map(String::as_str).collect();
 (1..=1024).map(|i|format!("NET{i}")).find(|n|!used.contains(n.as_str())).ok_or("No free net name")?
 }};
 can_assign(b,a,&net)?;can_assign(b,z,&net)?;assign(b,a,&net);assign(b,z,&net);Ok(net)
}
pub fn disconnect(b:&mut Board,t:&Terminal)->Result<(),String>{if b.profile!=Profile::Custom{return Err("Choose Custom profile first".into());}can_assign(b,t,"")?;assign(b,t,"");Ok(())}
pub fn csv(b:&Board)->String{
 let mut out=String::from("component,terminal,kind,value,net\n");let q=|x:&str|format!("\"{}\"",x.replace('"',"\"\""));
 for(p,n)in &b.pins{if !n.is_empty(){out.push_str(&format!("U1,{p},PIC16F887,,{}\n",q(n)));}}
 for c in &b.extra_components{for p in c.kind.terminals(){out.push_str(&format!("{},{},{},{},{}\n",c.id,q(p),c.kind.label(false),q(&c.value),q(c.nets.get(*p).map(String::as_str).unwrap_or(""))));}}out
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn connections_and_no_merge(){let mut b=Board::new(Profile::Custom);let id=add(&mut b,Kind::Resistor).unwrap();let a=Terminal::Part(id.clone(),"1".into());let z=Terminal::Part(id.clone(),"2".into());let n=connect(&mut b,&Terminal::Mcu(19),&a).unwrap();assert_eq!(get(&b,&Terminal::Mcu(19)).unwrap(),n);connect(&mut b,&Terminal::Mcu(11),&z).unwrap();assert!(connect(&mut b,&a,&z).is_err());assert!(connect(&mut b,&Terminal::Mcu(20),&z).is_err());assert!(connect(&mut b,&Terminal::Mcu(20),&a).is_err());assert!(disconnect(&mut b,&Terminal::Mcu(11)).is_err());assert_eq!(get(&b,&z).unwrap(),"+5V");disconnect(&mut b,&z).unwrap();assert_eq!(get(&b,&z).unwrap(),"");assert!(validate(&b).is_ok());assert!(!b.probe_allowed());assert!(b.total_ma().is_none());assert!(csv(&b).contains(&id));remove(&mut b,&id).unwrap();assert!(b.extra_components.is_empty());assert!(get(&b,&a).is_err());}
 #[test]fn serialization_and_managed_profile(){let mut b=Board::new(Profile::Calculator);assert!(add(&mut b,Kind::Led).is_err());let mut c=Board::new(Profile::Custom);add(&mut c,Kind::Led).unwrap();let raw=serde_json::to_string(&c).unwrap();let d:Board=serde_json::from_str(&raw).unwrap();assert_eq!(d,c);c.extra_components[0].nets.insert("bad".into(),"GND".into());assert!(c.shape().is_err());}
}
