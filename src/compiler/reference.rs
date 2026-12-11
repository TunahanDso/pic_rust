//! CEP-OWN-02A: lexical, non-escaping scalar loans with static addresses.
//! No runtime pointer, reference copying/reborrowing, or NLL.
use super::*;

#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Loan{
    pub place:place::Place,
    pub ty:Scalar,
    pub mutable:bool,
}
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
        Ok(())
    }
    fn loan_place(&self,e:&Expr)->R<(Var,u8,Projection,Scalar)>{
        match e{
            Expr::Paren(p)=>self.loan_place(&p.expr),
            Expr::Path(_)=>{
                let v=self.var(&ident(e)?)?;
                let ty=match v.layout{Layout::Byte=>Scalar::Byte,Layout::Bool=>Scalar::Bool,Layout::Wide(w)=>Scalar::Wide(w),_=>return err("borrow requires a scalar place")};
                Ok((v,0,Projection::Whole,ty))
            }
            Expr::Field(f)=>{
                let (v,offset,i,ty)=self.field(f)?;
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
    pub(super) fn deref_loan(&self,e:&Expr)->R<(Var,Loan)>{
        if let Expr::Paren(p)=e{return self.deref_loan(&p.expr)}
        let v=self.var(&ident(e)?)?;
        let Layout::Reference(l)=v.layout.clone() else{return err("dereference requires a local reference binding")};
        Ok((v,l))
    }
    pub(super) fn deref_read(&mut self,e:&Expr,expected:Scalar,span:proc_macro2::Span)->R<u8>{
        let (v,l)=self.deref_loan(e)?;
        if l.ty!=expected{return err("dereference type mismatch")}
        self.observe_raw(l.place.binding,l.place.projection,place_type(l.ty),AccessKind::DerefRead,span);
        Ok(v.addr)
    }
    pub(super) fn deref_write(&mut self,e:&Expr,value:&Expr,span:proc_macro2::Span)->R<()>{
        let (v,l)=self.deref_loan(e)?;
        if !l.mutable{return err("cannot write through a shared reference")}
        match l.ty{
            Scalar::Wide(w)=>{
                let saved=self.next;let tmp=self.wide_alloc(w)?;
                self.wide_value(value,tmp,w)?;self.wide_copy(tmp,v.addr,w);self.next=saved;
            }
            ty=>{self.scalar_value(value,ty)?;self.emit(I::Movwf(v.addr));}
        }
        self.observe_raw(l.place.binding,l.place.projection,place_type(l.ty),AccessKind::DerefWrite,span);
        Ok(())
    }
}
