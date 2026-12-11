//! CEP-08C1: inherent record methods using the existing reference ABI.
use super::*;

pub(super) fn method_key(record:&str,method:&str)->String{format!("{record}::{method}")}

// Preserve source spans for the parameter catalog and source CFG. The
// internal function key is separate from Rust's identifier namespace.
pub(super) fn lower_impl(item:&syn::ItemImpl)->R<Vec<(String,Function)>>{
    if !item.attrs.is_empty()||item.defaultness.is_some()||item.unsafety.is_some()||!item.generics.params.is_empty()||item.generics.where_clause.is_some(){return err("expected non-generic record impl")}
    let Type::Path(t)=&*item.self_ty else{return err("impl requires a named record type")};
    let record=t.path.get_ident().filter(|_|t.qself.is_none()).ok_or("impl requires a named record type")?.to_string();
    let mut methods=Vec::new();
    for i in &item.items{
        let syn::ImplItem::Fn(m)=i else{return err("only receiver methods supported")};
        if m.defaultness.is_some(){return err("default method unsupported")}
        let Some(FnArg::Receiver(r))=m.sig.inputs.first() else{return err("method requires &self or &mut self")};
        if !r.attrs.is_empty()||r.colon_token.is_some()||!matches!(&r.reference,Some((_,None))){return err("method requires elided &self or &mut self")}
        let mut sig=m.sig.clone();
        let pat=syn::PatIdent{attrs:vec![],by_ref:None,mutability:None,ident:syn::Ident::new("self",r.self_token.span),subpat:None};
        let ty=if r.mutability.is_some(){syn::parse_quote_spanned!(r.span()=> &mut #t)}else{syn::parse_quote_spanned!(r.span()=> &#t)};
        let first=FnArg::Typed(syn::PatType{attrs:vec![],pat:Box::new(Pat::Ident(pat)),colon_token:Default::default(),ty:Box::new(ty)});
        let mut inputs=syn::punctuated::Punctuated::new();
        inputs.push(first);
        for a in m.sig.inputs.iter().skip(1){inputs.push(a.clone());}
        sig.inputs=inputs;
        let f=ItemFn{attrs:m.attrs.clone(),vis:m.vis.clone(),sig,block:Box::new(m.block.clone())};
        methods.push((method_key(&record,&m.sig.ident.to_string()),signature(&f)?));
    }
    Ok(methods)
}
impl Compiler{
    pub(super) fn method_record(&self,m:&syn::ExprMethodCall)->Option<String>{
        let v=self.var(&ident(&m.receiver).ok()?).ok()?;
        match v.layout{Layout::Record(n,_)=>Some(n),Layout::DynReference(n,_)=>self.singleton_impl(&n).ok().map(str::to_owned),_=>None}
    }
    pub(super) fn method_signature(&self,m:&syn::ExprMethodCall)->R<(String,Function)>{
        let record=self.method_record(m).ok_or("method receiver must be a named local record owner")?;
        let receiver=self.var(&ident(&m.receiver)?)?;
        if let Layout::DynReference(t,_)=&receiver.layout{
            if !self.trait_contracts.get(t).is_some_and(|methods|methods.contains_key(&m.method.to_string())){return err("method is not a member of dyn trait")}
        }
        let key=method_key(&record,&m.method.to_string());
        let f=self.functions.get(&key).cloned().ok_or_else(||format!("unknown method {key}"))?;
        Ok((key,f))
    }
    pub(super) fn method_call(&mut self,m:&syn::ExprMethodCall,wants:Option<Scalar>,destination:Option<u8>)->R<()>{
        if !m.attrs.is_empty()||m.turbofish.is_some(){return err("method attributes or turbofish unsupported")}
        let (key,mut f)=self.method_signature(m)?;
        let Some((_,Parameter::RecordReference(_,mutable)))=f.params.first() else{return err("invalid method receiver signature")};
        // Implicit borrow is evaluated first. Reuse exactly the explicit
        // reference call loan checks and ABI, rather than copying the record.
        let receiver=&*m.receiver;
        let mutable=*mutable;
        if let Layout::DynReference(t,can_mutate)=self.var(&ident(receiver)?)?.layout{
            if mutable&&!can_mutate{return err("cannot mutate through shared dyn trait")}
            f.params[0].1=Parameter::DynReference(t,mutable);
            let mut args=vec![receiver.clone()];args.extend(m.args.iter().cloned());
            return self.call_function(key,f,&args,wants,destination)
        }
        let borrow:Expr=if mutable{syn::parse_quote_spanned!(receiver.span()=> &mut #receiver)}else{syn::parse_quote_spanned!(receiver.span()=> &#receiver)};
        let mut args=vec![borrow];args.extend(m.args.iter().cloned());
        self.call_function(key,f,&args,wants,destination)
    }
}
