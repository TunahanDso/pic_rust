//! Narrow freestanding entry conventions; no hidden peripheral setup.
use super::*;
pub(super) fn crate_mode(ast:&syn::File)->R<bool>{
    if ast.attrs.is_empty(){return Ok(false)}
    if ast.attrs.len()==2&&["no_std","no_main"].iter().all(|n|ast.attrs.iter().any(|a|a.path().is_ident(*n)&&matches!(a.meta,syn::Meta::Path(_))&&matches!(a.style,syn::AttrStyle::Inner(_)))){
        return Ok(true)
    }
    err("expected exactly #![no_std] and #![no_main]")
}
pub(super) fn exported(f:&ItemFn)->bool{
    f.attrs.len()==1&&f.attrs[0].path().is_ident("no_mangle")&&matches!(f.attrs[0].meta,syn::Meta::Path(_))
}
pub(super) fn entry(f:&ItemFn,isr:bool)->R<Function>{
    let s=&f.sig;
    if !exported(f)||!matches!(f.vis,syn::Visibility::Public(_))||!s.inputs.is_empty()||s.unsafety.is_some()!=isr||
       !s.abi.as_ref().and_then(|a|a.name.as_ref()).is_some_and(|n|n.value()=="C"){
        return err("expected no_mangle public extern C entry signature")
    }
    if isr{
        if !matches!(s.output,ReturnType::Default){return err("ISR must return unit")}
    }else if !matches!(&s.output,ReturnType::Type(_,t) if matches!(&**t,Type::Never(_))){
        return err("freestanding main must return !")
    }else if !matches!(f.block.stmts.last(),Some(Stmt::Expr(Expr::Loop(_),_))){
        return err("freestanding main requires a final infinite loop")
    }
    let mut bare=f.clone();bare.attrs.clear();bare.vis=syn::Visibility::Inherited;bare.sig.abi=None;bare.sig.unsafety=None;bare.sig.output=ReturnType::Default;
    signature(&bare)
}
