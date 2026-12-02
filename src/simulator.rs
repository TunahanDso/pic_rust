//! Instruction-level classic PIC16 model. Not a cycle-accurate peripheral simulator.
use std::collections::BTreeSet;
use crate::{Device,Build,device_info};
#[derive(Clone,Debug)]
pub struct Machine {
 pub device:Device,pub program:Vec<u16>,pub pc:u16,pub w:u8,pub cycles:u64,pub stack:Vec<u16>,
 pub breakpoints:BTreeSet<u16>,pub halted:Option<String>,pub trace:Vec<(u64,u16,u16)>,
 ram:[u8;512],inputs:[u8;4],pub gpio_events:Vec<(u64,u8)>,
}
impl Machine {
 pub fn from_build(build:&Build)->Result<Self,String>{Self::new(&build.target,build.image.clone())}
 pub fn new(target:&str,program:Vec<u16>)->Result<Self,String>{
  let device=*device_info(target).ok_or("Unsupported simulator target")?;
  if program.is_empty()||program.len()>device.flash_words||program.iter().any(|w|*w>0x3fff){return Err("Invalid program image".into());}
  let mut m=Self{device,program,pc:0,w:0,cycles:0,stack:vec![],breakpoints:BTreeSet::new(),halted:None,trace:vec![],ram:[0;512],inputs:[0;4],gpio_events:vec![]};m.reset();Ok(m)
 }
 pub fn reset(&mut self){self.pc=0;self.w=0;self.cycles=0;self.stack.clear();self.halted=None;self.ram=[0;512];self.ram[3]=0x18;for p in 0x85..=0x88{self.ram[p]=255;}self.trace.clear();self.gpio_events.clear();}
 fn canonical(a:usize)->usize{let f=a&127;if [2,3,4,10,11].contains(&f)||f>=0x70{f}else{a&511}}
 pub fn memory(&self,address:u16)->u8{
  let a=Self::canonical(address as usize);
  if a==2{return self.pc as u8;}
  if (5..=8).contains(&a){let i=a-5;let tris=self.ram[a+128];return (self.ram[a]&!tris)|(self.inputs[i]&tris);}
  self.ram[a]
 }
 pub fn latch(&self,address:u16)->u8{self.ram[Self::canonical(address as usize)]}
 pub fn input(&mut self,port:u16,value:u8)->Result<(),String>{
  if !(5..=8).contains(&port)||(port==8&&!self.device.port_d){return Err("Unsupported virtual input port".into());}self.inputs[(port-5)as usize]=value;Ok(())
 }
 pub fn status(&self)->u8{self.ram[3]}
 fn file_addr(&self,f:u16)->u16{(((self.ram[3]>>5)&3)as u16)*128+(f&127)}
 fn read_file(&self,f:u16)->u8{self.memory(self.file_addr(f))}
 fn write_file(&mut self,f:u16,v:u8){
  let a=Self::canonical(self.file_addr(f)as usize);
  if a==2{self.pc=((self.ram[10]as u16&31)<<8)|v as u16;self.cycles+=1;}
  else {self.ram[a]=v;}
 }
 fn flag(&mut self,bit:u8,on:bool){if on{self.ram[3]|=1<<bit}else{self.ram[3]&=!(1<<bit)}}
 fn zero(&mut self,v:u8){self.flag(2,v==0);}
 fn add_flags(&mut self,a:u8,b:u8,r:u8){self.zero(r);self.flag(0,(a as u16+b as u16)>255);self.flag(1,(a&15)+(b&15)>15);}
 fn sub_flags(&mut self,a:u8,b:u8,r:u8){self.zero(r);self.flag(0,a>=b);self.flag(1,(a&15)>=(b&15));}
 fn branch(&self,word:u16)->u16{((self.ram[10]as u16&0x18)<<8)|(word&0x7ff)}
 fn skip(&mut self){self.pc=self.pc.wrapping_add(1);self.cycles+=1;}
 fn ret(&mut self)->Result<(),String>{self.pc=self.stack.pop().ok_or("Return stack underflow")?;self.cycles+=1;Ok(())}
 fn execute(&mut self)->Result<(),String>{
  let address=self.pc;let word=*self.program.get(address as usize).ok_or_else(||format!("PC outside loaded image: {address:04X}"))?;
  let before=self.memory(self.device.gpio_port());self.pc+=1;self.cycles+=1;
  self.trace.push((self.cycles,address,word));if self.trace.len()>256{self.trace.drain(..128);}
  let f=word&127;let k=word as u8;
  match word{
   0=>{},8=>self.ret()?,9=>{self.ret()?;self.ram[11]|=128;},0x63=>{self.halted=Some("SLEEP (watchdog/interrupts not modeled)".into());},0x64=>{},0x100=>{self.w=0;self.zero(0);},
   _ if word&0x3f80==0x80=>self.write_file(f,self.w),
   _ if word&0x3f80==0x180=>{self.write_file(f,0);self.zero(0);},
   _ if word&0x3800==0x2000=>{if self.stack.len()>=8{return Err("Hardware stack overflow".into());}self.stack.push(self.pc);self.pc=self.branch(word);self.cycles+=1;},
   _ if word&0x3800==0x2800=>{self.pc=self.branch(word);self.cycles+=1;},
   _ if word&0x3000==0x1000=>{
    let v=self.read_file(f);let mask=1u8<<((word>>7)&7);
    match (word>>10)&3{0=>self.write_file(f,v&!mask),1=>self.write_file(f,v|mask),2=>{if v&mask==0{self.skip();}},_=>{if v&mask!=0{self.skip();}}}
   },
   _ if word&0x3c00==0x3000=>self.w=k,
   _ if word&0x3c00==0x3400=>{self.w=k;self.ret()?;},
   _ if word&0x3e00==0x3e00=>{let a=self.w;self.w=a.wrapping_add(k);self.add_flags(a,k,self.w);},
   _ if word&0x3e00==0x3c00=>{let b=self.w;self.w=k.wrapping_sub(b);self.sub_flags(k,b,self.w);},
   _ if word&0x3f00==0x3800=>{self.w|=k;self.zero(self.w);},
   _ if word&0x3f00==0x3900=>{self.w&=k;self.zero(self.w);},
   _ if word&0x3f00==0x3a00=>{self.w^=k;self.zero(self.w);},
   _ if word&0x3000==0 && word>>8>=2=>{
    let a=self.read_file(f);let b=self.w;let op=word>>8;
    let r=match op{
     2=>a.wrapping_sub(b),3|11=>a.wrapping_sub(1),4=>a|b,5=>a&b,6=>a^b,7=>a.wrapping_add(b),8=>a,9=>!a,10|15=>a.wrapping_add(1),
     12=>(a>>1)|((self.status()&1)<<7),13=>(a<<1)|(self.status()&1),14=>a.rotate_left(4),
     _=>return Err(format!("Unknown opcode {word:04X}")),
    };
    if word&128==0{self.w=r;}else{self.write_file(f,r);}
    match op{2=>self.sub_flags(a,b,r),7=>self.add_flags(a,b,r),11|15=>{if r==0{self.skip();}},12=>self.flag(0,a&1!=0),13=>self.flag(0,a&128!=0),14=>{},_=>self.zero(r)}
   },
   _=>return Err(format!("Unsupported instruction {word:04X} at {address:04X}")),
  }
  let after=self.memory(self.device.gpio_port());if before!=after{self.gpio_events.push((self.cycles,after));if self.gpio_events.len()>512{self.gpio_events.drain(..256);}}
  Ok(())
 }
 pub fn step(&mut self)->Result<(),String>{if let Some(e)=&self.halted{return Err(e.clone());}let r=self.execute();if let Err(e)=&r{self.halted=Some(e.clone());}r}
 pub fn run(&mut self,budget:usize)->Result<usize,String>{
  let mut n=0;while n<budget.min(100_000)&&self.halted.is_none()&&!self.breakpoints.contains(&self.pc){self.step()?;n+=1;}Ok(n)
 }
}
#[cfg(test)]mod tests{
 use super::*;use crate::{build,TARGET,CLOCK_HZ};
 #[test]fn arithmetic_and_gpio(){let b=build("fn main(){let a:u8=12;let b:u8=56;let c:u8=a.wrapping_add(b);if c==68{gpio_high();}else{gpio_low();}loop{}}",TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(500).unwrap();assert_eq!(m.memory(8)&1,1);assert_eq!(m.memory(0x22),68);}
 #[test]fn blink_and_breakpoint(){for d in crate::DEVICES{let b=build("fn main(){loop{gpio_high();delay_ms(1);gpio_low();delay_ms(1);}}",d.id,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.breakpoints.insert(5);assert_eq!(m.run(100).unwrap(),1);assert_eq!(m.pc,5);m.breakpoints.clear();m.run(3000).unwrap();assert!(m.gpio_events.iter().any(|(_,v)|*v&1==1));assert!(m.gpio_events.iter().any(|(_,v)|*v&1==0));}}
 #[test]fn input_and_stack(){let b=build("fn read()->u8{read_reg(PORTD)&16} fn main(){let a:u8=read();if a==16{gpio_high();}loop{}}",TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.input(8,16).unwrap();m.run(300).unwrap();assert_eq!(m.memory(8)&1,1);assert!(m.stack.is_empty());}
}
