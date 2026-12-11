use super::*;

#[derive(Clone)]
pub(super) enum Layout { Byte, Bool, Array(u8), Record(Vec<String>) }
impl Layout{
 pub(super) fn width(&self)->u8{match self{Self::Byte|Self::Bool=>1,Self::Array(n)=>*n,Self::Record(fields)=>fields.len() as u8}}
}
impl Compiler{
 pub(super) fn local_layout(&self,ty:&Type)->R<Layout>{
    if is_u8(ty){return Ok(Layout::Byte)}
    if matches!(ty, Type::Path(p) if p.qself.is_none() && p.path.is_ident("bool")){return Ok(Layout::Bool)}
    if let Type::Array(a)=ty{
        let len=number(&a.len)?;
        if is_u8(&a.elem)&&(1..=64).contains(&len){return Ok(Layout::Array(len as u8))}
    }
    if let Type::Path(t)=ty{
        if let Some(fields)=t.path.get_ident().and_then(|n|self.records.get(&n.to_string())){return Ok(Layout::Record(fields.clone()))}
    }
    err("expected u8, bool, [u8; 1..64], or a named byte record")
 }
 pub(super) fn init_aggregate(&mut self,ty:&Type,layout:&Layout,expr:&Expr)->R<u8>{
    let base=self.next;
    for _ in 0..layout.width(){self.alloc()?;}
    match (layout,expr){
        (Layout::Array(len),Expr::Array(a)) if a.elems.len()==*len as usize=>{
            for (i,e) in a.elems.iter().enumerate(){self.expr(e)?;self.emit(I::Movwf(base+i as u8));}
        }
        (Layout::Array(len),Expr::Repeat(a)) if number(&a.len)?==*len as u16=>{
            self.expr(&a.expr)?;for i in 0..*len{self.emit(I::Movwf(base+i));}
        }
        (Layout::Record(fields),Expr::Struct(s))=>{
            let Type::Path(t)=ty else{unreachable!()};
            if t.path.get_ident()!=s.path.get_ident()||s.rest.is_some()||fields.len()!=s.fields.len(){return err("record initializer must match declared type and fields")}
            let mut used=std::collections::BTreeSet::new();
            for field in &s.fields{
                let syn::Member::Named(name)=&field.member else{return err("expected named field")};
                let i=fields.iter().position(|f|*f==name.to_string()).ok_or("unknown field")?;
                if !used.insert(i){return err("duplicate field")}
                self.expr(&field.expr)?;self.emit(I::Movwf(base+i as u8));
            }
        }
        _=>return err("aggregate initializer does not match declaration"),
    }
    Ok(base)
 }
 pub(super) fn field(&self,e:&syn::ExprField)->R<(Var,u8)>{
    let v=self.var(&ident(&e.base)?)?;
    let (Layout::Record(fields),syn::Member::Named(name))=(&v.layout,&e.member) else{return err("expected named record field")};
    let index=fields.iter().position(|f|*f==name.to_string()).ok_or("unknown field")?;
    Ok((v,index as u8))
 }
 pub(super) fn array_access(&mut self,var:Var,index:&Expr,store:Option<u8>)->R<()>{
    let Layout::Array(len)=var.layout else{return err("expected byte array")};
    let access=|c:&mut Compiler,i:u8|{
        let addr=var.addr+i;
        if let Some(value)=store{c.emit(I::Byte(O::Movf,value,Dest::W));c.emit(I::Movwf(addr));}
        else{c.emit(I::Byte(O::Movf,addr,Dest::W));}
    };
    let kind=if store.is_some(){AccessKind::Write}else{AccessKind::CopyRead};
    if let Ok(i)=number(index){
        if i>=u16::from(len){return err("array index out of bounds")}
        self.observe(var.binding_id,Projection::ConstantIndex(i as u8),PlaceType::U8,kind,index.span());
        access(self,i as u8);return Ok(())
    }
    self.expr(index)?;
    self.observe(var.binding_id,Projection::DynamicIndex,PlaceType::U8,kind,index.span());
    let slot=self.alloc()?;self.emit(I::Movwf(slot));
    let mut exits=Vec::new();
    for i in 0..len{
        self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Literal(L::Xorlw,i));self.emit(I::Bit(B::Btfss,d::STATUS,2));
        let miss=self.jump();access(self,i);exits.push(self.jump());self.patch(miss,self.pos())?;
    }
    self.back(self.pos())?;
    for exit in exits{self.patch(exit,self.pos())?;}
    self.next=slot;Ok(())
 }
}
