//! Opt-in Timer0 runtime and explicit atomic foreground snapshots.
//! F887 only; internal clock, no Timer0 prescale, single leaf handler.
use super::*;
impl Compiler{
    pub(super) fn enable_timer0(&mut self)->R<()>{
        if !self.timer0_isr||self.memory.leaf{return err("enable_timer0_interrupt requires foreground Timer0 handler")}
        self.bank(0)?;
        self.emit(I::Bit(B::Bcf,d::INTCON,7));
        self.emit(I::Bit(B::Bcf,d::INTCON,6)); // no peripheral interrupts
        self.emit(I::Bit(B::Bcf,d::INTCON,3)); // no PORTB change interrupt
        self.emit(I::Bit(B::Bcf,d::INTCON,4)); // no external INT interrupt
        self.bank(0x81)?;
        self.emit(I::Bit(B::Bcf,1,5)); // T0CS = internal instruction clock
        self.emit(I::Bit(B::Bsf,1,3)); // PSA = prescaler assigned to WDT
        self.bank(0)?;
        self.emit(I::Clrf(1));
        self.emit(I::Bit(B::Bcf,d::INTCON,2));
        self.emit(I::Bit(B::Bsf,d::INTCON,5));
        self.emit(I::Bit(B::Bsf,d::INTCON,7));
        Ok(())
    }
    pub(super) fn atomic_read_u16(&mut self,c:&syn::ExprCall,to:u8,w:u8)->R<()>{
        if !self.timer0_isr||self.memory.leaf||!c.attrs.is_empty()||c.args.len()!=1||w!=2{return err("atomic_read_u16 requires Timer0 foreground and one u16 static")}
        let name=ident(&c.args[0])?;
        let v=self.type_var(&name)?;
        if !self.is_global(&v)||!v.mutable||v.layout!=Layout::Wide(2){return err("atomic_read_u16 requires mutable u16 static")}
        let saved=self.next;let flag=self.alloc()?;
        self.emit(I::Clrf(flag));
        self.emit(I::Bit(B::Btfsc,d::INTCON,7));
        self.emit(I::Bit(B::Bsf,flag,0));
        self.emit(I::Bit(B::Bcf,d::INTCON,7));
        self.observe_raw(v.binding_id,Projection::Whole,PlaceType::U16,AccessKind::CopyRead,c.span());
        self.wide_copy(v.addr,to,2);
        self.emit(I::Bit(B::Btfsc,flag,0));
        self.emit(I::Bit(B::Bsf,d::INTCON,7));
        self.next=saved;Ok(())
    }
}
