//! Proven structural reduction of a pure shared-u16-slice prefix sum.
//! This is NOT general recursion support. No call-chain or source-name exemption.
use super::*;

pub(super) struct PrefixSum<'a>{
    data:&'a syn::Ident,
    depth:&'a syn::Ident,
    head:&'a syn::Ident,
}

pub(super) fn recognize(f:&ItemFn)->Option<PrefixSum<'_>>{
    if f.sig.inputs.len()!=2{return None}
    let FnArg::Typed(a)=&f.sig.inputs[0] else{return None};
    let FnArg::Typed(b)=&f.sig.inputs[1] else{return None};
    if !matches!(Parameter::from_type(&a.ty),Some(Parameter::SliceU16))||
        Scalar::from_type(&b.ty)!=Some(Scalar::Byte){return None}
    if !matches!(&f.sig.output,ReturnType::Type(_,t) if Scalar::from_type(t)==Some(Scalar::Wide(4))){return None}
    let Pat::Ident(data)=&*a.pat else{return None};
    let Pat::Ident(depth)=&*b.pat else{return None};
    let [_,Stmt::Local(local),_]=f.block.stmts.as_slice() else{return None};
    let Pat::Ident(head)=&local.pat else{return None};
    let (data,depth,head,name)=(&data.ident,&depth.ident,&head.ident,&f.sig.ident);
    if [data,depth,head].iter().any(|i|*i==name)||head==data||head==depth||data==depth{return None}
    // syn structural equality ignores spans but retains expression structure,
    // attributes, tokens, patterns and types. Only this recurrence is accepted.
    let expected:syn::Block=syn::parse_quote!({
        if #depth == 0 || #data.is_empty() { return 0; }
        let #head = #data[0] as u32;
        #head.wrapping_add(#name(&#data[1..], #depth - 1))
    });
    if *f.block!=expected{return None}
    Some(PrefixSum{data,depth,head})
}

impl Compiler{
    pub(super) fn prefix_sum(&mut self,p:PrefixSum<'_>)->R<()>{
        let data=self.var(&p.data.to_string())?;
        let depth=self.var(&p.depth.to_string())?;
        // Parameters are private ABI copies: cursor/count/depth can be consumed
        // without changing the caller's descriptor or any backing data.
        let acc=self.wide_alloc(4)?;
        let head=self.wide_alloc(4)?;
        self.bind(p.head.to_string(),head,false,Layout::Wide(4),false,p.head.span());
        for j in 0..4{self.emit(I::Clrf(acc+j));}
        let start=self.pos();
        self.emit(I::Byte(O::Movf,depth.addr,Dest::W));
        self.emit(I::Bit(B::Btfsc,d::STATUS,2));let done_depth=self.jump();
        self.emit(I::Byte(O::Movf,data.addr+1,Dest::W));
        self.emit(I::Bit(B::Btfsc,d::STATUS,2));let done_empty=self.jump();
        // Induction invariant: remaining count/depth decreased equally;
        // both positive here. Each cursor points inside the borrowed array.
        self.observe(data.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::CopyRead,p.data.span());
        self.select_indirect(data.addr,0);
        self.emit(I::Byte(O::Movf,0,Dest::W));self.emit(I::Movwf(head));
        self.emit(I::Byte(O::Incf,4,Dest::F));
        self.emit(I::Byte(O::Movf,0,Dest::W));self.emit(I::Movwf(head+1));
        self.emit(I::Clrf(head+2));self.emit(I::Clrf(head+3));
        self.wide_arithmetic(acc,head,acc,4,true)?;
        self.emit(I::Literal(L::Movlw,2));self.emit(I::Byte(O::Addwf,data.addr,Dest::F));
        self.emit(I::Byte(O::Decf,data.addr+1,Dest::F));
        self.emit(I::Byte(O::Decf,depth.addr,Dest::F));
        self.back(start)?;
        let end=self.pos();self.patch(done_depth,end)?;self.patch(done_empty,end)?;
        for j in 0..4{self.emit(I::Byte(O::Movf,acc+j,Dest::W));self.emit(I::Movwf(self.memory.scratch(j)?));}
        // Head was bound to preserve source binding metadata; acc is a native
        // temporary outside source scope accounting. leave() releases head.
        Ok(())
    }
}
