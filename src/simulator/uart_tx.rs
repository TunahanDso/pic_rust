//! Limited F887 asynchronous 8N1 transmitter. No external transport.
use std::collections::VecDeque;
const LIMIT:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct UartTxFrame{
    pub byte:u8,
    pub start_cycle:u64,
    pub end_cycle:u64,
    pub bit_cycles:u32,
}
#[derive(Clone,Debug,Default)]
pub(super) struct Tx{
    queued:Option<u8>,
    active:Option<UartTxFrame>,
    events:VecDeque<UartTxFrame>,
    rejected:u64,
    aborted:u64,
    dropped:u64,
}
impl Tx{
    pub fn enqueue(&mut self,byte:u8,enabled:bool){
        if !enabled||self.queued.is_some(){self.rejected=self.rejected.saturating_add(1);}
        else{self.queued=Some(byte);}
    }
    pub fn abort(&mut self){
        self.aborted=self.aborted.saturating_add(self.active.take().is_some() as u64+self.queued.take().is_some() as u64);
    }
    pub fn empty(&self)->bool{self.queued.is_none()}
    pub fn idle(&self)->bool{self.active.is_none()}
    pub fn events(&self)->&VecDeque<UartTxFrame>{&self.events}
    pub fn counts(&self)->(u64,u64,u64){(self.rejected,self.aborted,self.dropped)}
    pub fn level(&self,now:u64)->bool{
        let Some(frame)=self.active else{return true};
        let bit=(now.saturating_sub(frame.start_cycle))/u64::from(frame.bit_cycles);
        match bit{0=>false,1..=8=>frame.byte&(1<<(bit-1))!=0,_=>true}
    }
    pub fn tick(&mut self,start:u64,end:u64,bit_cycles:u32){
        // Transfer at a model boundary; no baud-clock phase, hardware
        // TXIF propagation delay or one-cycle inter-frame gap modeled.
        let mut at=start;
        loop{
            if let Some(frame)=self.active{
                if frame.end_cycle>end{break}
                at=frame.end_cycle;
                self.active=None;
                if self.events.len()==LIMIT{self.events.pop_front();self.dropped=self.dropped.saturating_add(1);}
                self.events.push_back(frame);
            }
            if let Some(byte)=self.queued.take(){
                self.active=Some(UartTxFrame{byte,start_cycle:at,end_cycle:at+10*u64::from(bit_cycles),bit_cycles});
            }else{break}
        }
    }
}
/// Nominal instruction cycles per bit, for the four asynchronous BRG modes.
pub(super) fn bit_cycles(txsta:u8,rcsta:u8,baudctl:u8,low:u8,high:u8)->Option<u32>{
    if txsta&0x78!=0x20||rcsta&0x80==0||baudctl&0x13!=0{return None}
    let wide=baudctl&8!=0;let fast=txsta&4!=0;
    let n=if wide{u32::from(u16::from_le_bytes([low,high]))}else{u32::from(low)};
    let scale=match (wide,fast){(false,false)=>16,(true,true)=>1,_=>4};
    Some((n+1)*scale)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn bounded_history_and_abort(){
        let mut tx=Tx::default();
        for i in 0..1030u64{
            tx.enqueue(i as u8,true);tx.tick(i*10,(i+1)*10,1);
        }
        assert_eq!(tx.events().len(),1024);assert_eq!(tx.events()[0].byte,6);
        assert_eq!(tx.counts(),(0,0,6));
        tx.enqueue(1,true);tx.tick(10300,10301,4);
        tx.enqueue(2,true);tx.enqueue(3,true);tx.abort();
        assert_eq!(tx.counts(),(1,2,6));assert!(tx.idle()&&tx.empty());
    }
}
