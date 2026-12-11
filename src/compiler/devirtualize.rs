//! Closed-world devirtualization of borrowed local trait objects.
//! The whole module is known; only singleton implementor sets are admitted.
use super::*;
pub(super) fn trait_name(t:&syn::TypeTraitObject)->Option<String>{
    if t.dyn_token.is_none()||t.bounds.len()!=1{return None}
    let syn::TypeParamBound::Trait(b)=t.bounds.first()? else{return None};
    if b.paren_token.is_some()||b.lifetimes.is_some()||!matches!(b.modifier,syn::TraitBoundModifier::None){return None}
    b.path.get_ident().map(ToString::to_string)
}
impl Compiler{
    pub(super) fn singleton_impl(&self,name:&str)->R<&str>{
        if !self.trait_contracts.contains_key(name){return err("unknown dyn trait")}
        let mut implementations=self.trait_impls.iter().filter(|(_,t)|t==name);
        let (record,_)=implementations.next().ok_or("dyn trait has no concrete implementation")?;
        if implementations.next().is_some(){return err("dyn trait requires unique concrete implementation")}
        Ok(record)
    }
    pub(super) fn dyn_argument(&mut self,e:&Expr,trait_name:&str,mutable:bool)->R<()>{
        let record=self.singleton_impl(trait_name)?.to_string();
        if let Expr::Path(_)=e{
            let v=self.var(&ident(e)?)?;
            let Layout::DynReference(t,m)=&v.layout else{return err("dyn argument requires explicit owner borrow or borrowed dyn parameter")};
            if t!=trait_name||mutable&&!*m{return err("dyn reborrow trait or mutability mismatch")}
            let p=place::Place{binding:v.binding_id,projection:Projection::Whole};
            self.check_loan(&p,mutable)?;
            self.observe_raw(p.binding,p.projection.clone(),PlaceType::Aggregate,if mutable{AccessKind::BorrowMut}else{AccessKind::BorrowShared},e.span());
            self.call_loans.push(reference::CallLoan{place:p,mutable});
            self.emit(I::Byte(O::Movf,v.addr,Dest::W));return Ok(())
        }
        self.record_argument(e,&record,mutable)
    }
}
