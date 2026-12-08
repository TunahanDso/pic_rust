//! F887 asynchronous 8N1 receive boundary model.
//! Host supplies a byte and explicit framing status, not sampled electrical bits.
use std::collections::VecDeque;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct UartRxByte{pub byte:u8,pub framing_error:bool}
#[derive(Clone,Copy,Debug)]
struct Incoming{data:UartRxByte,end:u64}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct UartRxDiagnostics{
 pub accepted:u64,pub overrun_lost:u64,pub rejected:u64,pub aborted:u64,pub empty_reads:u64,
}
#[derive(Clone,Debug,Default)]
pub(super) struct Rx{
 fifo:VecDeque<UartRxByte>,incoming:Option<Incoming>,overrun:bool,diagnostics:UartRxDiagnostics,
}
impl Rx{
 pub fn front(&self)->Option<UartRxByte>{self.fifo.front().copied()}
 pub fn len(&self)->usize{self.fifo.len()}
 pub fn overrun(&self)->bool{self.overrun}
 pub fn pending(&self)->bool{self.incoming.is_some()}
 pub fn diagnostics(&self)->UartRxDiagnostics{self.diagnostics}
 pub fn schedule(&mut self,now:u64,cycles:Option<u32>,data:UartRxByte)->Result<(),String>{
    let end=cycles.and_then(|n|now.checked_add(10*u64::from(n)));
    if self.overrun||self.incoming.is_some()||end.is_none(){
        self.diagnostics.rejected=self.diagnostics.rejected.saturating_add(1);
        return Err("UART RX unavailable, busy, overrun or unsupported configuration".into())
    }
    self.incoming=Some(Incoming{data,end:end.unwrap()});Ok(())
 }
 pub fn abort(&mut self){
    if self.incoming.take().is_some(){self.diagnostics.aborted=self.diagnostics.aborted.saturating_add(1);}
 }
 pub fn reset_receiver(&mut self){self.abort();self.fifo.clear();self.overrun=false;}
 pub fn clear_overrun(&mut self){self.abort();self.overrun=false;}
 pub fn tick(&mut self,now:u64){
    if !self.incoming.is_some_and(|p|now>=p.end){return}
    let p=self.incoming.take().unwrap();
    if self.fifo.len()==2{
        self.overrun=true;
        self.diagnostics.overrun_lost=self.diagnostics.overrun_lost.saturating_add(1);
    }else{
        self.fifo.push_back(p.data);
        self.diagnostics.accepted=self.diagnostics.accepted.saturating_add(1);
    }
 }
 pub fn read(&mut self)->u8{
    match self.fifo.pop_front(){
        Some(p)=>p.byte,
        None=>{self.diagnostics.empty_reads=self.diagnostics.empty_reads.saturating_add(1);0}
    }
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn fifo_and_recovery(){
    let mut r=Rx::default();
    for (i,byte) in [0,1,2].into_iter().enumerate(){
        r.schedule(i as u64*10,Some(1),UartRxByte{byte,framing_error:byte==1}).unwrap();
        r.tick(i as u64*10+9);assert!(r.pending());
        r.tick(i as u64*10+10);
    }
    assert_eq!(r.len(),2);assert!(r.overrun());assert_eq!(r.diagnostics().overrun_lost,1);
    assert_eq!(r.read(),0);assert!(r.front().unwrap().framing_error);
    r.clear_overrun();assert_eq!(r.read(),1);assert!(!r.overrun());
    assert_eq!(r.read(),0);assert_eq!(r.diagnostics().empty_reads,1);
 }
}
