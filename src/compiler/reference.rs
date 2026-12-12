//! CEP-OWN-02A: lexical, non-escaping scalar loans with static addresses.
//! No runtime pointer, reference copying/reborrowing, or NLL.
use super::*;

#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Loan{
    pub place:place::Place,
    pub ty:Scalar,
    pub mutable:bool,
}
#[derive(Clone,Debug)]
pub(super) struct CallLoan{pub place:place::Place,pub mutable:bool}
pub(super) fn place_type(ty:Scalar)->PlaceType{
    match ty{Scalar::Byte=>PlaceType::U8,Scalar::Bool=>PlaceType::Bool,Scalar::Wide(w)=>wide::wide_place(w)}
}
impl Compiler{
    // All loans live until the lexical scope containing their binding ends.
    pub(super) fn check_loan(&self,p:&place::Place,exclusive:bool)->R<()>{
        for v in self.scopes.iter().flat_map(|s|s.values()){
            if let Layout::Reference(l)=&v.layout{
                if p.may_overlap(&l.place)&&(exclusive||l.mutable){
                    return err("borrow conflict: overlapping access while a lexical loan is active")
                }
            }
        }
        for l in &self.call_loans{
            if p.may_overlap(&l.place)&&(exclusive||l.mutable){return err("borrow conflict: overlapping call argument loan")}
        }
        Ok(())
    }
    fn loan_place(&self,e:&Expr)->R<(Var,u8,Projection,Scalar)>{
        match e{
            Expr::Paren(p)=>self.loan_place(&p.expr),
            Expr::Path(_)=>{
                let v=self.var(&ident(e)?)?;
                if self.is_global(&v){return err("references to static storage unsupported")}
                let ty=match v.layout{Layout::Byte=>Scalar::Byte,Layout::Bool=>Scalar::Bool,Layout::Wide(w)=>Scalar::Wide(w),_=>return err("borrow requires a scalar place")};
                Ok((v,0,Projection::Whole,ty))
            }
            Expr::Field(f)=>{
                let (v,offset,i,ty)=self.field(f)?;
                if matches!(v.layout,Layout::RecordReference(_, _)){return err("reborrow of record reference field unsupported")}
                Ok((v,offset,Projection::Field(i),ty))
            }
            Expr::Index(i)=>{
                let v=self.var(&ident(&i.expr)?)?;
                let (len,ty)=match v.layout{Layout::Array(n)=>(n,Scalar::Byte),Layout::WideArray(n,w)=>(n,Scalar::Wide(w)),_=>return err("borrow requires a local scalar array")};
                let index=wide::index_literal(&i.index).map_err(|_|"reference index must be a constant integer")?;
                if index>=u16::from(len){return err("reference index out of bounds")}
                Ok((v,index as u8*ty.width(),Projection::ConstantIndex(index as u8),ty))
            }
            _=>err("borrow requires a statically resolved scalar place"),
        }
    }
    pub(super) fn bind_loan(&mut self,name:String,annotation:Option<&Type>,r:&syn::ExprReference,span:proc_macro2::Span)->R<()>{
        if self.memory.leaf||!r.attrs.is_empty(){return err("reference unsupported in ISR leaf or attributed expression")}
        let (v,offset,projection,ty)=self.loan_place(&r.expr)?;
        let mutable=r.mutability.is_some();
        if mutable&&!v.mutable{return err("cannot mutably borrow an immutable binding")}
        if let Some(t)=annotation{
            let Type::Reference(t)=t else{return err("reference initializer requires reference type")};
            if t.lifetime.is_some()||t.mutability.is_some()!=mutable||Scalar::from_type(&t.elem)!=Some(ty){
                return err("reference annotation mismatch or explicit lifetime unsupported")
            }
        }
        let p=place::Place{binding:v.binding_id,projection};
        self.check_loan(&p,mutable)?;
        self.observe_raw(p.binding,p.projection.clone(),place_type(ty),if mutable{AccessKind::BorrowMut}else{AccessKind::BorrowShared},r.span());
        self.bind(name,v.addr+offset,false,Layout::Reference(Loan{place:p,ty,mutable}),false,span);
        Ok(())
    }
    pub(super) fn reference_argument(&mut self,e:&Expr,expected:Scalar,mutable:bool)->R<()>{
        let Expr::Reference(r)=e else{return err("reference argument requires explicit &place or &mut place")};
        if !r.attrs.is_empty()||r.mutability.is_some()!=mutable{return err("reference argument mutability mismatch")}
        let (v,offset,projection,ty)=self.loan_place(&r.expr)?;
        if ty!=expected{return err("reference argument pointee type mismatch")}
        if mutable&&!v.mutable{return err("cannot mutably borrow an immutable binding")}
        let p=place::Place{binding:v.binding_id,projection};
        self.check_loan(&p,mutable)?;
        self.observe_raw(p.binding,p.projection.clone(),place_type(ty),if mutable{AccessKind::BorrowMut}else{AccessKind::BorrowShared},e.span());
        self.call_loans.push(CallLoan{place:p,mutable});
        self.byte(u16::from(v.addr)+u16::from(offset))
    }
    pub(super) fn record_argument(&mut self,e:&Expr,expected:&str,mutable:bool)->R<()>{
        let Expr::Reference(r)=e else{return err("record argument requires explicit borrow")};
        if !r.attrs.is_empty()||r.mutability.is_some()!=mutable{return err("record argument mutability mismatch")}
        let v=self.var(&ident(&r.expr)?)?;
        let Layout::Record(name,_)=&v.layout else{return err("record argument requires a local record owner")};
        if name!=expected{return err("nominal record reference type mismatch")}
        if mutable&&!v.mutable{return err("cannot mutably borrow an immutable binding")}
        let p=place::Place{binding:v.binding_id,projection:Projection::Whole};
        self.check_loan(&p,mutable)?;
        self.observe_raw(p.binding,p.projection.clone(),PlaceType::Aggregate,if mutable{AccessKind::BorrowMut}else{AccessKind::BorrowShared},e.span());
        self.call_loans.push(CallLoan{place:p,mutable});
        // Unit records have no addressable fields; the private receiver
        // uses a non-dereferenced sentinel, with owner identity in loans.
        self.byte(if v.layout.width()==0{0}else{v.addr as u16})
    }
    pub(super) fn deref_loan(&self,e:&Expr)->R<(Var,Loan)>{
        if let Expr::Paren(p)=e{return self.deref_loan(&p.expr)}
        let v=self.var(&ident(e)?)?;
        let l=match v.layout.clone(){Layout::Reference(l)=>l,Layout::ReferenceParam(ty,mutable)=>Loan{place:place::Place{binding:v.binding_id,projection:Projection::Whole},ty,mutable},_=>return err("dereference requires a reference binding")};
        Ok((v,l))
    }
    // Dynamic references are compiler-produced bank-zero GPR addresses.
    // No FSR value is live across expression evaluation or calls.
    // Contiguous copies below keep FSR live only inside a straight-line transfer.
    pub(super) fn select_indirect(&mut self,slot:u8,offset:u8){
        self.emit(I::Bit(B::Bcf,d::STATUS,7));
        self.emit(I::Byte(O::Movf,slot,Dest::W));
        if offset!=0{self.emit(I::Literal(L::Addlw,offset));}
        self.emit(I::Movwf(4));
    }
    // All callers use compiler-owned bank-zero GPR objects and a distinct
    // local temporary. The IRQ leaf cannot touch FSR or INDF.
    pub(super) fn indirect_load(&mut self,slot:u8,offset:u8,to:u8,width:u8){
        if width==0{return}
        self.select_indirect(slot,offset);
        for i in 0..width{
            if i!=0{self.emit(I::Byte(O::Incf,4,Dest::F));}
            self.emit(I::Byte(O::Movf,0,Dest::W));self.emit(I::Movwf(to+i));
        }
    }
    pub(super) fn indirect_store(&mut self,slot:u8,offset:u8,from:u8,width:u8){
        if width==0{return}
        self.select_indirect(slot,offset);
        for i in 0..width{
            if i!=0{self.emit(I::Byte(O::Incf,4,Dest::F));}
            self.emit(I::Byte(O::Movf,from+i,Dest::W));self.emit(I::Movwf(0));
        }
    }
    pub(super) fn deref_read(&mut self,e:&Expr,expected:Scalar,span:proc_macro2::Span,dest:Option<u8>)->R<()>{
        let (v,l)=self.deref_loan(e)?;
        if l.ty!=expected{return err("dereference type mismatch")}
        self.observe_raw(l.place.binding,l.place.projection,place_type(l.ty),AccessKind::DerefRead,span);
        if let Some(to)=dest{
            if matches!(v.layout,Layout::ReferenceParam(_, _)){
                self.indirect_load(v.addr,0,to,expected.width());
            }else{self.wide_copy(v.addr,to,expected.width());}
        }else if matches!(v.layout,Layout::ReferenceParam(_, _)){
            self.select_indirect(v.addr,0);self.emit(I::Byte(O::Movf,0,Dest::W));
        }else{self.emit(I::Byte(O::Movf,v.addr,Dest::W));}
        Ok(())
    }
    pub(super) fn deref_write(&mut self,e:&Expr,value:&Expr,span:proc_macro2::Span)->R<()>{
        let (v,l)=self.deref_loan(e)?;
        if !l.mutable{return err("cannot write through a shared reference")}
        match l.ty{
            Scalar::Wide(w)=>{
                let saved=self.next;let tmp=self.wide_alloc(w)?;
                self.wide_value(value,tmp,w)?;
                if matches!(v.layout,Layout::ReferenceParam(_, _)){self.indirect_store(v.addr,0,tmp,wide::bytes(w));}
                else{self.wide_copy(tmp,v.addr,w);}
                self.next=saved;
            }
            ty=>{self.scalar_value(value,ty)?;if matches!(v.layout,Layout::ReferenceParam(_, _)){let saved=self.next;let temp=self.alloc()?;self.emit(I::Movwf(temp));self.select_indirect(v.addr,0);self.emit(I::Byte(O::Movf,temp,Dest::W));self.emit(I::Movwf(0));self.next=saved;}else{self.emit(I::Movwf(v.addr));}}
        }
        self.observe_raw(l.place.binding,l.place.projection,place_type(l.ty),AccessKind::DerefWrite,span);
        Ok(())
    }
}
