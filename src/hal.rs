//! CEP-05A/B: checked compile-time HAL plans for F887 internal-clock timers and dual PWM.
//! No runtime Rust library, ownership model, or hardware qualification implied.
use crate::pic16::{Instruction as I,BitOp as B,LiteralOp as L,ByteOp as O,Dest};
use crate::device as d;
/// Canonical signatures used by the compiler and IDE.
pub const INTRINSICS:&[(&str,&str)]=&[
 ("hal_timer0_configure","(prescale, preload: literal) — 1/2/4/8/16/32/64/128/256, 0..255"),
 ("hal_timer1_configure","(prescale, preload: literal) — 1/2/4/8, 0..65535"),
 ("hal_timer2_configure","(prescale, postscale, pr2: literal) — 1/4/16, 1..16, 0..255"),
 ("hal_timer0_elapsed","() -> u8 (0/1) — sticky T0IF"),
 ("hal_timer1_elapsed","() -> u8 (0/1) — sticky TMR1IF"),
 ("hal_timer2_elapsed","() -> u8 (0/1) — sticky TMR2IF"),
 ("hal_timer0_clear","() — clear T0IF"),
 ("hal_timer1_clear","() — clear TMR1IF"),
 ("hal_timer2_clear","() — clear TMR2IF"),
 ("hal_timer1_stop","() — stop internal Timer1"),
 ("hal_timer2_stop","() — stop Timer2 and shared PWM time base"),
 ("hal_pwm_dual_prepare","(prescale, pr2, duty1, duty2: literal) — configure RC2/RC1, outputs disconnected"),
 ("hal_pwm_dual_connect","() -> u8 (0/1) — connect RC2/RC1 after first period flag"),
 ("hal_pwm_dual_stop","() — disconnect both pins, disable CCP1/2 and Timer2"),
 ("hal_gpio_configure","(port, input_mask, initial_latch: literal) — C=2, D=3"),
 ("hal_gpio_read","(port: literal) -> u8 — sampled digital port C=2, D=3"),
 ("hal_gpio_write","(port: literal, value: u8 expression) — whole latch C=2, D=3"),
 ("hal_adc_sample","(channel, clock_div, polls: literal) -> u8 — AN0..3, 8/32, 1..255; 1=success"),
 ("hal_adc_result_low","() -> u8 — low byte, zero when not ready"),
 ("hal_adc_result_high","() -> u8 — high two bits, zero when not ready"),
 ("hal_uart_configure","(baud: literal) — 1200/2400/4800/9600/19200/38400, TX only"),
 ("hal_uart_send","(value: u8 expression, polls: literal 1..255) -> u8 — buffer accepted"),
 ("hal_uart_flush","(polls: literal 1..255) -> u8 — transmitter empty"),
 ("hal_uart_stop","() — disable EUSART; may abort pending bytes"),
 ("hal_uart_rx_enable","() -> u8 — enable continuous RX after UART configure; 1=enabled"),
 ("hal_uart_receive","(mutable byte destination, polls: literal 1..255) -> u8 — 0 timeout, 1 OK, 2 FERR, 3 OERR, 4 invalid mode"),
 ("hal_uart_rx_recover","() -> u8 — clear OERR by toggling CREN in configured RX mode"),
 ("hal_eeprom_read","(address: literal 0..255) -> u8 — wait for data EEPROM, read byte"),
 ("hal_eeprom_write","(address: literal 0..255, value: u8 expression) — protected blocking data EEPROM write"),
];
pub(crate) fn known(name:&str)->bool{INTRINSICS.iter().any(|(n,_)|*n==name)}
pub(crate) fn value(name:&str)->bool{name.ends_with("_elapsed")||name=="hal_pwm_dual_connect"||name=="hal_gpio_read"||name=="hal_eeprom_read"||matches!(name,"hal_adc_sample"|"hal_adc_result_low"|"hal_adc_result_high"|"hal_uart_send"|"hal_uart_flush"|"hal_uart_receive"|"hal_uart_rx_recover"|"hal_uart_rx_enable")}
fn bank(out:&mut Vec<I>,addr:u16){out.extend(d::bank_select(addr).expect("fixed HAL address"));}
fn bit(out:&mut Vec<I>,addr:u16,bit:u8,on:bool){
 bank(out,addr);out.push(I::Bit(if on{B::Bsf}else{B::Bcf},d::file(addr),bit));bank(out,0);
}
fn write(out:&mut Vec<I>,addr:u16,v:u8){
 bank(out,addr);out.push(I::Literal(L::Movlw,v));out.push(I::Movwf(d::file(addr)));bank(out,0);
}
pub(crate) fn gpio_port(port:u16)->Result<u16,String>{
 match port{2=>Ok(7),3=>Ok(8),_=>Err("GPIO HAL port must be 2 (PORTC) or 3 (PORTD)".into())}
}
// Static HAL-family exclusivity, not runtime ownership.
#[derive(Default)]
pub(crate) struct Claims{timer2:Option<&'static str>,portc:Option<&'static str>}
impl Claims{
 fn take(slot:&mut Option<&'static str>,owner:&'static str,resource:&str)->Result<(),String>{
  if let Some(previous)=*slot{if previous!=owner{return Err(format!("HAL resource conflict: {resource} claimed by {previous} and {owner}"));}}
  *slot=Some(owner);Ok(())
 }
 pub fn claim(&mut self,name:&str,args:&[u16])->Result<(),String>{
  if name.starts_with("hal_pwm_dual_"){
   Self::take(&mut self.timer2,"PWM HAL","Timer2")?;
   Self::take(&mut self.portc,"PWM HAL","PORTC (RC1/RC2)")?;
  }else if name.starts_with("hal_uart_"){
   Self::take(&mut self.portc,"UART HAL","PORTC (RC6/RC7)")?;
  }else if name.starts_with("hal_timer2_"){
   Self::take(&mut self.timer2,"Timer2 HAL","Timer2")?;
  }else if name.starts_with("hal_gpio_")&&args.first()==Some(&2){
   Self::take(&mut self.portc,"GPIO HAL","PORTC (RC1/RC2)")?;
  }
  Ok(())
 }
}
fn flag(name:&str)->Option<(u16,u8)>{
 if name.starts_with("hal_timer0_"){Some((0x0b,2))}
 else if name.starts_with("hal_timer1_"){Some((0x0c,0))}
 else if name.starts_with("hal_timer2_"){Some((0x0c,1))}
 else{None}
}
/// Set up a single right-aligned conversion; caller owns ADC and RA0..3.
/// The 32 NOP acquisition delay is a conservative fixed software delay,
/// not a guarantee for arbitrary source impedance or supply conditions.
pub(crate) fn adc_prepare(args:&[u16])->Result<(Vec<I>,u8),String>{
 let [channel,clock,polls]=args else{return Err("ADC sample expects channel, clock divisor and poll limit".into())};
 if *channel>3{return Err("ADC channel must be AN0..AN3 (0..3)".into());}
 let clock_bits=match clock{8=>0x40,32=>0x80,_=>return Err("ADC clock divisor must be 8 or 32".into())};
 if !(1..=255).contains(polls){return Err("ADC poll limit must be 1..255".into());}
 let mut out=Vec::new();
 write(&mut out,0x1f,0); // Abort any previous conversion.
 bit(&mut out,0x8c,6,false); // ADIE off; polling only.
 bit(&mut out,0x85,*channel as u8,true);
 // Comparators share analog input pins; ADC HAL takes exclusive ownership.
 write(&mut out,0x107,0);write(&mut out,0x108,0);
 bit(&mut out,0x188,*channel as u8,true);
 write(&mut out,0x9f,0x80); // Right aligned, VDD/VSS.
 write(&mut out,0x1f,clock_bits|((*channel as u8)<<2)|1);
 out.extend([I::Nop;32]);
 bit(&mut out,0x0c,6,false);
 Ok((out,*polls as u8))
}
pub(crate) fn plan(name:&str,args:&[u16])->Result<Vec<I>,String>{
 let mut out=Vec::new();
 match (name,args){
  ("hal_timer0_configure",[prescale,preload])=>{
   let bits=match prescale{1=>8,2=>0,4=>1,8=>2,16=>3,32=>4,64=>5,128=>6,256=>7,_=>return Err("Timer0 prescale must be 1, 2, 4, 8, 16, 32, 64, 128 or 256".into())};
   let preload=u8::try_from(*preload).map_err(|_|"Timer0 preload must be 0..255")?;
   // Preserve OPTION_REG upper two bits (RBPU/INTEDG); internal clock,
   // clear edge-select, and configure prescaler assignment/bits.
   bank(&mut out,0x81);
   for n in 0..6{out.push(I::Bit(if bits&(1<<n)!=0{B::Bsf}else{B::Bcf},1,n));}
   bank(&mut out,0);write(&mut out,1,preload);bit(&mut out,0x0b,2,false);
  }
  ("hal_timer1_configure",[prescale,preload])=>{
   let bits=match prescale{1=>0,2=>0x10,4=>0x20,8=>0x30,_=>return Err("Timer1 prescale must be 1, 2, 4 or 8".into())};
   // Stop before changing either byte. Internal clock, no gate/oscillator.
   write(&mut out,0x10,0);
   write(&mut out,0x0f,(*preload>>8)as u8);
   write(&mut out,0x0e,*preload as u8);
   bit(&mut out,0x0c,0,false);write(&mut out,0x10,bits|1);
  }
  ("hal_timer2_configure",[prescale,postscale,pr2])=>{
   let bits=match prescale{1=>0,4=>1,16=>2,_=>return Err("Timer2 prescale must be 1, 4 or 16".into())};
   if !(1..=16).contains(postscale){return Err("Timer2 postscale must be 1..16".into());}
   let pr2=u8::try_from(*pr2).map_err(|_|"Timer2 PR2 must be 0..255")?;
   write(&mut out,0x12,0);write(&mut out,0x11,0);
   write(&mut out,0x92,pr2);bit(&mut out,0x0c,1,false);
   write(&mut out,0x12,4|bits|((*postscale as u8-1)<<3));
  }
  ("hal_pwm_dual_prepare",[prescale,pr2,duty1,duty2])=>{
   let bits=match prescale{1=>0,4=>1,16=>2,_=>return Err("PWM prescale must be 1, 4 or 16".into())};
   let pr2=u8::try_from(*pr2).map_err(|_|"PWM PR2 must be 0..255")?;
   let limit=(4*(u16::from(pr2)+1)).min(1023);
   if *duty1>limit||*duty2>limit{return Err(format!("PWM duty codes must be 0..{limit} for this PR2"));}
   // Own both CCP channels and Timer2. Disconnect pins before reconfiguration.
   bit(&mut out,0x87,1,true);bit(&mut out,0x87,2,true);
   write(&mut out,0x17,0);write(&mut out,0x1d,0);write(&mut out,0x12,0);
   write(&mut out,0x11,0);write(&mut out,0x92,pr2);
   // CCP1 single-output P1A, no auto-shutdown/restart, no bridge/deadband.
   write(&mut out,0x9b,0);write(&mut out,0x9c,0);write(&mut out,0x9d,1);
   write(&mut out,0x15,(*duty1>>2)as u8);write(&mut out,0x1b,(*duty2>>2)as u8);
   write(&mut out,0x17,12|(((*duty1&3)as u8)<<4));
   write(&mut out,0x1d,12|(((*duty2&3)as u8)<<4));
   bit(&mut out,0x0c,1,false);write(&mut out,0x12,4|bits);
  }
  ("hal_pwm_dual_connect",[])=>{
   // Intended after prepare, with no intervening raw timer/CCP changes.
   // A sticky TMR2IF indicates at least one elapsed period (postscale=1).
   // Keep W=0/1 while changing bank; Z controls both adjacent bit writes.
   bank(&mut out,0);out.push(I::Literal(L::Movlw,0));
   out.push(I::Bit(B::Btfsc,0x0c,1));out.push(I::Literal(L::Movlw,1));
   out.push(I::Literal(L::Xorlw,0));
   bank(&mut out,0x87);
   for n in [1,2]{out.push(I::Bit(B::Btfss,d::STATUS,2));out.push(I::Bit(B::Bcf,7,n));}
   bank(&mut out,0);
  }
  ("hal_pwm_dual_stop",[])=>{
   bit(&mut out,0x87,1,true);bit(&mut out,0x87,2,true);
   write(&mut out,0x17,0);write(&mut out,0x1d,0);
   bit(&mut out,0x12,2,false);
  }
  ("hal_gpio_configure",[port,mask,initial])=>{
   let addr=gpio_port(*port)?;
   let mask=u8::try_from(*mask).map_err(|_|"GPIO input mask must be 0..255")?;
   let initial=u8::try_from(*initial).map_err(|_|"GPIO initial latch must be 0..255")?;
   // Whole-port write avoids the classic PORT bit read-modify-write problem.
   write(&mut out,addr+0x80,255);write(&mut out,addr,initial);write(&mut out,addr+0x80,mask);
  }
  ("hal_gpio_read",[port])=>{
   let addr=gpio_port(*port)?;bank(&mut out,addr);
   out.push(I::Byte(O::Movf,d::file(addr),Dest::W));bank(&mut out,0);
  }
  ("hal_uart_configure",[baud])=>{
   if ![1200,2400,4800,9600,19200,38400].contains(baud){return Err("UART baud must be 1200, 2400, 4800, 9600, 19200 or 38400".into());}
   let baud=u32::from(*baud);
   let bit_cycles=(1_000_000+baud/2)/baud;
   let divisor=(bit_cycles-1)as u16;
   let [lo,hi]=divisor.to_le_bytes();
   // Polling TX, 8N1, BRG16=1/BRGH=1, normal polarity.
   // Reconfiguration may abort pending transmission: flush first.
   write(&mut out,0x98,0);write(&mut out,0x18,0);
   bit(&mut out,0x8c,4,false);bit(&mut out,0x8c,5,false);
   bit(&mut out,0x87,7,true);bit(&mut out,0x87,6,true);
   write(&mut out,0x187,8);write(&mut out,0x99,lo);write(&mut out,0x9a,hi);
   write(&mut out,0x18,128);write(&mut out,0x98,0x24);
  }
  ("hal_uart_stop",[])=>{
   write(&mut out,0x98,0);write(&mut out,0x18,0);
   bit(&mut out,0x87,6,true);bit(&mut out,0x87,7,true);
  }
  ("hal_timer1_stop",[])=>bit(&mut out,0x10,0,false),
  ("hal_timer2_stop",[])=>bit(&mut out,0x12,2,false),
  (name,[]) if known(name)&&name.ends_with("_clear")=>{
   let (addr,n)=flag(name).unwrap();bit(&mut out,addr,n,false);
  }
  (name,[]) if known(name)&&name.ends_with("_elapsed")=>{
   let (addr,n)=flag(name).unwrap();
   bank(&mut out,addr);out.push(I::Literal(L::Movlw,0));
   out.push(I::Bit(B::Btfsc,d::file(addr),n));
   out.push(I::Literal(L::Movlw,1));bank(&mut out,0);
  }
  _=>return Err(format!("Invalid HAL arguments: {name}; see HAL signatures")),
 }
 Ok(out)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn register_plans_are_exact(){
   let p=plan("hal_timer1_configure",&[8,0x1234]).unwrap();
   let words=p.iter().map(|i|i.encode().unwrap()).collect::<Vec<_>>();
   assert!(words.windows(2).any(|w|w==[0x3012,0x008f]));
   assert!(words.windows(2).any(|w|w==[0x3034,0x008e]));
   assert!(words.windows(2).any(|w|w==[0x3031,0x0090]));
   assert!(words.contains(&0x100c));
   let p=plan("hal_timer2_configure",&[16,16,255]).unwrap();
   assert!(p.iter().map(|i|i.encode().unwrap()).collect::<Vec<_>>().windows(2).any(|w|w==[0x307e,0x0092]));
 }
}
