//! CEP-07C: bounded, initializer-local scalar inference.
//! No default-to-u8 rule for unconstrained integer literals; no whole-function
//! constraint solving or Rust's i32 fallback (i32 is not a supported target type).
use super::*;

fn unify(a:Option<Scalar>,b:Option<Scalar>)->R<Option<Scalar>>{
    match (a,b){
        (Some(a),Some(b)) if a!=b=>err("incompatible scalar types in inferred expression"),
        (Some(t),_)|(_,Some(t))=>Ok(Some(t)),
        (None,None)=>Ok(None),
    }
}

impl Compiler {
    pub(super) fn array_repeat_type(&self,e:&Expr)->R<Scalar>{
        if let Some(w)=self.wide_hint(e){return Ok(Scalar::Wide(w))}
        self.infer_local(e)
    }
    pub(super) fn infer_local(&self,e:&Expr)->R<Scalar>{
        self.scalar_evidence(e)?.ok_or_else(||located(
            "cannot infer supported scalar type: annotate the binding or use a u8 suffix".into(),e.span()))
    }

    // None means an unsuffixed integer expression with no type anchor.
    // This analysis does not emit code or allocate target resources.
    fn scalar_evidence(&self,e:&Expr)->R<Option<Scalar>>{
        self.scalar_evidence_inner(e).map_err(|message|located(message,e.span()))
    }

    fn scalar_evidence_inner(&self,e:&Expr)->R<Option<Scalar>>{
        match e{
            Expr::Lit(l)=>match &l.lit{
                Lit::Bool(_)=>Ok(Some(Scalar::Bool)),
                Lit::Int(n)=>{
                    let ty=match n.suffix(){""=>None,"u8"=>Some(Scalar::Byte),_=>return err("integer suffix unsupported in inferred expression")};
                    if n.base10_parse::<u8>().is_err(){return err("integer literal exceeds supported u8 range")}
                    Ok(ty)
                }
                _=>err("unsupported literal in scalar inference"),
            },
            Expr::Path(_)=>{
                let name=ident(e)?;
                if let Ok(v)=self.type_var(&name){
                    match v.layout{Layout::Byte=>Ok(Some(Scalar::Byte)),Layout::Bool=>Ok(Some(Scalar::Bool)),_=>err("aggregate inference is not supported")}
                }else if self.constants.contains_key(&name){Ok(Some(Scalar::Byte))}
                else{err("unknown scalar binding or constant")}
            }
            Expr::Paren(p)=>self.scalar_evidence(&p.expr),
            Expr::Unsafe(b)=>self.scalar_evidence(globals::unsafe_tail(b)?),
            Expr::Cast(c) if is_u8(&c.ty)&&self.wide_hint(&c.expr).is_some()=>Ok(Some(Scalar::Byte)),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>Ok(Some(self.deref_loan(&u.expr)?.1.ty)),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>self.scalar_evidence(&u.expr),
            Expr::Field(f)=>Ok(Some(self.field(f)?.3)),
            Expr::Index(i)=>{
                if self.is_slice(&i.expr){return Ok(Some(Scalar::Wide(2)))}
                if let Expr::Field(f)=&*i.expr{return Ok(Some(self.record_array(f)?.4))}
                let name=ident(&i.expr)?;
                if let Ok(v)=self.var(&name){
                    match v.layout{Layout::Array(_)=>{},Layout::WideArray(_,w)=>return Ok(Some(Scalar::Wide(w))),_=>return err("expected scalar array")}
                }else if !self.tables.contains_key(&name){return err("expected byte table")}
                Ok(Some(Scalar::Byte))
            }
            Expr::Call(c)=>{
                let name=volatile::call_name(&c.func)?;
                if name=="atomic_read_u16"{return Ok(Some(Scalar::Wide(2)))}
                if name=="read_volatile"{return self.volatile_type(c).map(Some)}
                if matches!(name.as_str(),"atomic_read_u8"|"atomic_exchange_u8"|"shared_read_or_zero"|"read_reg")||crate::hal::known(&name)&&crate::hal::value(&name){return Ok(Some(Scalar::Byte))}
                let f=self.functions.get(&name).ok_or_else(||format!("unknown scalar function {name}"))?;
                f.returns.map(Some).ok_or_else(||"unit-valued call cannot initialize a scalar".into())
            }
            Expr::MethodCall(m) if m.method=="is_empty"&&self.is_slice(&m.receiver)=>Ok(Some(Scalar::Bool)),
            Expr::MethodCall(m) if self.method_record(m).is_some()=>self.method_signature(m)?.1.returns.map(Some).ok_or_else(||"unit-valued method cannot initialize scalar".into()),
            Expr::MethodCall(m)=>{
                if !matches!(m.method.to_string().as_str(),"wrapping_add"|"wrapping_sub")||m.args.len()!=1{
                    return err("unsupported method in scalar inference")
                }
                if self.scalar_evidence(&m.receiver)?!=Some(Scalar::Byte){
                    return err("wrapping method receiver needs a known u8 type")
                }
                if self.scalar_evidence(&m.args[0])?==Some(Scalar::Bool){return err("wrapping method requires u8 argument")}
                Ok(Some(Scalar::Byte))
            }
            Expr::Binary(b)=>{
                if matches!(b.op,BinOp::Eq(_)|BinOp::Ne(_)|BinOp::Lt(_)|BinOp::Le(_)|BinOp::Gt(_)|BinOp::Ge(_))&&(self.wide_hint(&b.left).is_some()||self.wide_hint(&b.right).is_some()){return Ok(Some(Scalar::Bool))}
                let a=self.scalar_evidence(&b.left)?;
                if matches!(b.op,BinOp::Shl(_)|BinOp::Shr(_)){
                    if a==Some(Scalar::Bool)||number(&b.right).is_err()||number(&b.right)? >=8{return err("byte shift requires u8 and literal count 0..7")}
                    return Ok(a)
                }
                let c=self.scalar_evidence(&b.right)?;
                match b.op{
                    BinOp::And(_)|BinOp::Or(_)=>{
                        if a!=Some(Scalar::Bool)||c!=Some(Scalar::Bool){return err("logical operands must be bool")}
                        Ok(Some(Scalar::Bool))
                    }
                    BinOp::Eq(_)|BinOp::Ne(_)|BinOp::Lt(_)|BinOp::Le(_)|BinOp::Gt(_)|BinOp::Ge(_)=>{
                        let t=unify(a,c)?.ok_or("comparison needs a known operand type in inferred initializer")?;
                        if t==Scalar::Bool&&(a!=Some(t)||c!=Some(t)){return err("boolean comparison requires two bool operands")}
                        if t==Scalar::Bool&&!matches!(b.op,BinOp::Eq(_)|BinOp::Ne(_)){return err("ordered bool comparison unsupported")}
                        Ok(Some(Scalar::Bool))
                    }
                    BinOp::Add(_)|BinOp::Sub(_)=>{
                        let t=unify(a,c)?;
                        if t.is_some()&&t!=Some(Scalar::Byte){return err("checked byte arithmetic requires u8 operands")}
                        Ok(t)
                    }
                    BinOp::BitAnd(_)|BinOp::BitOr(_)|BinOp::BitXor(_)=>{
                        let t=unify(a,c)?;
                        if t==Some(Scalar::Bool){return err("bool bitwise operators unsupported")}
                        Ok(t)
                    }
                    _=>err("unsupported binary operator in inferred expression"),
                }
            }
            _=>err("unsupported inferred initializer; use an explicitly supported type"),
        }
    }
}
