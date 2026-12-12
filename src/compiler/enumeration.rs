//! CEP-08B1: nominal Copy enums with one optional u8 payload.
use super::*;
use syn::{Path,Fields,PatTupleStruct};
use std::collections::BTreeSet;
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct EnumDef{pub name:String,pub variants:Vec<(String,bool)>}
impl EnumDef{
    pub fn width(&self)->u8{if self.variants.iter().any(|(_,p)|*p){2}else{1}}
    fn variant(&self,path:&Path)->R<(u8,bool)>{
        let (name,variant)=variant_path(path).ok_or("expected Enum::Variant")?;
        if name!=self.name{return err("nominal enum type mismatch")}
        let i=self.variants.iter().position(|(n,_)|n==&variant).ok_or("unknown enum variant")?;
        Ok((i as u8,self.variants[i].1))
    }
}
pub(super) fn variant_path(p:&Path)->Option<(String,String)>{
    if p.leading_colon.is_some()||p.segments.len()!=2||p.segments.iter().any(|s|!matches!(s.arguments,syn::PathArguments::None)){return None}
    Some((p.segments[0].ident.to_string(),p.segments[1].ident.to_string()))
}
pub(super) fn declaration(e:&syn::ItemEnum)->R<EnumDef>{
    if !matches!(e.vis,syn::Visibility::Inherited)||!e.generics.params.is_empty()||e.generics.where_clause.is_some()||e.attrs.len()!=1||!e.attrs[0].path().is_ident("derive"){return err("enum requires private non-generic #[derive(Copy, Clone)]")}
    let derives=e.attrs[0].parse_args_with(syn::punctuated::Punctuated::<syn::Ident,syn::Token![,]>::parse_terminated).map_err(|e|e.to_string())?;
    if derives.len()!=2||!derives.iter().any(|d|d=="Copy")||!derives.iter().any(|d|d=="Clone"){return err("only Copy, Clone enum derives supported")}
    if e.variants.is_empty()||e.variants.len()>255{return err("enum requires 1..255 variants")}
    let mut variants=Vec::new();
    for v in &e.variants{
        if !v.attrs.is_empty()||v.discriminant.is_some(){return err("explicit enum discriminants or attributes unsupported")}
        let payload=match &v.fields{
            Fields::Unit=>false,
            Fields::Unnamed(f) if f.unnamed.len()==1&&is_u8(&f.unnamed[0].ty)&&f.unnamed[0].attrs.is_empty()&&matches!(f.unnamed[0].vis,syn::Visibility::Inherited)=>true,
            _=>return err("enum supports unit or single u8 tuple payload"),
        };
        let name=v.ident.to_string();
        if variants.iter().any(|(n,_)|n==&name){return err("duplicate enum variant")}
        variants.push((name,payload));
    }
    Ok(EnumDef{name:e.ident.to_string(),variants})
}
#[derive(Clone)]
pub(super) struct Pattern{pub tags:Vec<u8>,pub binding:Option<syn::Ident>}
fn tuple_pattern(def:&EnumDef,p:&PatTupleStruct)->R<Pattern>{
    if p.qself.is_some()||!p.attrs.is_empty()||p.elems.len()!=1{return err("expected single enum payload pattern")}
    let (tag,payload)=def.variant(&p.path)?;
    if !payload{return err("unit variant has no payload")}
    let binding=match &p.elems[0]{
        Pat::Wild(w) if w.attrs.is_empty()=>None,
        Pat::Ident(p) if p.attrs.is_empty()&&p.by_ref.is_none()&&p.mutability.is_none()&&p.subpat.is_none()=>Some(p.ident.clone()),
        _=>return err("payload pattern requires immutable identifier or _"),
    };
    Ok(Pattern{tags:vec![tag],binding})
}
fn pattern(def:&EnumDef,p:&Pat)->R<Pattern>{
    match p{
        Pat::Wild(w) if w.attrs.is_empty()=>Ok(Pattern{tags:(0..def.variants.len() as u8).collect(),binding:None}),
        Pat::Path(p) if p.qself.is_none()&&p.attrs.is_empty()=>{
            let (tag,payload)=def.variant(&p.path)?;
            if payload{return err("tuple variant requires payload pattern")}
            Ok(Pattern{tags:vec![tag],binding:None})
        }
        Pat::TupleStruct(p)=>tuple_pattern(def,p),
        Pat::Or(o) if o.attrs.is_empty()=>{
            let mut result:Option<Pattern>=None;
            for p in &o.cases{
                let next=pattern(def,p)?;
                if let Some(prev)=&mut result{
                    if prev.binding.as_ref().map(|i|i.to_string())!=next.binding.as_ref().map(|i|i.to_string()){return err("or-pattern bindings must agree")}
                    prev.tags.extend(next.tags);
                }else{result=Some(next);}
            }
            let mut result=result.ok_or("empty or-pattern")?;result.tags.sort_unstable();result.tags.dedup();Ok(result)
        }
        _=>err("unsupported enum pattern"),
    }
}
#[derive(Clone,Copy)]
pub(super) enum MatchResult<'a>{Unit,Byte,Enum(&'a EnumDef,u8)}
impl Compiler{
    pub(super) fn enum_hint(&self,e:&Expr)->Option<EnumDef>{
        let path=match e{Expr::Field(f)=>return match self.record_field(f).ok()?.3{FieldType::Enum(def)=>Some(def),_=>None},Expr::Path(p)=>&p.path,Expr::Call(c)=>if let Expr::Path(p)=&*c.func{&p.path}else{return None},Expr::Paren(p)=>return self.enum_hint(&p.expr),_=>return None};
        let (name,_)=variant_path(path)?;
        self.enums.get(&name).cloned()
    }
    pub(super) fn enum_value(&mut self,e:&Expr,def:&EnumDef,to:u8)->R<()>{
        match e{
            Expr::Paren(p)=>self.enum_value(&p.expr,def,to),
            Expr::Match(m)=>self.enum_match(m,MatchResult::Enum(def,to)),
            Expr::Field(f)=>{
                let (v,offset,index,ty)=self.record_field(f)?;
                if ty!=FieldType::Enum(def.clone()){return err("nominal enum field type mismatch")}
                self.observe(v.binding_id,Projection::Field(index),PlaceType::Aggregate,AccessKind::CopyRead,e.span());
                self.record_load(&v,offset,to,def.width());Ok(())
            }
            Expr::Path(p) if p.qself.is_none()&&p.attrs.is_empty()=>{
                if let Some(name)=p.path.get_ident(){
                    let v=self.var(&name.to_string())?;
                    if v.layout!=Layout::Enum(def.clone()){return err("nominal enum type mismatch")}
                    self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,e.span());
                    for i in 0..def.width(){self.emit(I::Byte(O::Movf,v.addr+i,Dest::W));self.emit(I::Movwf(to+i));}
                }else{
                    let (tag,payload)=def.variant(&p.path)?;
                    if payload{return err("enum variant requires payload")}
                    self.byte(tag as u16)?;self.emit(I::Movwf(to));
                    if def.width()==2{self.emit(I::Clrf(to+1));}
                }Ok(())
            }
            Expr::Call(c) if c.attrs.is_empty()&&c.args.len()==1=>{
                let Expr::Path(p)=&*c.func else{return err("expected enum constructor")};
                if p.qself.is_some()||!p.attrs.is_empty(){return err("invalid enum constructor path")}
                let (tag,payload)=def.variant(&p.path)?;
                if !payload{return err("unit variant cannot take a payload")}
                self.expr(&c.args[0])?;self.emit(I::Movwf(to+1));
                self.byte(tag as u16)?;self.emit(I::Movwf(to));Ok(())
            }
            _=>err("unsupported enum value"),
        }
    }
    pub(super) fn enum_match(&mut self,m:&syn::ExprMatch,result:MatchResult<'_>)->R<()>{
        if self.memory.leaf||!m.attrs.is_empty(){return err("match unsupported in ISR leaf or with attributes")}
        let def=if let Some(d)=self.enum_hint(&m.expr){d}else{
            let v=self.var(&ident(&m.expr)?)?;
            let Layout::Enum(def)=v.layout else{return err("match requires a Copy enum")};def
        };
        let mut covered=BTreeSet::new();let mut patterns=Vec::new();
        for a in &m.arms{
            if !a.attrs.is_empty(){return err("match arm attributes unsupported")}
            let p=pattern(&def,&a.pat)?;
            if a.guard.is_none(){covered.extend(p.tags.iter().copied());}
            patterns.push(p);
        }
        if covered.len()!=def.variants.len(){return err("non-exhaustive enum match: unguarded coverage required")}
        // Snapshot once: a guard or arm can modify the original enum.
        let saved=self.next;let snapshot=self.next;
        for _ in 0..def.width(){self.alloc()?;}
        self.enum_value(&m.expr,&def,snapshot)?;
        let mut exits=Vec::new();
        for (a,p) in m.arms.iter().zip(patterns){
            let mut hits=Vec::new();
            for tag in p.tags{
                self.emit(I::Byte(O::Movf,snapshot,Dest::W));self.emit(I::Literal(L::Xorlw,tag));
                self.emit(I::Bit(B::Btfsc,d::STATUS,2));hits.push(self.jump());
            }
            let miss=self.jump();for hit in hits{self.patch(hit,self.pos())?;}
            self.enter();
            if let Some(name)=p.binding{
                let addr=self.alloc()?;
                self.emit(I::Byte(O::Movf,snapshot+1,Dest::W));self.emit(I::Movwf(addr));
                self.bind(name.to_string(),addr,false,Layout::Byte,false,name.span());
            }
            let guard=if let Some((_,g))=&a.guard{Some(self.condition(g)?)}else{None};
            let lower=|c:&mut Self|match &result{
                MatchResult::Unit=>c.statement_expr(&a.body),
                MatchResult::Byte=>c.expr(&a.body),
                MatchResult::Enum(d,to)=>c.enum_value(&a.body,d,*to),
            };
            if let Some((_,g))=&a.guard{self.with_guard(g,true,lower)?;}else{lower(self)?;}
            self.leave();exits.push(self.jump());
            self.patch(miss,self.pos())?;if let Some(g)=guard{self.patch(g,self.pos())?;}
        }
        // Defensive invalid-tag trap; all valid tags have an unguarded arm.
        self.back(self.pos())?;
        for exit in exits{self.patch(exit,self.pos())?;}
        self.next=saved;Ok(())
    }
}
