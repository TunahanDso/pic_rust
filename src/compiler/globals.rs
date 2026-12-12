//! CEP-08D1: fixed scalar static storage and lexical unsafe scopes.
//! No raw pointers or interrupt-shared globals in this candidate.
use super::*;

pub(super) const GLOBAL_SCOPE:&str="<static>";

pub(super) fn unsafe_tail(b:&syn::ExprUnsafe)->R<&Expr>{
    if !b.attrs.is_empty(){return err("unsafe expression attributes unsupported")}
    match b.block.stmts.as_slice(){
        [Stmt::Expr(e,None)]=>Ok(e),
        _=>err("unsafe value block requires a single tail expression"),
    }
}

impl Compiler{
    pub(super) fn with_unsafe<T>(&mut self,f:impl FnOnce(&mut Self)->R<T>)->R<T>{
        if self.memory.leaf&&!self.timer0_isr{return err("unsafe blocks unsupported in ISR leaf")}
        let old=self.in_unsafe;self.in_unsafe=true;
        let result=f(self);self.in_unsafe=old;result
    }
    pub(super) fn type_var(&self,n:&str)->R<Var>{
        self.scopes.iter().rev().find_map(|s|s.get(n).cloned()).or_else(||self.globals.get(n).cloned()).ok_or_else(||format!("unknown variable {n}"))
    }
    pub(super) fn is_global(&self,v:&Var)->bool{
        self.globals.values().any(|g|g.binding_id==v.binding_id)
    }
    pub(super) fn collect_static(&mut self,s:&syn::ItemStatic)->R<()>{
        if !s.attrs.is_empty()||!matches!(s.vis,syn::Visibility::Inherited){return err("expected private static")}
        let name=s.ident.to_string();
        if self.globals.contains_key(&name)||self.constants.contains_key(&name)||self.tables.contains_key(&name)||self.pointers.contains_key(&name){return err("duplicate global value")}
        let mutable=matches!(s.mutability,syn::StaticMutability::Mut(_));
        if let Type::Array(t)=&*s.ty{
            if mutable{return err("mutable static arrays unsupported")}
            let n=number(&t.len)? as usize;
            let Expr::Array(a)=&*s.expr else{return err("static byte table needs literal elements")};
            if !is_u8(&t.elem)||!(1..=64).contains(&n)||n!=a.elems.len(){return err("expected 1..64 u8 static table elements")}
            let bytes=a.elems.iter().map(|e|u8::try_from(number(e)?).map_err(|_|"static table byte out of range".into())).collect::<R<Vec<_>>>()?;
            self.tables.insert(name,bytes);return Ok(())
        }
        if self.memory!=MemoryLayout::default()&&!self.timer0_isr{return err("scalar statics require non-interrupt or Timer0 memory layout")}
        let ty=Scalar::from_type(&s.ty).ok_or("expected scalar static type")?;
        if self.timer0_isr&&mutable&&!matches!(ty,Scalar::Byte|Scalar::Wide(2)){return err("Timer0 shared mutable statics restricted to u8/u16")}
        if !matches!(&*s.expr,Expr::Lit(_)){return err("static scalar initializer must be literal")}
        let addr=self.wide_alloc(ty.width())?;
        match ty{
            Scalar::Wide(w)=>self.wide_value(&s.expr,addr,w)?,
            t=>{self.scalar_value(&s.expr,t)?;self.emit(I::Movwf(addr));}
        }
        let id=self.bindings.len();let p=s.ident.span().start();let layout=ty.layout();
        self.bindings.push(flow::BindingInfo{id,function:GLOBAL_SCOPE.into(),name:name.clone(),layout:flow::BindingLayout::from(&layout),mutable,parameter:false,line:p.line,column:p.column+1,bank_zero_address:addr,storage_begin:self.pos(),lexical_end:None});
        self.observe_raw(id,Projection::Whole,reference::place_type(ty),AccessKind::Initialize,s.ident.span());
        self.globals.insert(name,Var{addr,mutable,layout,binding_id:id});Ok(())
    }
}
