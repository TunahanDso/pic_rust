//! Scoped interval proofs for immutable byte bindings.
//! No mutable, indirect, static or volatile place facts are inferred.
use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Interval{lo:u16,hi:u16}
impl Interval{
    const BYTE:Self=Self{lo:0,hi:255};
    fn intersection(self,other:Self)->Option<Self>{
        let lo=self.lo.max(other.lo);let hi=self.hi.min(other.hi);
        (lo<=hi).then_some(Self{lo,hi})
    }
}
impl Compiler{
    fn stable_byte(&self,e:&Expr)->Option<usize>{
        if let Expr::Paren(p)=e{return self.stable_byte(&p.expr)}
        let v=self.type_var(&ident(e).ok()?).ok()?;
        if v.mutable||self.is_global(&v)||v.layout!=Layout::Byte{return None}
        Some(v.binding_id)
    }
    fn byte_interval(&self,e:&Expr)->Option<Interval>{
        if let Ok(n)=number(e){return (n<=255).then_some(Interval{lo:n,hi:n})}
        if let Expr::Paren(p)=e{return self.byte_interval(&p.expr)}
        if let Some(id)=self.stable_byte(e){return Some(self.range_facts.get(&id).copied().unwrap_or(Interval::BYTE))}
        None
    }
    // Prove the full source index, not its truncated low byte.
    // A byte AND literal is bounded by the mask regardless of its
    // operand value; the operand is still evaluated by normal lowering.
    pub(super) fn table_index_proven(&self,e:&Expr,len:usize)->bool{
        fn unparen(e:&Expr)->&Expr{if let Expr::Paren(p)=e{unparen(&p.expr)}else{e}}
        let e=unparen(e);
        let e=if let Expr::Cast(c)=e{
            if !c.attrs.is_empty()||wide::width_of_type(&c.ty)!=Some(wide::USIZE)
                ||self.wide_hint(&c.expr).is_some()||self.infer_local(&c.expr)!=Ok(Scalar::Byte){return false}
            unparen(&c.expr)
        }else{
            if self.wide_hint(e).is_some(){return false}
            e
        };
        if let Some(i)=self.byte_interval(e){return usize::from(i.hi)<len}
        if let Expr::Binary(b)=e{
            if b.attrs.is_empty()&&matches!(b.op,BinOp::Shr(_))
                &&self.wide_hint(&b.left).is_none()&&self.infer_local(&b.left)==Ok(Scalar::Byte){
                if let Ok(k)=number(&b.right){if k<8&&(255usize>>k)<len{return true}}
            }
            if b.attrs.is_empty()&&matches!(b.op,BinOp::BitAnd(_)){
                for (operand,mask) in [(&*b.left,&*b.right),(&*b.right,&*b.left)]{
                    if self.wide_hint(operand).is_none()&&self.infer_local(operand)==Ok(Scalar::Byte){
                        if let Ok(k)=number(unparen(mask)){if k<=255&&(k as usize)<len{return true}}
                    }
                }
            }
        }
        false
    }
    pub(super) fn checked_byte_proven(&self,b:&syn::ExprBinary)->bool{
        let Some(a)=self.byte_interval(&b.left)else{return false};
        let Some(c)=self.byte_interval(&b.right)else{return false};
        match b.op{BinOp::Add(_)=>a.hi+c.hi<=255,BinOp::Sub(_)=>a.lo>=c.hi,_=>false}
    }
    fn refine_guard(&mut self,e:&Expr,truth:bool){
        if let Expr::Paren(p)=e{return self.refine_guard(&p.expr,truth)}
        if let Expr::Unary(u)=e{if matches!(u.op,syn::UnOp::Not(_)){return self.refine_guard(&u.expr,!truth)}}
        let Expr::Binary(b)=e else{return};
        if (truth&&matches!(b.op,BinOp::And(_)))||(!truth&&matches!(b.op,BinOp::Or(_))){
            self.refine_guard(&b.left,truth);self.refine_guard(&b.right,truth);return
        }
        // Orient the comparison as stable binding OP literal.
        let (id,k,reverse)=if let (Some(id),Ok(k))=(self.stable_byte(&b.left),number(&b.right)){(id,k,false)}
            else if let (Ok(k),Some(id))=(number(&b.left),self.stable_byte(&b.right)){(id,k,true)}else{return};
        if k>255{return}
        // lt, le, gt, ge, eq, ne; normalize swapped operands and false edges.
        let mut op=match b.op{BinOp::Lt(_)=>0,BinOp::Le(_)=>1,BinOp::Gt(_)=>2,BinOp::Ge(_)=>3,BinOp::Eq(_)=>4,BinOp::Ne(_)=>5,_=>return};
        if reverse&&op<4{op=(op+2)%4;}
        if !truth{op=match op{0=>3,1=>2,2=>1,3=>0,4=>5,_=>4};}
        let bound=match op{
            0 if k>0=>Interval{lo:0,hi:k-1},1=>Interval{lo:0,hi:k},
            2 if k<255=>Interval{lo:k+1,hi:255},3=>Interval{lo:k,hi:255},
            4=>Interval{lo:k,hi:k},
            5 if k==0=>Interval{lo:1,hi:255},
            5 if k==255=>Interval{lo:0,hi:254},
            _=>return,
        };
        let old=self.range_facts.get(&id).copied().unwrap_or(Interval::BYTE);
        // Do not use bottom/unreachable reasoning to waive source checks.
        if let Some(next)=old.intersection(bound){self.range_facts.insert(id,next);}
    }
    pub(super) fn with_guard<T>(&mut self,e:&Expr,truth:bool,f:impl FnOnce(&mut Self)->R<T>)->R<T>{
        let saved=self.range_facts.clone();self.refine_guard(e,truth);
        let result=f(self);self.range_facts=saved;result
    }
}
