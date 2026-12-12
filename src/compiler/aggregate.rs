use super::*;

#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) enum FieldType{Scalar(Scalar),Enum(enumeration::EnumDef),Array(u8,Scalar)}
impl FieldType{
    pub(super) fn width(&self)->u8{match self{Self::Scalar(t)=>t.width(),Self::Enum(e)=>e.width(),Self::Array(n,t)=>n*t.width()}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) enum Layout { Byte, Bool, Wide(u8), Array(u8), WideArray(u8,u8), Record(String,Vec<(String,FieldType)>), Reference(reference::Loan), ReferenceParam(Scalar,bool), RecordReference(String,bool), Enum(enumeration::EnumDef), SliceU16, DynReference(String,bool) }
impl Layout{
 pub(super) fn width(&self)->u8{match self{Self::SliceU16=>2,Self::Enum(e)=>e.width(),Self::Reference(_)=>0,Self::ReferenceParam(_,_)|Self::RecordReference(_,_)|Self::DynReference(_,_)=>1,Self::Byte|Self::Bool=>1,Self::Wide(w)=>wide::bytes(*w),Self::Array(n)=>*n,Self::WideArray(n,w)=>n*wide::bytes(*w),Self::Record(_,fields)=>fields.iter().map(|(_,t)|t.width()).sum()}}
}
impl Compiler{
 pub(super) fn local_layout(&self,ty:&Type)->R<Layout>{
    if is_u8(ty){return Ok(Layout::Byte)}
    if let Some(w)=wide::width_of_type(ty){return Ok(Layout::Wide(w))}
    if matches!(ty, Type::Path(p) if p.qself.is_none() && p.path.is_ident("bool")){return Ok(Layout::Bool)}
    if let Type::Array(a)=ty{
        let len=number(&a.len)?;
        if is_u8(&a.elem)&&(1..=64).contains(&len){return Ok(Layout::Array(len as u8))}
        if let Some(w)=wide::width_of_type(&a.elem){if len>=1&&len<=64/u16::from(wide::bytes(w)){return Ok(Layout::WideArray(len as u8,w))}}
    }
    if let Type::Path(t)=ty{
        if let Some(name)=t.path.get_ident(){if let Some(def)=self.enums.get(&name.to_string()){return Ok(Layout::Enum(def.clone()))}if let Some(fields)=self.records.get(&name.to_string()){return Ok(Layout::Record(name.to_string(),fields.clone()))}}
    }
    err("expected u8, bool, [u8; 1..64], or a named byte record")
 }
 pub(super) fn init_aggregate(&mut self,layout:&Layout,expr:&Expr)->R<u8>{
    let base=self.next;
    for _ in 0..layout.width(){self.alloc()?;}
    if let Layout::Enum(def)=layout{self.enum_value(expr,def,base)?;return Ok(base)}
    match (layout,expr){
        (Layout::Array(len),Expr::Array(a)) if a.elems.len()==*len as usize=>{
            for (i,e) in a.elems.iter().enumerate(){self.expr(e)?;self.emit(I::Movwf(base+i as u8));}
        }
        (Layout::Array(len),Expr::Repeat(a)) if number(&a.len)?==*len as u16=>{
            self.expr(&a.expr)?;for i in 0..*len{self.emit(I::Movwf(base+i));}
        }
        (Layout::WideArray(len,w),Expr::Array(a)) if a.elems.len()==*len as usize=>{
            for (i,e) in a.elems.iter().enumerate(){self.wide_value(e,base+i as u8 * wide::bytes(*w),*w)?;}
        }
        (Layout::WideArray(len,w),Expr::Repeat(a)) if number(&a.len)?==*len as u16=>{
            self.wide_value(&a.expr,base,*w)?;
            for i in 1..*len{self.wide_copy(base,base+i * wide::bytes(*w),*w);}
        }
        (Layout::Record(name,fields),Expr::Path(_)) if fields.is_empty()&&self.unit_records.contains(name)&&ident(expr)?==*name=>{},
        (Layout::Record(name,fields),Expr::Struct(s))=>{
            if fields.is_empty(){return err("unit record requires unit constructor")}
            if !s.path.is_ident(name.as_str())||s.rest.is_some()||fields.len()!=s.fields.len(){return err("record initializer must match declared type and fields")}
            let mut used=std::collections::BTreeSet::new();
            for field in &s.fields{
                let syn::Member::Named(name)=&field.member else{return err("expected named field")};
                let i=fields.iter().position(|(n,_)|*n==name.to_string()).ok_or("unknown field")?;
                if !used.insert(i){return err("duplicate field")}
                let offset:u8=fields[..i].iter().map(|(_,t)|t.width()).sum();
                match &fields[i].1{
                    FieldType::Scalar(Scalar::Wide(w))=>self.wide_value(&field.expr,base+offset,*w)?,
                    FieldType::Scalar(ty)=>{self.scalar_value(&field.expr,*ty)?;self.emit(I::Movwf(base+offset));}
                    FieldType::Enum(def)=>self.enum_value(&field.expr,def,base+offset)?,
                    FieldType::Array(n,t)=>self.init_record_array(&field.expr,base+offset,*n,*t)?,
                }
            }
        }
        (Layout::Array(_)|Layout::WideArray(_,_)|Layout::Record(_, _),Expr::Path(_))=>{
            let source=self.var(&ident(expr)?)?;
            if &source.layout!=layout{return err("aggregate initializer type mismatch")}
            let kind=if matches!(layout,Layout::Record(_, _)){self.has_record_moves=true;AccessKind::Move}else{AccessKind::CopyRead};
            self.observe(source.binding_id,Projection::Whole,PlaceType::Aggregate,kind,expr.span());
            for offset in 0..layout.width(){
                self.emit(I::Byte(O::Movf,source.addr+offset,Dest::W));
                self.emit(I::Movwf(base+offset));
            }
        }
        _=>return err("aggregate initializer does not match declaration"),
    }
    Ok(base)
 }
 fn init_record_array(&mut self,e:&Expr,base:u8,n:u8,t:Scalar)->R<()>{
    let width=t.width();
    let store=|c:&mut Compiler,e:&Expr,to:u8|->R<()>{
        match t{Scalar::Wide(w)=>c.wide_value(e,to,w),Scalar::Byte=>{c.expr(e)?;c.emit(I::Movwf(to));Ok(())},_=>err("unsupported record array element")}
    };
    match e{
        Expr::Array(a) if a.elems.len()==n as usize=>{
            for (i,e) in a.elems.iter().enumerate(){store(self,e,base+i as u8*width)?;}
        }
        Expr::Repeat(a) if number(&a.len)?==n as u16=>{
            store(self,&a.expr,base)?;
            for i in 1..n{for j in 0..width{
                self.emit(I::Byte(O::Movf,base+j,Dest::W));self.emit(I::Movwf(base+i*width+j));
            }}
        }
        Expr::Path(_)=>{
            let v=self.var(&ident(e)?)?;
            let expected=match t{Scalar::Byte=>Layout::Array(n),Scalar::Wide(w)=>Layout::WideArray(n,w),_=>return err("unsupported array element")};
            if v.layout!=expected{return err("record array initializer type mismatch")}
            self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,e.span());
            for i in 0..n*width{self.emit(I::Byte(O::Movf,v.addr+i,Dest::W));self.emit(I::Movwf(base+i));}
        }
        _=>return err("record array initializer requires matching literal, repeat or local Copy array"),
    }
    Ok(())
 }
 pub(super) fn record_array(&self,e:&syn::ExprField)->R<(Var,u8,u8,u8,Scalar)>{
    let (v,offset,ordinal,t)=self.record_field(e)?;
    let FieldType::Array(n,t)=t else{return err("expected record array field")};
    Ok((v,offset,ordinal,n,t))
 }
 // Each element access is conservatively a read/write of the entire array
 // field for the existing one-level place model. Evaluate the index once.
 pub(super) fn record_array_access(&mut self,f:&syn::ExprField,index:&Expr,t:Scalar,buffer:Option<u8>,store:bool)->R<()>{
    if self.memory.leaf{return err("ISR leaf cannot index record arrays")}
    let (v,offset,ordinal,n,actual)=self.record_array(f)?;
    if t!=actual||store&&buffer.is_none()||store&&!self.record_writable(&v){return err("record array element type or mutability mismatch")}
    self.observe(v.binding_id,Projection::Field(ordinal),PlaceType::Aggregate,if store{AccessKind::Write}else{AccessKind::CopyRead},f.span());
    let access=|c:&mut Compiler,i:u8|{
        let at=offset+i*t.width();
        if let Some(buf)=buffer{
            if store{c.record_store(&v,at,buf,t.width())}else{c.record_load(&v,at,buf,t.width())}
        }else{c.record_read_byte(&v,at)}
    };
    if let Ok(i)=wide::index_literal(index){
        if i>=u16::from(n){return err("record array index out of bounds")}
        access(self,i as u8);return Ok(())
    }
    self.index_byte(index)?;let slot=self.alloc()?;self.emit(I::Movwf(slot));
    let mut exits=Vec::new();
    for i in 0..n{
        self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Literal(L::Xorlw,i));self.emit(I::Bit(B::Btfss,d::STATUS,2));
        let miss=self.jump();access(self,i);exits.push(self.jump());self.patch(miss,self.pos())?;
    }
    self.back(self.pos())?;
    for p in exits{self.patch(p,self.pos())?;}
    self.next=slot;Ok(())
 }
 pub(super) fn record_field(&self,e:&syn::ExprField)->R<(Var,u8,u8,FieldType)>{
    let v=self.var(&ident(&e.base)?)?;
    let syn::Member::Named(name)=&e.member else{return err("expected named record field")};
    let fields=match &v.layout{
        Layout::Record(_,fields)=>fields,
        Layout::RecordReference(n,_)=>self.records.get(n).ok_or("unknown record reference type")?,
        _=>return err("expected named record field"),
    };
    let index=fields.iter().position(|(n,_)|*n==name.to_string()).ok_or("unknown field")?;
    let offset=fields[..index].iter().map(|(_,t)|t.width()).sum();let ty=fields[index].1.clone();
    Ok((v,offset,index as u8,ty))
 }
 pub(super) fn field(&self,e:&syn::ExprField)->R<(Var,u8,u8,Scalar)>{
    let (v,offset,index,ty)=self.record_field(e)?;
    let FieldType::Scalar(ty)=ty else{return err("expected scalar record field")};
    Ok((v,offset,index,ty))
 }
 // A record reference parameter contains a bank-zero address, not the record.
 pub(super) fn record_writable(&self,v:&Var)->bool{
    match &v.layout{Layout::RecordReference(_,m)=>*m,_=>v.mutable}
 }
 pub(super) fn record_read_byte(&mut self,v:&Var,offset:u8){
    if matches!(&v.layout,Layout::RecordReference(_, _)){
        self.select_indirect(v.addr,offset);self.emit(I::Byte(O::Movf,0,Dest::W));
    }else{self.emit(I::Byte(O::Movf,v.addr+offset,Dest::W));}
 }
 pub(super) fn record_load(&mut self,v:&Var,offset:u8,to:u8,bytes:u8){
    if matches!(&v.layout,Layout::RecordReference(_, _)){self.indirect_load(v.addr,offset,to,bytes);}
    else{for i in 0..bytes{self.record_read_byte(v,offset+i);self.emit(I::Movwf(to+i));}}
 }
 pub(super) fn record_store(&mut self,v:&Var,offset:u8,from:u8,bytes:u8){
    if matches!(&v.layout,Layout::RecordReference(_, _)){self.indirect_store(v.addr,offset,from,bytes);}
    else{for i in 0..bytes{self.emit(I::Byte(O::Movf,from+i,Dest::W));self.emit(I::Movwf(v.addr+offset+i));}}
 }
 pub(super) fn record_store_w(&mut self,v:&Var,offset:u8)->R<()>{
    if matches!(&v.layout,Layout::RecordReference(_, _)){
        let saved=self.next;let temp=self.alloc()?;self.emit(I::Movwf(temp));
        self.record_store(v,offset,temp,1);self.next=saved;
    }else{self.emit(I::Movwf(v.addr+offset));}
    Ok(())
 }
 pub(super) fn wide_array_access(&mut self,var:Var,index:&Expr,buffer:u8,store:bool)->R<()>{
    let Layout::WideArray(len,w)=var.layout else{return err("expected wide array")};
    let kind=if store{AccessKind::Write}else{AccessKind::CopyRead};
    let access=|c:&mut Compiler,i:u8|{
        let addr=var.addr+i*wide::bytes(w);
        if store{c.wide_copy(buffer,addr,w)}else{c.wide_copy(addr,buffer,w)}
    };
    if let Ok(i)=wide::index_literal(index){
        if i>=u16::from(len){return err("array index out of bounds")}
        self.observe(var.binding_id,Projection::ConstantIndex(i as u8),wide::wide_place(w),kind,index.span());
        access(self,i as u8);return Ok(())
    }
    self.index_byte(index)?;let slot=self.alloc()?;self.emit(I::Movwf(slot));
    self.observe(var.binding_id,Projection::DynamicIndex,wide::wide_place(w),kind,index.span());
    let mut exits=Vec::new();
    for i in 0..len{
        self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Literal(L::Xorlw,i));self.emit(I::Bit(B::Btfss,d::STATUS,2));
        let miss=self.jump();access(self,i);exits.push(self.jump());self.patch(miss,self.pos())?;
    }
    self.back(self.pos())?;
    for exit in exits{self.patch(exit,self.pos())?;}
    self.next=slot;Ok(())
 }
 pub(super) fn array_access(&mut self,var:Var,index:&Expr,store:Option<u8>)->R<()>{
    let Layout::Array(len)=var.layout else{return err("expected byte array")};
    let access=|c:&mut Compiler,i:u8|{
        let addr=var.addr+i;
        if let Some(value)=store{c.emit(I::Byte(O::Movf,value,Dest::W));c.emit(I::Movwf(addr));}
        else{c.emit(I::Byte(O::Movf,addr,Dest::W));}
    };
    let kind=if store.is_some(){AccessKind::Write}else{AccessKind::CopyRead};
    if let Ok(i)=wide::index_literal(index){
        if i>=u16::from(len){return err("array index out of bounds")}
        self.observe(var.binding_id,Projection::ConstantIndex(i as u8),PlaceType::U8,kind,index.span());
        access(self,i as u8);return Ok(())
    }
    self.index_byte(index)?;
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
