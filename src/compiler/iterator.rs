//! Fused fixed-array iterator reduction: iter().map(|&x| x as u32).sum().
use super::*;

pub(super) fn reduction_parts(m:&syn::ExprMethodCall)->R<&Expr>{
    if m.method!="sum"||!m.args.is_empty()||!m.attrs.is_empty()||m.turbofish.is_some(){return err("expected .sum() with u32 result context")}
    let Expr::MethodCall(map)=&*m.receiver else{return err("sum requires map")};
    if map.method!="map"||map.args.len()!=1||map.turbofish.is_some()||!map.attrs.is_empty(){return err("expected one map closure")}
    let Expr::Closure(c)=&map.args[0] else{return err("map requires reference destructuring closure")};
    if !c.attrs.is_empty()||c.lifetimes.is_some()||c.constness.is_some()||c.movability.is_some()||c.asyncness.is_some()||c.capture.is_some()||c.inputs.len()!=1||!matches!(c.output,ReturnType::Default){return err("unsupported reduction closure qualifiers")}
    let Pat::Reference(r)=&c.inputs[0] else{return err("map closure requires |&x|")};
    let Pat::Ident(p)=&*r.pat else{return err("map closure requires simple binding")};
    if r.mutability.is_some()||!r.attrs.is_empty()||p.by_ref.is_some()||p.mutability.is_some()||p.subpat.is_some()||!p.attrs.is_empty(){return err("unsupported map binding")}
    let Expr::Cast(cast)=&*c.body else{return err("map closure must widen its element to u32")};
    if !cast.attrs.is_empty()||wide::width_of_type(&cast.ty)!=Some(4)||ident(&cast.expr)?!=p.ident.to_string(){return err("map closure must cast the same element to u32")}
    let Expr::MethodCall(iter)=&*map.receiver else{return err("map requires iter")};
    if iter.method!="iter"||!iter.args.is_empty()||iter.turbofish.is_some()||!iter.attrs.is_empty(){return err("expected fixed-array iter()")}
    Ok(&iter.receiver)
}

impl Compiler{
    pub(super) fn iterator_sum(&mut self,m:&syn::ExprMethodCall,to:u8,w:u8)->R<()>{
        if w!=4||self.memory.leaf{return err("iterator sum requires foreground u32 result")}
        let array=reduction_parts(m)?;
        let (v,offset,n,ty,projection)=if let Expr::Field(f)=array{
            let (v,offset,ordinal,n,ty)=self.record_array(f)?;
            (v,offset,n,ty,Projection::Field(ordinal))
        }else{
            let v=self.var(&ident(array)?)?;
            let (n,ty)=match v.layout{Layout::Array(n)=>(n,Scalar::Byte),Layout::WideArray(n,w)=>(n,Scalar::Wide(w)),_=>return err("iter requires fixed integer array")};
            (v,0,n,ty,Projection::Whole)
        };
        // The maximum sum is <= 64 * 65535 < u32::MAX. No overflow
        // check is needed, since the element type and length prove safety.
        if !matches!(ty,Scalar::Byte|Scalar::Wide(2)|Scalar::Wide(wide::USIZE)){return err("reduction supports u8/u16/usize elements only")}
        self.observe(v.binding_id,projection,PlaceType::Aggregate,AccessKind::CopyRead,array.span());
        let saved=self.next;
        let element=self.wide_alloc(4)?;
        for i in 0..4{self.emit(I::Clrf(to+i));}
        for i in 0..n{
            self.record_load(&v,offset+i*ty.width(),element,ty.width());
            for j in ty.width()..4{self.emit(I::Clrf(element+j));}
            self.wide_arithmetic(to,element,to,4,true)?;
        }
        self.next=saved;Ok(())
    }
}
