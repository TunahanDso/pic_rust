//! Opt-in Timer0 runtime and explicit atomic foreground snapshots.
//! F887 only; internal clock, configurable Timer0 prescale, single leaf handler.
use super::*;
impl Compiler{
    pub(super) fn enable_timer0(&mut self,prescale:u16)->R<()>{
        if !self.timer0_isr||self.memory.leaf{return err("enable_timer0_interrupt requires foreground Timer0 handler")}
        if ![1,2,4,8,16,32,64,128,256].contains(&prescale){return err("Timer0 prescale must be 1/2/4/8/16/32/64/128/256")}
        self.bank(0)?;
        self.emit(I::Bit(B::Bcf,d::INTCON,7));
        self.emit(I::Bit(B::Bcf,d::INTCON,6)); // no peripheral interrupts
        self.emit(I::Bit(B::Bcf,d::INTCON,3)); // no PORTB change interrupt
        self.emit(I::Bit(B::Bcf,d::INTCON,4)); // no external INT interrupt
        self.bank(0x81)?;
        self.emit(I::Bit(B::Bcf,1,5)); // T0CS = internal instruction clock
        if prescale==1{self.emit(I::Bit(B::Bsf,1,3));} // PSA = WDT
        else{
            self.emit(I::Bit(B::Bcf,1,3));
            let ps=prescale.trailing_zeros()-1;
            for bit in 0..3{self.emit(I::Bit(if ps&(1<<bit)!=0{B::Bsf}else{B::Bcf},1,bit as u8));}
        }
        self.bank(0)?;
        self.emit(I::Clrf(1));
        self.emit(I::Bit(B::Bcf,d::INTCON,2));
        self.emit(I::Bit(B::Bsf,d::INTCON,5));
        self.emit(I::Bit(B::Bsf,d::INTCON,7));
        Ok(())
    }
    // A byte load/store is one instruction on classic PIC16. ISR
    // context restoration preserves W and STATUS if interrupted before
    // or after the access. This does not promise atomic read-modify-write.
    pub(super) fn atomic_byte(&mut self,c:&syn::ExprCall,write:bool)->R<()>{
        if !(self.timer2_isr||self.timer0_isr&&!self.memory.leaf)||!c.attrs.is_empty()||c.args.len()!=if write{2}else{1}{return err("atomic byte access requires supported interrupt mode and mutable u8 static")}
        let v=self.type_var(&ident(&c.args[0])?)?;
        if !self.is_global(&v)||!v.mutable||v.layout!=Layout::Byte{return err("atomic byte access requires mutable u8 static")}
        if write{
            self.scalar_value(&c.args[1],Scalar::Byte)?;
            self.emit(I::Movwf(v.addr));
        }else{self.emit(I::Byte(O::Movf,v.addr,Dest::W));}
        self.observe_raw(v.binding_id,Projection::Whole,PlaceType::U8,if write{AccessKind::Write}else{AccessKind::CopyRead},c.span());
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

    // Value evaluated before masking; the load/store pair is indivisible.
    // GIE restoration must preserve an initially disabled interrupt state.
    pub(super) fn atomic_exchange_byte(&mut self,c:&syn::ExprCall)->R<()>{
        if !self.timer2_isr||self.memory.leaf||!c.attrs.is_empty()||c.args.len()!=2{return err("atomic_exchange_u8 requires Timer2 foreground and mutable u8 static")}
        let v=self.type_var(&ident(&c.args[0])?)?;
        if !self.is_global(&v)||!v.mutable||v.layout!=Layout::Byte{return err("atomic exchange requires mutable u8 static")}
        let saved=self.next;
        self.scalar_value(&c.args[1],Scalar::Byte)?;
        let new=self.alloc()?;self.emit(I::Movwf(new));
        let old=self.alloc()?;let flag=self.alloc()?;
        self.emit(I::Clrf(flag));
        self.emit(I::Bit(B::Btfsc,d::INTCON,7));self.emit(I::Bit(B::Bsf,flag,0));
        self.emit(I::Bit(B::Bcf,d::INTCON,7));
        self.emit(I::Byte(O::Movf,v.addr,Dest::W));self.emit(I::Movwf(old));
        self.emit(I::Byte(O::Movf,new,Dest::W));self.emit(I::Movwf(v.addr));
        self.emit(I::Bit(B::Btfsc,flag,0));self.emit(I::Bit(B::Bsf,d::INTCON,7));
        self.emit(I::Byte(O::Movf,old,Dest::W));
        self.observe_raw(v.binding_id,Projection::Whole,PlaceType::U8,AccessKind::CopyRead,c.span());
        self.observe_raw(v.binding_id,Projection::Whole,PlaceType::U8,AccessKind::Write,c.span());
        self.next=saved;Ok(())
    }
    // Checked direct-address dispatch: no FSR/INDF, no PCLATH table and
    // no hidden interrupt masking. Each selected byte access is atomic.
    pub(super) fn shared_index(&mut self,c:&syn::ExprCall,write:bool)->R<()>{
        if !self.timer2_isr||!c.attrs.is_empty()||c.args.len()!=if write{3}else{2}{return err("shared array operation requires Timer2 interrupt firmware")}
        let v=self.type_var(&ident(&c.args[0])?)?;
        let Layout::Array(n)=v.layout else{return err("expected shared byte array")};
        if !self.is_global(&v)||!v.mutable{return err("expected mutable static byte array")}
        let saved=self.next;
        self.expr(&c.args[1])?;let index=self.alloc()?;self.emit(I::Movwf(index));
        let value=if write{self.expr(&c.args[2])?;let a=self.alloc()?;self.emit(I::Movwf(a));Some(a)}else{None};
        let mut exits=Vec::new();
        for i in 0..n{
            self.emit(I::Byte(O::Movf,index,Dest::W));self.emit(I::Literal(L::Xorlw,i));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));let miss=self.jump();
            if let Some(a)=value{self.emit(I::Byte(O::Movf,a,Dest::W));self.emit(I::Movwf(v.addr+i));}
            else{self.emit(I::Byte(O::Movf,v.addr+i,Dest::W));}
            exits.push(self.jump());self.patch(miss,self.pos())?;
        }
        if !write{self.emit(I::Literal(L::Movlw,0));}
        let end=self.pos();for p in exits{self.patch(p,end)?;}
        self.observe_raw(v.binding_id,Projection::Whole,PlaceType::Aggregate,if write{AccessKind::Write}else{AccessKind::CopyRead},c.span());
        self.next=saved;Ok(())
    }
}
