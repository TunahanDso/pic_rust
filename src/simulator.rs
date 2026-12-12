//! Instruction-level classic PIC16 model. Not a cycle-accurate peripheral simulator.
use std::collections::{BTreeSet,VecDeque};
mod uart_tx;
mod uart_rx;
pub use uart_tx::UartTxFrame;
pub use uart_rx::{UartRxByte,UartRxDiagnostics};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SignalSample{pub cycle:u64,pub levels:[u8;4],pub directions:[u8;4]}
const SIGNAL_LIMIT:usize=8192;
#[derive(Clone,Copy,Debug)]
struct AdcConversion{code:u16,right:bool,remaining:u64}

use crate::{Device,Build,device_info};
#[derive(Clone,Debug)]
pub struct Machine {
 pub device:Device,pub program:Vec<u16>,pub pc:u16,pub w:u8,pub cycles:u64,pub stack:Vec<u16>,
 pub breakpoints:BTreeSet<u16>,pub halted:Option<String>,pub trace:Vec<(u64,u16,u16)>,
 interrupt_active:bool,
 eeprom:[u8;256], ee_key:Option<(u8,u64)>, ee_pending:Option<(u8,u8,u64)>,
 // Architectural instruction history is independent of the public debugger trace.
 ee_opcodes:[u16;5],
 analog_inputs:[Option<u16>;4], adc_pending:Option<AdcConversion>,
 uart_tx:uart_tx::Tx,uart_rx:uart_rx::Rx,
 timer0_phase:u16, timer0_inhibit:u8, timer1_phase:u8, prescale_phase:u8, timer_post:u8, duty_latch:u16, duty1_latch:u16, ram:[u8;512],inputs:[u8;4],pub gpio_events:Vec<(u64,u8)>,
 pub signals:VecDeque<SignalSample>,capture_signals:bool,pub signal_dropped:u64,
}
impl Machine {
 pub fn from_build(build:&Build)->Result<Self,String>{Self::new(&build.target,build.image.clone())}
 pub fn new(target:&str,program:Vec<u16>)->Result<Self,String>{
  let device=*device_info(target).ok_or("Unsupported simulator target")?;
  if program.is_empty()||program.len()>device.flash_words||program.iter().any(|w|*w>0x3fff){return Err("Invalid program image".into());}
  let mut m=Self{device,program,pc:0,w:0,cycles:0,stack:vec![],breakpoints:BTreeSet::new(),halted:None,trace:vec![],interrupt_active:false,eeprom:[255;256],ee_key:None,ee_pending:None,ee_opcodes:[0xffff;5],analog_inputs:[None;4],adc_pending:None,uart_tx:Default::default(),uart_rx:Default::default(),timer0_phase:0,timer0_inhibit:0,timer1_phase:0,prescale_phase:0,timer_post:0,duty_latch:0,duty1_latch:0,ram:[0;512],inputs:[0;4],gpio_events:vec![],signals:VecDeque::new(),capture_signals:false,signal_dropped:0};m.reset();Ok(m)
 }
 pub fn reset(&mut self){let interrupted=self.ee_pending.take().is_some();self.ee_key=None;self.ee_opcodes=[0xffff;5];self.pc=0;self.w=0;self.cycles=0;self.stack.clear();self.halted=None;self.interrupt_active=false;self.analog_inputs=[None;4];self.adc_pending=None;self.uart_tx=Default::default();self.uart_rx=Default::default();self.ram=[0;512];if interrupted{self.ram[0x18c]=8;}self.timer0_phase=0;self.timer0_inhibit=0;if self.device.id=="pic16f887"{self.ram[0x81]=255;self.ram[0x188]=255;self.ram[0x189]=63;self.ram[0x98]=2;}self.timer1_phase=0;self.prescale_phase=0;self.timer_post=0;self.duty_latch=0;self.duty1_latch=0;self.ram[0x92]=255;self.ram[0x19d]=1;self.ram[3]=0x18;for p in 0x85..=0x88{self.ram[p]=255;}self.trace.clear();self.gpio_events.clear();self.inputs=[0;4];self.clear_signals();}
 fn canonical(&self,a:usize)->usize{let f=a&127;if self.device.id=="pic16f887"&&a&511==0x101{return 1;}if self.device.id=="pic16f887"&&a&511==0x181{return 0x81;}if [2,3,4,10,11].contains(&f)||f>=0x70{f}else{a&511}}
 pub fn memory(&self,address:u16)->u8{
  let a=self.canonical(address as usize);
  if a==2{return self.pc as u8;}
  if self.device.id=="pic16f887"&&a==0x18d{return 0;}
  if a==0x1a&&self.device.id=="pic16f887"{return self.uart_rx.front().map(|p|p.byte).unwrap_or(0);}
  if (5..=8).contains(&a){let i=a-5;let tris=self.ram[a+128];let mut value=(self.ram[a]&!tris)|(self.inputs[i]&tris);if a==7{if let Some((_,_,high))=self.ccp2_pwm(){value=(value&!2)|((high as u8)<<1);}if let Some((_,_,high))=self.ccp1_pwm(){value=(value&!4)|((high as u8)<<2);}}return value;}
  self.ram[a]
 }
 pub fn latch(&self,address:u16)->u8{self.ram[self.canonical(address as usize)]}
 pub fn input(&mut self,port:u16,value:u8)->Result<(),String>{
  if !(5..=8).contains(&port)||(port==8&&!self.device.port_d){return Err("Unsupported virtual input port".into());}self.inputs[(port-5)as usize]=value;self.sample_signals();Ok(())
 }
 /// Set an explicit quantized 10-bit analog stimulus (None = unavailable).
 /// AN0..AN3 only; no voltage, impedance, acquisition or noise simulation.
 pub fn analog_input(&mut self,channel:u8,code:Option<u16>)->Result<(),String>{
    if self.device.id!="pic16f887"||channel>3{return Err("ADC model supports PIC16F887 AN0..AN3 only".into());}
    if code.is_some_and(|v|v>1023){return Err("Analog stimulus must be 0..1023".into());}
    self.analog_inputs[channel as usize]=code;Ok(())
 }
 /// Read the currently configured virtual stimulus, not the captured ADC sample.
 pub fn analog_stimulus(&self,channel:u8)->Result<Option<u16>,String>{
    if self.device.id!="pic16f887"||channel>3{return Err("ADC model supports PIC16F887 AN0..AN3 only".into());}
    Ok(self.analog_inputs[channel as usize])
 }
 /// True only for a scheduled, supported conversion, not every asserted GO bit.
 pub fn adc_conversion_pending(&self)->bool{self.adc_pending.is_some()}
 fn adc_control_write(&mut self,address:usize,old:u8,new:u8){
    if self.device.id!="pic16f887"{return}
    if address==0x9f{
        if old!=new{self.adc_pending=None;}
        return
    }
    if address!=0x1f{return}
    if new&3!=3{self.adc_pending=None;return}
    if old&2!=0{
        if old!=new{self.adc_pending=None;}
        return
    }
    // Snapshot at the GO rising edge. Unsupported settings/unavailable inputs
    // leave GO high without completing; explicit abort and retry are required.
    self.adc_pending=None;
    let channel=(new>>2)&15;
    let tad=match new>>6{1=>2,2=>8,_=>return};
    if channel>3||self.ram[0x9f]&0x30!=0{return}
    let mask=1u8<<channel;
    if self.ram[0x188]&mask==0||self.ram[0x85]&mask==0{return}
    if let Some(code)=self.analog_inputs[channel as usize]{
        self.adc_pending=Some(AdcConversion{code,right:self.ram[0x9f]&128!=0,remaining:11*tad});
    }
 }
 fn tick_adc(&mut self,cycles:u64){
    if let Some(mut conversion)=self.adc_pending.take(){
        if cycles<conversion.remaining{conversion.remaining-=cycles;self.adc_pending=Some(conversion);return}
        let result=if conversion.right{conversion.code}else{conversion.code<<6};
        let [lo,hi]=result.to_le_bytes();
        self.ram[0x9e]=lo;self.ram[0x1e]=hi;
        self.ram[0x1f]&=!2;self.ram[0x0c]|=0x40;
    }
 }
 /// F887 normal-polarity asynchronous 8N1 TX configuration, in instruction cycles.
 pub fn uart_bit_cycles(&self)->Option<u32>{
    if self.device.id!="pic16f887"{return None}
    uart_tx::bit_cycles(self.ram[0x98],self.ram[0x18],self.ram[0x187],self.ram[0x99],self.ram[0x9a])
 }
 /// Separate virtual TX line, not a PORTC pin/electrical mux.
 pub fn uart_tx_level(&self)->Option<bool>{self.uart_bit_cycles().map(|_|self.uart_tx.level(self.cycles))}
 pub fn uart_tx_events(&self)->&VecDeque<UartTxFrame>{self.uart_tx.events()}
 /// (rejected writes, aborted bytes, dropped history entries), model diagnostics.
 pub fn uart_tx_diagnostics(&self)->(u64,u64,u64){self.uart_tx.counts()}
 /// Supported receive baud independent of TXEN. Continuous 8-bit receive only.
 pub fn uart_rx_bit_cycles(&self)->Option<u32>{
    if self.device.id!="pic16f887"||self.ram[0x18]&0xf8!=0x90||self.ram[0x98]&0x10!=0{return None}
    uart_tx::bit_cycles(0x20|(self.ram[0x98]&4),self.ram[0x18],self.ram[0x187],self.ram[0x99],self.ram[0x9a])
 }
 /// Schedule one explicit incoming frame at this instruction boundary.
 /// No sampled waveform or external serial transport. FERR is supplied by host.
 pub fn uart_receive(&mut self,byte:u8,framing_error:bool)->Result<(),String>{
    if self.device.id!="pic16f887"{return Err("UART RX supports PIC16F887 only".into())}
    if self.halted.is_some(){return Err("Cannot receive into a halted machine".into())}
    let mode=self.uart_rx_bit_cycles();
    self.uart_rx.schedule(self.cycles,mode,UartRxByte{byte,framing_error})
 }
 pub fn uart_rx_pending(&self)->bool{self.uart_rx.pending()}
 pub fn uart_rx_len(&self)->usize{self.uart_rx.len()}
 pub fn uart_rx_peek(&self)->Option<UartRxByte>{self.uart_rx.front()}
 pub fn uart_rx_diagnostics(&self)->UartRxDiagnostics{self.uart_rx.diagnostics()}
 fn sync_uart_rx(&mut self){
    if self.device.id!="pic16f887"{return}
    self.ram[0x0c]=(self.ram[0x0c]&!0x20)|if self.uart_rx.len()>0{0x20}else{0};
    self.ram[0x18]=(self.ram[0x18]&!7)
        |if self.uart_rx.overrun(){2}else{0}
        |if self.uart_rx.front().is_some_and(|p|p.framing_error){4}else{0};
    self.ram[0x1a]=self.uart_rx.front().map(|p|p.byte).unwrap_or(0);
 }
 fn uart_write(&mut self,a:usize,old:u8,new:u8){
    if self.device.id!="pic16f887"{return}
    // SPEN reset discards buffered receive data; CREN clear unlocks OERR
    // while retaining unread bytes in this boundary model.
    match a{
        0x18 if new&0x80==0=>self.uart_rx.reset_receiver(),
        0x18 if new&0x10==0=>self.uart_rx.clear_overrun(),
        0x18 if (old^new)&0xf8!=0=>self.uart_rx.abort(),
        0x98 if (old^new)&0x14!=0=>self.uart_rx.abort(),
        0x187 if (old^new)&0x1b!=0=>self.uart_rx.abort(),
        0x99|0x9a if old!=new=>self.uart_rx.abort(),
        _=>{}
    }
    match a{
        0x19=>{let enabled=self.uart_bit_cycles().is_some();self.uart_tx.enqueue(new,enabled);}
        0x98 if (old^new)&0x7c!=0=>self.uart_tx.abort(),
        0x18 if (old^new)&0x80!=0=>self.uart_tx.abort(),
        0x187 if (old^new)&0x1b!=0=>self.uart_tx.abort(),
        0x99|0x9a if old!=new=>self.uart_tx.abort(),
        _=>{}
    }
 }
 fn tick_uart(&mut self,start:u64){
    if self.device.id!="pic16f887"{return}
    let mode=self.uart_bit_cycles();
    if let Some(bit_cycles)=mode{self.uart_tx.tick(start,self.cycles,bit_cycles);}
    else{self.uart_tx.abort();}
    // Read-only hardware flags, normalized at instruction boundaries.
    self.ram[0x0c]=(self.ram[0x0c]&!0x10)|if mode.is_some()&&self.uart_tx.empty(){0x10}else{0};
    self.ram[0x98]=(self.ram[0x98]&!2)|if self.uart_tx.idle(){2}else{0};
    if self.uart_rx_bit_cycles().is_some(){self.uart_rx.tick(self.cycles);}else{self.uart_rx.abort();}
    self.sync_uart_rx();
 }
 pub fn capture_signals(&mut self,enabled:bool){if enabled!=self.capture_signals{self.capture_signals=enabled;if enabled{self.clear_signals();}}}
 pub fn clear_signals(&mut self){self.signals.clear();self.signal_dropped=0;self.sample_signals();}
 fn sample_signals(&mut self){if !self.capture_signals{return;}let mut levels=[0;4];let mut directions=[0;4];for i in 0..if self.device.port_d{4}else{3}{levels[i]=self.memory(5+i as u16);directions[i]=self.memory(0x85+i as u16);}let sample=SignalSample{cycle:self.cycles,levels,directions};if self.signals.back().is_some_and(|p|p.levels==levels&&p.directions==directions){return;}if self.signals.len()>=SIGNAL_LIMIT{self.signals.pop_front();self.signal_dropped+=1;}self.signals.push_back(sample);}
 pub fn status(&self)->u8{self.ram[3]}
 /// Explicit test-only event injection at an instruction boundary.
 /// F887 only. Caller must supply a fixture with a valid vector and reserved
 /// context storage. No flag arbitration, latency model or automatic dispatch.
 pub fn inject_interrupt(&mut self)->Result<bool,String>{
    if self.device.id!="pic16f887"{return Err("Interrupt injection fixture supports PIC16F887 only".into());}
    if self.halted.is_some(){return Err("Cannot inject into halted machine".into());}
    if self.interrupt_active{return Err("Nested interrupt injection unsupported".into());}
    if self.ram[11]&0x80==0{return Ok(false);}
    if self.stack.len()>=crate::device::STACK_DEPTH{return Err("Interrupt return stack overflow".into());}
    if self.program.len()<=4||self.pc as usize>=self.program.len(){return Err("Invalid interrupt vector or return PC".into());}
    self.ee_key=None;self.stack.push(self.pc);self.ram[11]&=!0x80;self.pc=4;self.interrupt_active=true;
    // No cycles are assigned to entry: this is a boundary event, not a latency model.
    Ok(true)
 }
 pub fn interrupt_active(&self)->bool{self.interrupt_active}
 fn file_addr(&self,f:u16)->u16{(((self.ram[3]>>5)&3)as u16)*128+(f&127)}
 // INDF is not storage: it addresses FSR plus the STATUS.IRP bit.
 fn effective_file(&self,f:u16)->Option<u16>{
    if f&127!=0{return Some(self.file_addr(f))}
    let a=u16::from(self.ram[4])|((u16::from(self.ram[3])&0x80)<<1);
    if a&127==0{None}else{Some(a)}
 }
 fn read_file(&mut self,f:u16)->u8{
    let Some(address)=self.effective_file(f)else{return 0};
    if self.device.id=="pic16f887"&&self.canonical(address as usize)==0x1a{
        let byte=self.uart_rx.read();self.sync_uart_rx();return byte
    }
    self.memory(address)
 }
 fn write_file(&mut self,f:u16,v:u8){
  let Some(address)=self.effective_file(f)else{return};
  let a=self.canonical(address as usize);
  if a==0x1a&&self.device.id=="pic16f887"{return} // RCREG is read-only.
  if self.device.id=="pic16f887"&&matches!(a,0x18c|0x18d){self.eeprom_control(a,v);return}
  if a==2{self.pc=((self.ram[10]as u16&31)<<8)|v as u16;self.cycles+=1;}
  else {let old=self.ram[a];self.ram[a]=v;self.adc_control_write(a,old,v);self.uart_write(a,old,v);if self.device.id=="pic16f887"{if a==1{self.timer0_inhibit=3;if self.ram[0x81]&8==0{self.timer0_phase=0;}}if a==0x81{self.timer0_phase=0;}}if a==0x11||a==0x12{self.prescale_phase=0;self.timer_post=0;}if a==0x0e||a==0x0f{self.timer1_phase=0;}}
 }
 /// Virtual data EEPROM, erased on new machine and retained on reset.
 /// Fixture inspection only; not a hardware endurance or retention model.
 pub fn eeprom_byte(&self,address:u8)->Result<u8,String>{
    if self.device.id!="pic16f887"{return Err("EEPROM model supports PIC16F887 only".into())}
    Ok(self.eeprom[address as usize])
 }
 fn eeprom_control(&mut self,a:usize,v:u8){
    if a==0x18d{
        self.ee_key=match (v,self.ee_key){
            (0x55,_)=>Some((0x55,self.cycles)),
            (0xaa,Some((0x55,t))) if self.cycles==t+2=>Some((0xaa,self.cycles)),
            _=>None,
        };
        return
    }
    let old=self.ram[0x18c];
    // EEPGD selects program memory, which this model deliberately excludes.
    let busy=self.ee_pending.is_some();
    self.ram[0x18c]=(v&0x8c)|if busy{2}else{0};
    if !busy&&v&0x81==1{self.ram[0x10c]=self.eeprom[self.ram[0x10d]as usize];}
    if !busy&&old&2==0&&v&0x86==6{
        // Require adjacent MOVLW 55/MOVWF EECON2/MOVLW AA/
        // MOVWF EECON2/BSF EECON1,WR, with interrupts masked.
        let exact=self.ee_opcodes==[0x3055,0x008d,0x30aa,0x008d,0x148c];
        if exact&&self.ram[11]&0x80==0&&self.ee_key==Some((0xaa,self.cycles-1)){
            self.ee_pending=Some((self.ram[0x10d],self.ram[0x10c],self.cycles+4000));
            self.ram[0x18c]|=2;
        }
        self.ee_key=None;
    }
 }
 fn tick_eeprom(&mut self){
    if let Some((address,value,deadline))=self.ee_pending{
        if self.cycles>=deadline{
            self.eeprom[address as usize]=value;
            self.ee_pending=None;self.ram[0x18c]&=!2;self.ram[0x0d]|=0x10;
        }
    }
 }
 fn timer_divisor(&self)->u8{match self.ram[0x12]&3{0=>1,1=>4,_=>16}}
 /// RC1 PWM timing in instruction cycles (one microsecond at the supported 4 MHz).
 pub fn ccp2_pwm(&self)->Option<(u32,f32,bool)>{
    if self.device.id!="pic16f887" || self.ram[0x12]&4==0 || self.ram[0x1d]&15!=12 || self.ram[0x87]&2!=0{return None}
    let scale=self.timer_divisor() as u32;
    let period=(self.ram[0x92] as u32+1)*scale;
    let high_quarters=(self.duty_latch as u32*scale).min(period*4);
    let phase=self.ram[0x11] as u32*scale+self.prescale_phase as u32;
    Some((period,high_quarters as f32/4.,phase*4<high_quarters))
 }
 /// F887 single-output CCP1 PWM on RC2; enhanced steering/bridge modes excluded.
 pub fn ccp1_pwm(&self)->Option<(u32,f32,bool)>{
    if self.device.id!="pic16f887" || self.ram[0x12]&4==0 || self.ram[0x17]&0xcf!=12 || self.ram[0x87]&4!=0{return None}
    // PSTRCON: only P1A steering, no synchronized steering transition.
    if self.ram[0x19d]&0x1f!=1{return None}
    let scale=self.timer_divisor() as u32;
    let period=(self.ram[0x92] as u32+1)*scale;
    let high_quarters=(self.duty1_latch as u32*scale).min(period*4);
    let phase=self.ram[0x11] as u32*scale+self.prescale_phase as u32;
    Some((period,high_quarters as f32/4.,phase*4<high_quarters))
 }
 // F887 internal-clock Timer1 only. External clock, oscillator and gate
 // are deliberately not modeled. Flags are sticky until firmware clears them.
 fn tick_timer0(&mut self,cycles:u64){
    if self.device.id!="pic16f887"{return}
    let option=self.ram[0x81];
    for _ in 0..cycles{
        // The write instruction itself and the following two cycles are inhibited.
        if self.timer0_inhibit>0{self.timer0_inhibit-=1;continue}
        if option&0x20!=0{continue} // External T0CKI not modeled.
        let divisor=if option&8!=0{1}else{2u16<<(option&7)};
        self.timer0_phase+=1;
        if self.timer0_phase<divisor{continue}
        self.timer0_phase=0;
        let old=self.ram[1];self.ram[1]=old.wrapping_add(1);
        if old==255{self.ram[11]|=4;}
    }
 }
 fn tick_timer1(&mut self,cycles:u64){
    if self.device.id!="pic16f887"||self.ram[0x10]&0x43!=1{return}
    let divisor=1u8<<((self.ram[0x10]>>4)&3);
    for _ in 0..cycles{
        self.timer1_phase+=1;
        if self.timer1_phase<divisor{continue}
        self.timer1_phase=0;
        let old=u16::from_le_bytes([self.ram[0x0e],self.ram[0x0f]]);
        let [lo,hi]=old.wrapping_add(1).to_le_bytes();
        self.ram[0x0e]=lo;self.ram[0x0f]=hi;
        if old==u16::MAX{self.ram[0x0c]|=1;}
    }
 }
 fn tick_timer2(&mut self,cycles:u64){
    if self.ram[0x12]&4==0{return}
    for _ in 0..cycles{
        self.prescale_phase+=1;
        if self.prescale_phase<self.timer_divisor(){continue}
        self.prescale_phase=0;
        if self.ram[0x11]==self.ram[0x92]{
            self.ram[0x11]=0;
            self.duty_latch=(self.ram[0x1b] as u16)*4+((self.ram[0x1d]>>4)&3) as u16;
            self.duty1_latch=(self.ram[0x15] as u16)*4+((self.ram[0x17]>>4)&3) as u16;
            self.timer_post+=1;
            if self.timer_post>=1+((self.ram[0x12]>>3)&15){self.ram[0x0c]|=2;self.timer_post=0;}
        }else{self.ram[0x11]=self.ram[0x11].wrapping_add(1);}
    }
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
  let start_cycles=self.cycles;let before=self.memory(self.device.gpio_port());self.pc+=1;self.cycles+=1;
  if self.device.id=="pic16f887"{self.ee_opcodes.rotate_left(1);self.ee_opcodes[4]=word;}
  self.trace.push((self.cycles,address,word));if self.trace.len()>256{self.trace.drain(..128);}
  let f=word&127;let k=word as u8;
  match word{
   0=>{},8=>self.ret()?,9=>{self.ret()?;self.ram[11]|=128;self.interrupt_active=false;},0x63=>{self.halted=Some("SLEEP (watchdog/interrupts not modeled)".into());},0x64=>{},0x100=>{self.w=0;self.zero(0);},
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
  self.tick_eeprom();
  self.tick_timer0(self.cycles-start_cycles);
  self.tick_timer1(self.cycles-start_cycles);
  self.tick_timer2(self.cycles-start_cycles);
  self.tick_adc(self.cycles-start_cycles);
  self.tick_uart(start_cycles);
  let after=self.memory(self.device.gpio_port());if before!=after{self.gpio_events.push((self.cycles,after));if self.gpio_events.len()>512{self.gpio_events.drain(..256);}}
  self.sample_signals();Ok(())
 }
 /// Timer0/Timer2/EUSART RX arbitration at instruction boundaries, F887 only.
 /// All enabled sources share vector 4; firmware must dispatch and clear them.
 fn timer0_pending(&self)->bool{
    self.device.id=="pic16f887"&&!self.interrupt_active&&self.ram[11]&0xa4==0xa4
 }
 fn timer2_pending(&self)->bool{
    self.device.id=="pic16f887"&&!self.interrupt_active&&self.ram[11]&0xc0==0xc0&&self.ram[0x8c]&self.ram[0x0c]&2!=0
 }
 fn uart_rx_interrupt_pending(&self)->bool{
    self.device.id=="pic16f887"&&!self.interrupt_active&&self.ram[11]&0xc0==0xc0&&self.ram[0x8c]&self.ram[0x0c]&0x20!=0
 }
 pub fn step(&mut self)->Result<(),String>{
    if let Some(e)=&self.halted{return Err(e.clone());}
    let r=(||{if self.timer0_pending()||self.timer2_pending()||self.uart_rx_interrupt_pending(){self.inject_interrupt()?;}self.execute()})();
    if let Err(e)=&r{self.halted=Some(e.clone());}r
 }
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

#[cfg(test)]
mod motor_acceptance {
 use super::*;
 #[test] fn experiment6_button_changes_rc1_pulse(){
   let b=crate::build(include_str!("../examples/experiment6/main.rs"),"pic16f887",4_000_000).unwrap();
   let mut m=Machine::from_build(&b).unwrap();
   m.run(50_000).unwrap();
   for (mask,width,direction) in [(1,400.,8),(1,800.,8),(2,400.,8),(4,400.,4)]{
      m.input(5,mask).unwrap();m.run(50_000).unwrap();m.input(5,0).unwrap();
      for _ in 0..3{m.run(100_000).unwrap();}
      let (period,high,_)=m.ccp2_pwm().unwrap();
      assert_eq!((period,high,m.memory(7)&12),(4000,width,direction));
   }
   let mut edges=Vec::new();let mut last=m.memory(7)&2;
   for _ in 0..20_000{if edges.len()==4{break}m.step().unwrap();let bit=m.memory(7)&2;if bit!=last{edges.push((m.cycles,bit));last=bit;}}
   assert_eq!(edges.len(),4);
   assert!((3999..=4001).contains(&(edges[2].0-edges[0].0)));
   let i=if edges[0].1!=0{0}else{1};assert!((399..=401).contains(&(edges[i+1].0-edges[i].0)));
 }
}

#[cfg(test)]mod signal_tests{use super::*;
 #[test]fn records_virtual_input_and_output(){let b=crate::build("fn main(){write_reg(TRISD,254);loop{gpio_high();delay_ms(1);gpio_low();delay_ms(1);}}",crate::TARGET,crate::CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.capture_signals(true);m.input(5,1).unwrap();m.run(5000).unwrap();assert!(m.signals.iter().any(|x|x.levels[0]&1!=0));assert!(m.signals.iter().any(|x|x.levels[3]&1!=0));assert!(m.signals.iter().any(|x|x.directions[3]&1==0));assert!(m.signals.iter().zip(m.signals.iter().skip(1)).all(|(a,b)|a.cycle<=b.cycle));m.reset();assert_eq!(m.signals.len(),1);assert_eq!(m.signals[0].cycle,0);}
}

#[cfg(test)]
mod interrupt_context_tests{
 use super::*;
 use crate::interrupt_abi;
 use crate::pic16::{Instruction as I,LiteralOp as L};
 fn fixture()->Machine{
    let mut image=vec![0;8192];
    let mut code=interrupt_abi::enter().to_vec();
    // Leaf handler deliberately clobbers W, STATUS arithmetic flags, PCLATH
    // and writes a dedicated bank-zero marker. No call or shared scratch use.
    code.extend([I::Literal(L::Movlw,0x5a),I::Movwf(0x20),I::Clrf(0x21),I::Literal(L::Movlw,0xff),I::Literal(L::Addlw,1),I::Literal(L::Movlw,0x18),I::Movwf(10)]);
    code.extend(interrupt_abi::leave());
    for (i,ins) in code.into_iter().enumerate(){image[4+i]=ins.encode().unwrap();}
    Machine::new("pic16f887",image).unwrap()
 }
 #[test]fn all_banks_pages_flags_and_w_survive(){
    for bank in 0..4u8{for page in 0..4u8{for flags in 0..8u8{for w in [0,1,0x80,0xff]{
        let mut m=fixture();m.pc=0x100+(page as u16)*2048;m.w=w;
        let status=0x18|(bank<<5)|flags;let pclath=(page<<3)|5;
        m.ram[3]=status;m.ram[10]=pclath;m.ram[11]=0xa5;
        for a in 0x70..0x7d{m.ram[a]=a as u8^0xa5;}
        let scratch=m.ram[0x70..0x7d].to_vec();
        let pc=m.pc;
        assert!(m.inject_interrupt().unwrap());assert!(m.interrupt_active());assert_eq!(m.pc,4);assert_eq!(m.ram[11],0x25);
        for _ in 0..22{m.step().unwrap();}
        assert_eq!((m.pc,m.w,m.status(),m.ram[10],m.ram[11]),(pc,w,status,pclath,0xa5));
        assert!(!m.interrupt_active());assert!(m.stack.is_empty());assert_eq!(m.latch(0x20),0x5a);
        assert_eq!(&m.ram[0x70..0x7d],scratch.as_slice());
    }}}}
 }
 #[test]fn existing_stack_and_overflow(){
    let mut m=fixture();m.pc=0x100;m.ram[11]=128;
    m.stack=vec![0x40,0x41,0x42,0x43,0x44,0x45,0x46];let before=m.stack.clone();
    assert!(m.inject_interrupt().unwrap());assert_eq!(m.stack.len(),8);
    for _ in 0..22{m.step().unwrap();}
    assert_eq!(m.stack,before);assert_eq!(m.pc,0x100);
    m.stack.push(0x47);let before=m.stack.clone();
    assert!(m.inject_interrupt().is_err());assert_eq!(m.stack,before);assert_eq!(m.pc,0x100);assert_eq!(m.ram[11],128);
 }
 #[test]fn masked_nested_reset_and_unsupported_target(){
    let mut m=fixture();m.pc=0x100;
    assert!(!m.inject_interrupt().unwrap());assert_eq!(m.pc,0x100);
    m.ram[11]=128;assert!(m.inject_interrupt().unwrap());
    m.ram[11]=128;assert!(m.inject_interrupt().is_err());assert_eq!(m.stack.len(),1);
    m.reset();assert!(!m.interrupt_active());assert!(m.stack.is_empty());
    let mut other=Machine::new("pic16f877a",vec![0;32]).unwrap();assert!(other.inject_interrupt().is_err());
 }
 #[test]fn ordinary_compiler_still_traps_and_rejects_isr_syntax(){
    let b=crate::build("fn main(){loop{}}",crate::TARGET,crate::CLOCK_HZ).unwrap();
    assert_eq!((b.image[0],b.image[4]),(0x2805,0x2804));
    assert!(crate::build("#[interrupt] fn handler(){} fn main(){loop{}}",crate::TARGET,crate::CLOCK_HZ).is_err());
 }
}

#[cfg(test)]
mod dual_pwm_tests{
 use super::*;
 fn fixture()->Machine{
    let mut m=Machine::new("pic16f887",vec![0;32]).unwrap();
    m.ram[0x87]=0xf9;m.ram[0x92]=9;m.ram[0x12]=5;
    m.ram[0x17]=12;m.ram[0x1d]=12;m.ram[0x15]=3;m.ram[0x1b]=7;
    m
 }
 #[test]fn independent_duties_shared_period(){
    let mut m=fixture();m.tick_timer2(40);
    assert_eq!(m.ccp1_pwm(),Some((40,12.,true)));
    assert_eq!(m.ccp2_pwm(),Some((40,28.,true)));
    assert_eq!(m.memory(7)&6,6);
    m.tick_timer2(12);assert_eq!(m.memory(7)&6,2);
    m.tick_timer2(16);assert_eq!(m.memory(7)&6,0);
    m.tick_timer2(12);assert_eq!(m.memory(7)&6,6);
 }
 #[test]fn duty_updates_only_at_period_boundary(){
    let mut m=fixture();m.tick_timer2(40);m.ram[0x15]=8;
    m.tick_timer2(39);assert_eq!(m.ccp1_pwm().unwrap().1,12.);
    m.tick_timer2(1);assert_eq!(m.ccp1_pwm().unwrap().1,32.);
    assert_eq!(m.ccp2_pwm().unwrap().1,28.);
 }
 #[test]fn direction_mode_steering_and_reset(){
    let mut m=fixture();m.tick_timer2(40);
    m.ram[0x87]|=4;assert!(m.ccp1_pwm().is_none());m.ram[0x87]&=!4;
    m.ram[0x17]=0x4c;assert!(m.ccp1_pwm().is_none());m.ram[0x17]=12;
    m.ram[0x19d]=3;assert!(m.ccp1_pwm().is_none());m.ram[0x19d]=1;
    m.ram[0x12]=0;assert!(m.ccp1_pwm().is_none());
    m.reset();assert_eq!(m.latch(0x19d),1);assert!(m.ccp1_pwm().is_none());
 }
 #[test]fn prescale_postscale_matrix(){
    for (bits,scale) in [(0,1u64),(1,4),(2,16),(3,16)]{
      for post in 1..=16u8{
        let mut m=fixture();m.ram[0x12]=4|bits|((post-1)<<3);
        let period=10*scale;
        m.tick_timer2(period*u64::from(post)-1);assert_eq!(m.ram[0x0c]&2,0);
        m.tick_timer2(1);assert_eq!(m.ram[0x0c]&2,2);
        assert_eq!(m.ccp1_pwm().unwrap().0,period as u32);
        assert_eq!(m.ccp2_pwm().unwrap().0,period as u32);
      }
    }
 }
}

#[cfg(test)]
mod timer1_tests{
 use super::*;
 fn fixture()->Machine{Machine::new("pic16f887",vec![0;32]).unwrap()}
 #[test]fn internal_prescale_and_sticky_overflow(){
    for bits in 0..4u8{
        let mut m=fixture();m.ram[0x10]=1|(bits<<4);
        m.ram[0x0e]=0xfe;m.ram[0x0f]=0xff;
        let scale=1u64<<bits;
        m.tick_timer1(scale*2-1);
        assert_eq!((m.latch(0x0e),m.latch(0x0f),m.latch(0x0c)&1),(255,255,0));
        m.tick_timer1(1);
        assert_eq!((m.latch(0x0e),m.latch(0x0f),m.latch(0x0c)&1),(0,0,1));
        m.tick_timer1(scale);assert_eq!(m.latch(0x0e),1);assert_eq!(m.latch(0x0c)&1,1);
    }
 }
 #[test]fn unsupported_modes_and_reset(){
    let mut m=fixture();
    for mode in [0,3,0x41]{m.ram[0x10]=mode;m.tick_timer1(32);assert_eq!(m.latch(0x0e),0);}
    m.ram[0x10]=0x31;m.tick_timer1(7);m.reset();m.ram[0x10]=0x31;
    m.tick_timer1(1);assert_eq!(m.latch(0x0e),0);
    let mut other=Machine::new("pic16f877a",vec![0;32]).unwrap();other.ram[0x10]=1;other.tick_timer1(32);assert_eq!(other.latch(0x0e),0);
 }
 #[test]fn instruction_cycles_and_counter_write(){
    let mut m=Machine::new("pic16f887",vec![0x2801,0x008e,0,0]).unwrap();
    m.ram[0x10]=0x11;m.step().unwrap();assert_eq!(m.latch(0x0e),1);
    m.tick_timer1(1);m.w=10;m.step().unwrap();assert_eq!(m.latch(0x0e),10);
    m.step().unwrap();assert_eq!(m.latch(0x0e),11);
 }
}

#[cfg(test)]
mod timer0_tests{
 use super::*;
 #[test]fn prescale_matrix_and_sticky_flag(){
    for bits in 0..8u8{
        let mut m=Machine::new("pic16f887",vec![0;32]).unwrap();
        m.ram[0x81]=bits;m.ram[1]=255;
        let div=2u64<<bits;
        m.tick_timer0(div-1);assert_eq!(m.memory(1),255);
        m.tick_timer0(1);assert_eq!(m.memory(1),0);assert_eq!(m.memory(11)&4,4);
        m.tick_timer0(div);assert_eq!(m.memory(1),1);assert_eq!(m.memory(11)&4,4);
    }
 }
 #[test]fn instruction_write_inhibit_and_aliases(){
    let mut m=Machine::new("pic16f887",vec![0x0081,0,0,0,0x110b,0x2806,0]).unwrap();
    m.ram[0x81]=8;m.ram[3]=0x58;m.w=254;
    m.step().unwrap();assert_eq!(m.memory(1),254);assert_eq!(m.memory(0x101),254);
    m.step().unwrap();m.step().unwrap();assert_eq!(m.memory(1),254);
    m.step().unwrap();assert_eq!(m.memory(1),255);
    m.step().unwrap();assert_eq!(m.memory(1),0);assert_eq!(m.memory(11)&4,4);
    m.step().unwrap();assert_eq!(m.memory(1),2);
    assert_eq!(m.memory(0x181),8);
 }
 #[test]fn reset_external_clock_and_other_target(){
    let mut m=Machine::new("pic16f887",vec![0;32]).unwrap();
    assert_eq!(m.memory(0x81),255);m.tick_timer0(100);assert_eq!(m.memory(1),0);
    m.ram[0x81]=7;m.tick_timer0(255);m.reset();m.ram[0x81]=7;
    m.tick_timer0(1);assert_eq!(m.memory(1),0);
    let mut other=Machine::new("pic16f877a",vec![0;32]).unwrap();
    other.tick_timer0(100);assert_eq!(other.memory(1),0);
 }
 #[test]fn firmware_clears_overflow(){
    let mut m=Machine::new("pic16f887",vec![0x110b,0]).unwrap();
    m.ram[0x81]=8;m.ram[11]=4;m.step().unwrap();assert_eq!(m.memory(11)&4,0);
 }
}


#[cfg(test)]
mod indirect_address_tests{
    use super::*;
    #[test]
    fn fsr_and_irp_select_indirect_data_without_rp_alias(){
        let mut m=Machine::new("pic16f887",vec![0;8192]).unwrap();
        m.ram[4]=0x20;
        m.ram[3]=0x60;
        m.write_file(0,0x12);
        assert_eq!(m.ram[0x20],0x12);
        assert_eq!(m.read_file(0),0x12);
        m.ram[3]=0xe0;
        m.write_file(0,0x34);
        assert_eq!(m.ram[0x120],0x34);
        assert_eq!(m.read_file(0),0x34);
        assert_eq!(m.ram[0x20],0x12);
        m.ram[3]=0;
        m.ram[4]=0xa0;
        m.write_file(0,0x56);
        assert_eq!(m.ram[0xa0],0x56);
    }
    #[test]
    fn indf_self_address_reads_zero_and_ignores_writes(){
        let mut m=Machine::new("pic16f887",vec![0;8192]).unwrap();
        for irp in [0,0x80]{
            for fsr in [0,0x80]{
                m.ram[3]=irp;m.ram[4]=fsr;
                let before=m.ram.clone();
                assert_eq!(m.read_file(0),0);
                m.write_file(0,0xff);
                assert_eq!(m.ram,before);
            }
        }
    }
}


#[cfg(test)]
mod frozen_controller_runtime{
    use super::*;
    #[test]
    fn original_controller_with_explicit_external_timer0_fixture(){
        let source=include_str!("../tests/fixtures/gemini_challenge/controller.rs");
        let b=crate::build(source,crate::TARGET,crate::CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();
        m.run(3000).unwrap();
        assert_eq!(m.memory(11)&0xa0,0);
        assert_eq!(m.latch(6),0);
        // External simulator fixture, NOT instructions in the frozen source:
        // configure internal clock, prescaler to WDT, reset TMR0, enable GIE/T0IE.
        m.ram[0x81]=(m.ram[0x81]&!0x20)|8;
        m.ram[1]=0;m.timer0_phase=0;m.timer0_inhibit=0;
        m.ram[11]=0xa0;
        let expected=[15,35,70,120,180,225,255,225,180,120,70,35,15,0];
        let mut seen=Vec::new();let mut last=0;
        for _ in 0..100000{
            m.step().unwrap();let out=m.latch(6);
            if out!=last{seen.push(out);last=out;if seen.len()==expected.len(){break}}
        }
        assert_eq!(seen.as_slice(),&expected);
        println!("TRS-CH-002 exact source: target={} words={} foreground_bank_zero_slots={} cycles={} PORTB_transitions={:?}",b.target,b.words,b.bank_zero_slots,m.cycles,seen);
    }
}


#[cfg(test)]
mod frozen_filter_runtime{
    use super::*;
    #[test]
    fn original_filter_with_explicit_adresh_fixture(){
        let source=include_str!("../tests/fixtures/gemini_challenge/original.rs");
        let b=crate::build(source,crate::TARGET,crate::CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();
        let samples:Vec<u8>=[15,255,0].into_iter().chain([255;8]).chain([0,1,7,8,9,10,11,12,13,14,15,128,254,0]).collect();
        let mut ring=[0u16;8];let mut idx=0;let mut peak=0;let mut lines=Vec::new();
        // External stimulus is applied to the ADC result register, not a
        // simulated ADC conversion initiated by the source.
        m.ram[0x1e]=samples[0];
        let mut out=Vec::new();let mut input_index=0;let mut reads=0;
        for _ in 0..2000000{
            let word=m.program[m.pc as usize];let bank0=m.memory(3)&0x60==0;
            if word==0x081e&&bank0{reads+=1;}
            let tx=word==0x0099&&bank0;
            let byte=m.w;
            m.step().unwrap();peak=peak.max(m.stack.len());
            if tx{
                out.push(byte);
                if byte==b'\n'{
                    let raw=samples[input_index];
                    ring[idx]=u16::from(raw);idx=(idx+1)%8;
                    let filtered=(ring.iter().map(|&v|u32::from(v)).sum::<u32>()/8)as u16;
                    let chk=u32::from(filtered)*u32::from((raw&15).min(12));
                    let expected=format!("Val: {}, Chk: {:#010X}\n",filtered,chk);
                    assert_eq!(out,expected.as_bytes(),"sample {input_index}, raw={raw}");
                    lines.push(String::from_utf8(out.clone()).unwrap());
                    out.clear();input_index+=1;
                    assert_eq!(reads,input_index);
                    if input_index==samples.len(){break}
                    m.ram[0x1e]=samples[input_index];
                }
            }
        }
        assert_eq!(input_index,samples.len());assert!(peak<=2);assert!(m.uart_tx_events().is_empty());
        println!("TRS-CH-001 exact source: target={} words={} bank_zero_slots={} peak_hardware_stack={} cycles={} samples={} TXREG_lines={:?}",b.target,b.words,b.bank_zero_slots,peak,m.cycles,samples.len(),lines);
    }
}


#[cfg(test)]
mod cross_compiler_benchmark {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::Path;
    // Intel HEX: reject bad checksums, incomplete words, conflicting bytes.
    fn image(path:&Path)->Vec<u16>{
        let mut bytes=BTreeMap::new();let mut base=0u32;let mut eof=false;
        for line in std::fs::read_to_string(path).unwrap().lines(){
            let h=line.trim().strip_prefix(':').unwrap();
            assert!(h.len()%2==0);
            let v:Vec<u8>=(0..h.len()).step_by(2).map(|i|u8::from_str_radix(&h[i..i+2],16).unwrap()).collect();
            assert!(v.len()>=5&&v.len()==v[0] as usize+5);
            assert_eq!(v.iter().fold(0u8,|s,&b|s.wrapping_add(b)),0);
            assert!(!eof);
            let a=u16::from_be_bytes([v[1],v[2]])as u32;
            match v[3]{
                0=>for (i,&b) in v[4..v.len()-1].iter().enumerate(){let addr=base+a+i as u32;if let Some(old)=bytes.insert(addr,b){assert_eq!(old,b);}},
                1=>{assert_eq!(v[0],0);eof=true;},
                2=>{assert_eq!(v[0],2);base=(u16::from_be_bytes([v[4],v[5]])as u32)<<4;},
                4=>{assert_eq!(v[0],2);base=(u16::from_be_bytes([v[4],v[5]])as u32)<<16;},
                3|5=>{},
                _=>panic!("unsupported Intel HEX record"),
            }
        }
        assert!(eof);
        let mut words=vec![0x3fff;8192];
        for i in 0..8192u32{
            match (bytes.get(&(2*i)),bytes.get(&(2*i+1))){
                (Some(&l),Some(&h))=>{words[i as usize]=u16::from_le_bytes([l,h]);assert!(words[i as usize]<=0x3fff);},
                (None,None)=>{},
                _=>panic!("partial program word"),
            }
        }
        words
    }
    fn execute(name:&str,program:Vec<u16>)->Result<String,String>{
        let mut m=Machine::new("pic16f887",program)?;
        // Identical settling time and Timer0 stimulus, no source alterations.
        while m.cycles<10000 {m.step()?;}
        if m.latch(0x86)!=0||m.latch(6)!=0||m.memory(11)&0xa0!=0{return Err("unexpected reset state".into())}
        m.ram[0x81]=(m.ram[0x81]&!0x20)|8;
        m.ram[1]=0;m.timer0_phase=0;m.timer0_inhibit=0;m.ram[11]=0xa0;
        let start=m.cycles;let mut last=0;let mut seen=Vec::new();let mut cycles=Vec::new();let mut peak=0;
        let mut isr=0;let mut active=false;let mut instructions=0;
        let expected=[15,35,70,120,180,225,255,225,180,120,70,35,15,0];
        while m.cycles-start<1000000{
            m.step()?;instructions+=1;peak=peak.max(m.stack.len());
            let now=m.interrupt_active();if now&&!active{isr+=1;}active=now;
            let out=m.latch(6);
            if out!=last{seen.push(out);cycles.push(m.cycles-start);last=out;if seen.len()==expected.len(){break}}
        }
        if seen.as_slice()!=&expected{return Err(format!("unexpected transitions {seen:?}"))}
        Ok(format!("{name}: PASS elapsed_cycles={} instructions={} peak_stack={peak} interrupt_entries={isr} transitions={seen:?} transition_cycles={cycles:?}",m.cycles-start,instructions))
    }
    #[test]
    fn controller_cross_compiler_benchmark(){
        let Ok(dir)=std::env::var("XC8_BENCHMARK_DIR")else{return};
        let dir=Path::new(&dir);
        let source=include_str!("../tests/fixtures/gemini_challenge/controller.rs");
        let rust=crate::build(source,crate::TARGET,crate::CLOCK_HZ).unwrap();
        let out=dir.join("RustPIC");std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("controller.hex"),&rust.hex).unwrap();
        std::fs::write(out.join("controller.lst"),&rust.listing).unwrap();
        std::fs::write(out.join("controller.rs"),source).unwrap();
        std::fs::write(out.join("memory.txt"),format!("bank_zero_variable_slots={} (reserved scratch excluded)\n",rust.bank_zero_slots)).unwrap();
        let mut results=Vec::new();
        results.push(execute("RustPIC",rust.image).unwrap());
        for name in ["O0","O1","O2","O3","Os"]{
            let p=dir.join(name).join("controller.hex");
            if !p.exists(){results.push(format!("{name}: NO IMAGE"));continue}
            match execute(name,image(&p)){Ok(line)=>results.push(line),Err(e)=>results.push(format!("{name}: SIMULATION NOT VERIFIED: {e}"))}
        }
        let report=results.join("\n");println!("{report}");
        std::fs::write(dir.join("simulation-results.txt"),report).unwrap();
    }
}

#[cfg(test)]
mod eeprom_protocol_tests{
    use super::*;
    #[test]
    fn unlock_sequence_is_required_and_completion_is_delayed(){
        // Bank 2: EEADR=255, EEDAT=0x5a; bank 3: enable data writes.
        let prefix=[0x1283,0x1703,0x30ff,0x008d,0x305a,0x008c,0x1683,0x138c,0x150c];
        for suffix in [
            vec![0x3055,0x008d,0x30aa,0x008d,0x148c],
            vec![0x3054,0x008d,0x30aa,0x008d,0x148c],
            vec![0x3055,0x008d,0,0x30aa,0x008d,0x148c],
            vec![0x148c],
        ].into_iter().enumerate(){
            let (i,suffix)=suffix;let mut words=prefix.to_vec();words.extend(suffix);
            let end=words.len()as u16;words.push(0x2800|end);
            let mut m=Machine::new("pic16f887",words).unwrap();m.run(30).unwrap();
            assert_eq!(m.eeprom_byte(255).unwrap(),255);
            assert_eq!(m.memory(0x18c)&2!=0,i==0);
            m.run(5000).unwrap();
            assert_eq!(m.eeprom_byte(255).unwrap(),if i==0{0x5a}else{255});
            assert_eq!(m.memory(0x18c)&2,0);
            assert_eq!(m.memory(0x0d)&0x10!=0,i==0);
        }
    }
}


#[cfg(test)]
mod eeprom_debugger_independence_tests{
    use super::*;

    fn fixture(valid:bool)->Machine{
        let mut words=vec![0x1283,0x1703,0x30ff,0x008d,0x305a,0x008c,0x1683,0x138c,0x150c];
        // Invalid: load 0xaa from a common RAM byte rather than the
        // required MOVLW opcode. The key values and timing still match.
        words.extend([0x3055,0x008d,if valid{0x30aa}else{0x0870},0x008d,0x148c]);
        let end=words.len()as u16;words.push(0x2800|end);
        let mut m=Machine::new("pic16f887",words).unwrap();
        m.ram[0x70]=0xaa;
        m
    }

    #[test]
    fn clearing_debug_trace_does_not_cancel_valid_eeprom_write(){
        let mut m=fixture(true);
        for _ in 0..14{m.trace.clear();m.step().unwrap();}
        assert_ne!(m.memory(0x18c)&2,0);
        assert_eq!(m.eeprom_byte(255).unwrap(),255);
        m.trace.clear();m.run(5000).unwrap();
        assert_eq!(m.eeprom_byte(255).unwrap(),0x5a);
        assert_eq!(m.memory(0x18c)&2,0);
        assert_ne!(m.memory(0x0d)&0x10,0);
    }

    #[test]
    fn changing_debug_trace_cannot_make_invalid_unlock_valid(){
        let mut m=fixture(false);
        for _ in 0..13{m.step().unwrap();}
        // Alter only diagnostic state, not simulated architectural state.
        m.trace=vec![(0,0,0x3055),(0,0,0x008d),(0,0,0x30aa),(0,0,0x008d)];
        m.step().unwrap();
        assert_eq!(m.memory(0x18c)&2,0);
        m.run(5000).unwrap();
        assert_eq!(m.eeprom_byte(255).unwrap(),255);
        assert_eq!(m.memory(0x0d)&0x10,0);
    }
}


#[cfg(test)]
mod uart_rx_irq_tests{
    use super::*;

    // Independent hand-encoded native fixture, not compiler-generated ISR.
    // Main loops at 0. Vector 4 clears Timer2IF, drains one RX byte into
    // bank-zero RAM, then RETFIE. No foreground W/STATUS dependence.
    fn fixture()->Machine{
        let mut m=Machine::new("pic16f887",vec![
            0x2800,0,0,0,0x108c,0x081a,0x00a0,0x0009,
        ]).unwrap();
        m.ram[0x18]=0x90; // SPEN + CREN
        m.ram[0x98]=0x24; // BRGH + TXEN
        m.ram[0x99]=25;  // 104 instruction cycles per bit
        m.ram[0x187]=0;  // 8-bit BRG
        m
    }

    fn frame(m:&mut Machine,byte:u8){
        m.uart_receive(byte,false).unwrap();
        for _ in 0..2000{
            if !m.uart_rx_pending(){break}
            m.step().unwrap();
        }
        assert!(!m.uart_rx_pending());
        assert_ne!(m.memory(0x0c)&0x20,0);
    }

    #[test]
    fn receive_interrupt_respects_all_three_enable_bits(){
        for (intcon,pie) in [(0,0x20),(0x80,0x20),(0x40,0x20),(0xc0,0)]{
            let mut m=fixture();
            m.ram[11]=intcon;m.ram[0x8c]=pie;
            frame(&mut m,0x73);
            m.run(20).unwrap();
            assert_eq!(m.pc,0);
            assert_eq!(m.uart_rx_len(),1);
            assert_eq!(m.memory(0x20),0);
            m.ram[11]=0xc0;m.ram[0x8c]=0x20;
            m.step().unwrap();
            assert!(m.interrupt_active());assert_eq!(m.pc,5);
            m.run(3).unwrap();
            assert_eq!(m.memory(0x20),0x73);
            assert_eq!(m.uart_rx_len(),0);
            assert_eq!(m.memory(0x0c)&0x20,0);
            assert!(!m.interrupt_active());assert_eq!(m.pc,0);
            assert_eq!(m.memory(11)&0xc0,0xc0);
            assert!(m.stack.is_empty());
        }
    }

    #[test]
    fn simultaneous_sources_share_vector_and_unread_fifo_retriggers(){
        let mut m=fixture();
        frame(&mut m,0x31);frame(&mut m,0x32);
        assert_eq!(m.uart_rx_len(),2);
        m.ram[0x0c]|=2;
        m.ram[0x8c]=0x22;m.ram[11]=0xc0;
        m.step().unwrap();assert_eq!(m.pc,5);
        assert_eq!(m.memory(0x0c)&2,0);
        assert!(m.interrupt_active());assert_eq!(m.stack.len(),1);
        m.run(3).unwrap();
        assert_eq!(m.memory(0x20),0x31);
        assert_eq!(m.uart_rx_len(),1);
        assert_ne!(m.memory(0x0c)&0x20,0);
        assert!(m.stack.is_empty());
        m.step().unwrap();assert_eq!(m.pc,5);
        m.run(3).unwrap();
        assert_eq!(m.memory(0x20),0x32);
        assert_eq!(m.uart_rx_len(),0);
        assert_eq!(m.memory(0x0c)&0x22,0);
        m.run(8).unwrap();assert_eq!(m.pc,0);
        assert!(m.stack.is_empty());
    }
}
