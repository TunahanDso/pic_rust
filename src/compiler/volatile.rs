//! CEP-08D2A: restricted nonescaping volatile pointer expressions.
//! Literal F887 SFR addresses and direct scalar-static address casts only.
use super::*;
use syn::{TypePtr,UseTree};

#[derive(Clone,Copy,Debug)]
pub(super) struct Pointer{pub address:u16,pub ty:Scalar,pub mutable:bool,pub binding:Option<usize>}

fn pointer_type(t:&TypePtr)->R<(Scalar,bool)>{
    let ty=Scalar::from_type(&t.elem).ok_or("volatile pointer requires supported integer pointee")?;
    if ty==Scalar::Bool{return err("bool raw pointer unsupported")}
    Ok((ty,t.mutability.is_some()))
}
fn mmio_allowed(device:d::Device,address:u16)->bool{
    device.id=="pic16f887"&&(matches!(address,3|11)||d::REGISTER_NAMES.iter().any(|n|device.register(n)==Some(address)))
}
pub(super) fn qualified_name(e:&Expr)->Option<String>{
    let Expr::Path(p)=e else{return None};
    if p.qself.is_some()||!p.attrs.is_empty()||p.path.leading_colon.is_some()||p.path.segments.len()!=3||p.path.segments.iter().any(|s|!matches!(s.arguments,syn::PathArguments::None)){return None}
    let mut s=p.path.segments.iter();if s.next()?.ident!="core"||s.next()?.ident!="ptr"{return None}
    let n=s.next()?.ident.to_string();intrinsic_name(&n).then_some(n)
}
pub(super) fn call_name(e:&Expr)->R<String>{qualified_name(e).map_or_else(||ident(e),Ok)}
pub(super) fn intrinsic_name(n:&str)->bool{matches!(n,"read_volatile"|"write_volatile")}
impl Compiler{
    pub(super) fn collect_ptr_import(&mut self,u:&syn::ItemUse)->R<()>{
        if !u.attrs.is_empty()||!matches!(u.vis,syn::Visibility::Inherited)||u.leading_colon.is_some(){return err("expected private core::ptr import")}
        let UseTree::Path(a)=&u.tree else{return err("only core::ptr volatile imports supported")};
        let UseTree::Path(b)=&*a.tree else{return err("only core::ptr volatile imports supported")};
        if a.ident!="core"||b.ident!="ptr"{return err("only core::ptr volatile imports supported")}
        let names:Vec<&UseTree>=match &*b.tree{UseTree::Group(g)=>g.items.iter().collect(),x=>vec![x]};
        if names.is_empty(){return err("empty volatile import")}
        for n in names{
            let UseTree::Name(n)=n else{return err("volatile import aliases or glob unsupported")};
            let name=n.ident.to_string();
            if !intrinsic_name(&name)||!self.volatile_imports.insert(name){return err("unsupported or duplicate volatile import")}
        }
        Ok(())
    }
    pub(super) fn collect_mmio_const(&mut self,k:&syn::ItemConst,t:&TypePtr)->R<()>{
        let (ty,mutable)=pointer_type(t)?;
        let Expr::Cast(c)=&*k.expr else{return err("pointer constant requires numeric SFR cast")};
        number(&c.expr)?;
        let p=self.pointer(&k.expr)?;
        if p.binding.is_some()||p.ty!=ty||p.mutable!=mutable{return err("pointer constant requires exact numeric SFR cast")}
        self.pointers.insert(k.ident.to_string(),p);Ok(())
    }
    pub(super) fn pointer(&self,e:&Expr)->R<Pointer>{
        match e{
            Expr::Paren(p)=>self.pointer(&p.expr),
            Expr::Path(_)=>{
                let n=ident(e)?;
                if self.scopes.iter().any(|s|s.contains_key(&n)){return err("local pointer values unsupported")}
                self.pointers.get(&n).copied().ok_or_else(||"expected declared MMIO pointer constant".into())
            }
            Expr::Cast(c)=>{
                let Type::Ptr(t)=&*c.ty else{return err("expected raw pointer cast")};
                let (ty,mutable)=pointer_type(t)?;
                if let Expr::Reference(r)=&*c.expr{
                    if !r.attrs.is_empty()||r.mutability.is_some()!=mutable{return err("static address cast mutability mismatch")}
                    let v=self.type_var(&ident(&r.expr)?)?;
                    if !self.is_global(&v)||v.layout!=ty.layout()||mutable&&!v.mutable{return err("volatile address requires matching scalar static")}
                    return Ok(Pointer{address:v.addr as u16,ty,mutable,binding:Some(v.binding_id)})
                }
                let address=number(&c.expr)?;
                if ty!=Scalar::Byte||!mmio_allowed(self.device,address){return err("numeric volatile address must be a supported F887 byte SFR")}
                Ok(Pointer{address,ty,mutable,binding:None})
            }
            _=>err("unsupported volatile pointer expression"),
        }
    }
    pub(super) fn volatile_type(&self,c:&syn::ExprCall)->R<Scalar>{
        if c.args.len()!=1||!c.attrs.is_empty(){return err("read_volatile expects one pointer")}
        Ok(self.pointer(&c.args[0])?.ty)
    }
    fn check_volatile(&self,c:&syn::ExprCall,name:&str,count:usize)->R<()>{
        if !self.in_unsafe||self.memory!=MemoryLayout::default()&&!(self.freestanding&&self.timer0_isr){return err("volatile access requires unsafe supported firmware mode")}
        if !(self.volatile_imports.contains(name)||qualified_name(&c.func).as_deref()==Some(name))||c.args.len()!=count||!c.attrs.is_empty(){return err("volatile call requires matching core::ptr import and arguments")}
        Ok(())
    }
    pub(super) fn is_intcon_snapshot(&self,e:&Expr)->bool{
        if let Expr::Call(c)=e{
            return ident(&c.func).ok().as_deref()==Some("read_volatile")&&c.args.len()==1&&self.pointer(&c.args[0]).is_ok_and(|p|p.binding.is_none()&&p.address==11)
        }
        false
    }
    fn valid_intcon_ack(&self,e:&Expr)->bool{
        let Expr::Binary(b)=e else{return false};
        if !matches!(b.op,BinOp::BitAnd(_)){return false}
        let Ok(name)=ident(&b.left)else{return false};
        let Ok(v)=self.var(&name)else{return false};
        let Expr::Unary(u)=&*b.right else{return false};
        self.irq_snapshots.contains(&v.binding_id)&&matches!(u.op,syn::UnOp::Not(_))&&number(&u.expr)==Ok(4)
    }
    pub(super) fn volatile_read(&mut self,c:&syn::ExprCall,expected:Scalar,to:Option<u8>)->R<()>{
        self.check_volatile(c,"read_volatile",1)?;
        let p=self.pointer(&c.args[0])?;
        if p.ty!=expected{return err("volatile pointee type mismatch")}
        if self.memory.leaf&&(p.binding.is_some()||p.address!=11){return err("freestanding ISR volatile read permits INTCON only")}
        // In freestanding mode the explicit unsafe read remains non-atomic.
        // No implicit interrupt masking is inserted.
        if let Some(id)=p.binding{
            self.observe_raw(id,Projection::Whole,reference::place_type(p.ty),AccessKind::CopyRead,c.span());
        }
        if let Some(to)=to{
            if p.binding.is_none(){return err("wide volatile reads require scalar static storage")}
            for i in 0..expected.width(){self.emit(I::Byte(O::Movf,p.address as u8+i,Dest::W));self.emit(I::Movwf(to+i));}
        }else if p.binding.is_some()||p.address==3{
            self.emit(I::Byte(O::Movf,p.address as u8,Dest::W));
        }else{self.read_reg(p.address)?;}
        Ok(())
    }
    pub(super) fn volatile_write(&mut self,c:&syn::ExprCall)->R<()>{
        self.check_volatile(c,"write_volatile",2)?;
        let p=self.pointer(&c.args[0])?;
        if !p.mutable{return err("volatile write requires mutable pointer")}
        if self.freestanding&&self.timer0_isr{
            if self.memory.leaf{
                if p.binding.is_some()||p.address!=11||!self.valid_intcon_ack(&c.args[1]){return err("ISR volatile write requires immutable INTCON snapshot & !0x04")}
            }else if p.binding.is_some()||!matches!(p.address,5|6|7|8|0x85|0x86|0x87|0x88){return err("freestanding foreground volatile write restricted to GPIO and TRIS")}
        }
        if p.binding.is_none()&&p.address==3{return err("volatile STATUS write would invalidate compiler bank invariants")}
        match p.ty{
            Scalar::Wide(w)=>{
                if p.binding.is_none(){return err("wide volatile writes require scalar static storage")}
                let saved=self.next;let temp=self.wide_alloc(w)?;
                self.wide_value(&c.args[1],temp,w)?;self.wide_copy(temp,p.address as u8,w);self.next=saved;
            }
            Scalar::Byte=>{self.expr(&c.args[1])?;if p.binding.is_some(){self.emit(I::Movwf(p.address as u8));}else{self.write_reg(p.address)?;}}
            _=>return err("unsupported volatile pointee"),
        }
        if let Some(id)=p.binding{self.observe_raw(id,Projection::Whole,reference::place_type(p.ty),AccessKind::Write,c.span());}
        Ok(())
    }
}
