//! Read-only borrowed u16 slices: bank-zero base address + element count.
//! Counts are physically one byte because owned arrays are bounded to 64 bytes.
use super::*;
impl Compiler{
    pub(super) fn slice_var(&self,e:&Expr)->R<Var>{
        let v=self.var(&ident(e)?)?;
        if v.layout!=Layout::SliceU16{return err("expected shared u16 slice parameter")}
        Ok(v)
    }
    pub(super) fn is_slice(&self,e:&Expr)->bool{self.slice_var(e).is_ok()}
    pub(super) fn slice_argument(&mut self,e:&Expr,to:u8)->R<()>{
        // Forwarding an existing read-only parameter preserves the descriptor.
        if self.is_slice(e){
            let v=self.slice_var(e)?;
            self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,e.span());
            self.wide_copy(v.addr,to,2);return Ok(())
        }
        let Expr::Reference(r)=e else{return err("slice argument requires &array, &array[constant..] or shared slice parameter")};
        if r.mutability.is_some()||!r.attrs.is_empty(){return err("expected shared slice borrow")}
        let (owner,start)=if let Expr::Index(i)=&*r.expr{
            let Expr::Range(range)=&*i.index else{return err("slice argument requires open-ended constant range")};
            if !range.attrs.is_empty()||range.end.is_some()||!matches!(range.limits,syn::RangeLimits::HalfOpen(_)){return err("slice range must be start..")}
            let start=match &range.start{Some(s)=>wide::index_literal(s)?,None=>0};
            (&*i.expr,start)
        }else{(&*r.expr,0)};
        let v=self.var(&ident(owner)?)?;
        let Layout::WideArray(n,2)=v.layout else{return err("slice borrow requires local u16 array")};
        if start>u16::from(n){return err("slice start out of bounds")}
        let p=place::Place{binding:v.binding_id,projection:Projection::Whole};
        self.check_loan(&p,false)?;
        self.observe_raw(p.binding,p.projection.clone(),PlaceType::Aggregate,AccessKind::BorrowShared,e.span());
        self.call_loans.push(reference::CallLoan{place:p,mutable:false});
        self.byte(u16::from(v.addr)+start*2)?;self.emit(I::Movwf(to));
        self.byte(u16::from(n)-start)?;self.emit(I::Movwf(to+1));Ok(())
    }
    pub(super) fn slice_len(&mut self,m:&syn::ExprMethodCall,to:u8,w:u8)->R<()>{
        if w!=wide::USIZE||!m.args.is_empty()||m.turbofish.is_some()||!m.attrs.is_empty(){return err("invalid slice len")}
        let v=self.slice_var(&m.receiver)?;
        self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,m.span());
        self.emit(I::Byte(O::Movf,v.addr+1,Dest::W));self.emit(I::Movwf(to));self.emit(I::Clrf(to+1));Ok(())
    }
    pub(super) fn slice_empty(&mut self,m:&syn::ExprMethodCall)->R<()>{
        if !m.args.is_empty()||m.turbofish.is_some()||!m.attrs.is_empty(){return err("invalid slice is_empty")}
        let v=self.slice_var(&m.receiver)?;
        self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,m.span());
        self.emit(I::Byte(O::Movf,v.addr+1,Dest::W));
        self.emit(I::Bit(B::Btfss,d::STATUS,2));let no=self.jump();self.materialize_condition(no)
    }
    pub(super) fn slice_index(&mut self,i:&syn::ExprIndex,to:u8,w:u8)->R<()>{
        if w!=2{return err("slice element requires u16")}
        let v=self.slice_var(&i.expr)?;
        self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,i.span());
        let saved=self.next;let slot=self.alloc()?;
        self.index_byte(&i.index)?;self.emit(I::Movwf(slot));
        // Carry set when index >= length. Trap before touching memory.
        self.emit(I::Byte(O::Movf,v.addr+1,Dest::W));
        self.emit(I::Byte(O::Subwf,slot,Dest::W));
        self.emit(I::Bit(B::Btfss,d::STATUS,0));let valid=self.jump();
        self.back(self.pos())?;self.patch(valid,self.pos())?;
        // A valid index is <= 31; doubling cannot overflow.
        self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Byte(O::Addwf,slot,Dest::W));
        self.emit(I::Byte(O::Addwf,v.addr,Dest::W));
        self.emit(I::Bit(B::Bcf,d::STATUS,7));self.emit(I::Movwf(4));
        self.emit(I::Byte(O::Movf,0,Dest::W));self.emit(I::Movwf(to));
        self.emit(I::Byte(O::Incf,4,Dest::F));
        self.emit(I::Byte(O::Movf,0,Dest::W));self.emit(I::Movwf(to+1));
        self.next=saved;Ok(())
    }
}
