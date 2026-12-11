//! Restricted local traits with scalar method contracts. No trait objects yet.
use super::*;
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Contract{
    mutable:bool,
    args:Vec<Scalar>,
    returns:Option<Scalar>,
}
pub(super) type Traits=BTreeMap<String,BTreeMap<String,Contract>>;

fn contract(s:&syn::Signature)->R<Contract>{
    if s.constness.is_some()||s.asyncness.is_some()||s.unsafety.is_some()||s.abi.is_some()||s.variadic.is_some()||!s.generics.params.is_empty()||s.generics.where_clause.is_some()||s.inputs.len()>3{return err("unsupported trait method signature")}
    let Some(FnArg::Receiver(r))=s.inputs.first()else{return err("trait method requires receiver")};
    if !r.attrs.is_empty()||r.colon_token.is_some()||!matches!(&r.reference,Some((_,None))){return err("trait method requires elided &self or &mut self")}
    let mut args=Vec::new();
    let mut names=std::collections::BTreeSet::new();
    for a in s.inputs.iter().skip(1){
        let FnArg::Typed(t)=a else{return err("expected scalar trait argument")};
        let Pat::Ident(p)=&*t.pat else{return err("expected named trait argument")};
        if !t.attrs.is_empty()||!p.attrs.is_empty()||p.by_ref.is_some()||p.mutability.is_some()||p.subpat.is_some()||p.ident=="self"||!names.insert(p.ident.to_string()){return err("invalid trait argument")}
        args.push(Scalar::from_type(&t.ty).ok_or("trait arguments must be scalars")?);
    }
    let returns=match &s.output{ReturnType::Default=>None,ReturnType::Type(_,t)=>Some(Scalar::from_type(t).ok_or("trait result must be scalar or unit")?)};
    Ok(Contract{mutable:r.mutability.is_some(),args,returns})
}
pub(super) fn collect(ast:&syn::File)->R<Traits>{
    let mut traits=Traits::new();
    for i in &ast.items{
        let Item::Trait(t)=i else{continue};
        if !t.attrs.is_empty()||!matches!(t.vis,syn::Visibility::Inherited)||t.unsafety.is_some()||t.auto_token.is_some()||t.restriction.is_some()||!t.generics.params.is_empty()||t.generics.where_clause.is_some()||!t.supertraits.is_empty(){return err("expected private non-generic trait without supertraits")}
        let mut methods=BTreeMap::new();
        for item in &t.items{
            let syn::TraitItem::Fn(f)=item else{return err("only required scalar trait methods supported")};
            if !f.attrs.is_empty()||f.default.is_some(){return err("default or attributed trait methods unsupported")}
            if methods.insert(f.sig.ident.to_string(),contract(&f.sig)?).is_some(){return err("duplicate trait method")}
        }
        if methods.is_empty(){return err("empty trait unsupported")}
        if traits.insert(t.ident.to_string(),methods).is_some(){return err("duplicate trait")}
    }
    Ok(traits)
}
pub(super) fn validate(item:&syn::ItemImpl,traits:&Traits)->R<()>{
    let Some((neg,path,_))=&item.trait_ else{return Ok(())};
    if neg.is_some(){return err("negative trait impl unsupported")}
    let name=path.get_ident().ok_or("expected local named trait")?.to_string();
    let expected=traits.get(&name).ok_or("unknown local trait")?;
    let mut seen=std::collections::BTreeSet::new();
    for i in &item.items{
        let syn::ImplItem::Fn(m)=i else{return err("only required trait methods supported")};
        let n=m.sig.ident.to_string();
        if !seen.insert(n.clone())||expected.get(&n)!=Some(&contract(&m.sig)?){return err("trait implementation method signature mismatch")}
    }
    if seen.len()!=expected.len(){return err("missing required trait method")}
    Ok(())
}
