//! CEP-08A1: little-endian local u16/u32 arithmetic on the 8-bit ALU.
//! Wide calls and packed aggregates share this backend.
//! usize has a distinct internal type tag and a 16-bit target representation.
use super::*;

pub(super) const USIZE:u8=0;
pub(super) fn bytes(tag:u8)->u8{if tag==USIZE{2}else{tag}}
pub(super) fn width_of_type(t:&Type)->Option<u8>{
    if let Type::Path(p)=t{
        if p.qself.is_none(){
            if p.path.is_ident("usize"){return Some(USIZE)}
            if p.path.is_ident("u16"){return Some(2)}
            if p.path.is_ident("u32"){return Some(4)}
        }
    }
    None
}
pub(super) fn index_literal(e:&Expr)->R<u16>{
    if let Expr::Lit(l)=e{
        if l.attrs.is_empty(){
            if let Lit::Int(n)=&l.lit{
                if n.suffix()=="usize"{return n.base10_parse::<u16>().map_err(|e|e.to_string())}
            }
        }
    }
    number(e)
}
impl Compiler{
    // Existing u8 index extension remains accepted for legacy programs.
    // A usize index must pass a high-byte guard BEFORE narrowing to W.
    pub(super) fn index_byte(&mut self,e:&Expr)->R<()>{
        // Zero extension of an established byte cannot produce a high byte.
        // Retain the actual table/array bounds check and evaluate once.
        if self.freestanding{
            if let Expr::Cast(c)=e{
                if c.attrs.is_empty()&&width_of_type(&c.ty)==Some(USIZE)&&self.wide_hint(&c.expr).is_none()&&self.infer_local(&c.expr)==Ok(Scalar::Byte){
                    return self.expr(&c.expr)
                }
            }
        }
        match self.wide_hint(e){
            Some(USIZE)=>{
                let saved=self.next;let tmp=self.wide_alloc(USIZE)?;
                self.wide_value(e,tmp,USIZE)?;
                self.emit(I::Byte(O::Movf,tmp+1,Dest::W));
                self.emit(I::Bit(B::Btfsc,d::STATUS,2));let valid=self.jump();
                self.back(self.pos())?;self.patch(valid,self.pos())?;
                self.emit(I::Byte(O::Movf,tmp,Dest::W));self.next=saved;Ok(())
            }
            Some(_)=>err("wide array index requires explicit usize cast"),
            None=>self.expr(e),
        }
    }
    pub(super) fn wide_hint(&self,e:&Expr)->Option<u8>{
        match e{
            Expr::Path(_)=>match self.type_var(&ident(e).ok()?).ok()?.layout{Layout::Wide(w)=>Some(w),_=>None},
            Expr::Lit(l)=>match &l.lit{Lit::Int(n)=>match n.suffix(){"u16"=>Some(2),"u32"=>Some(4),"usize"=>Some(USIZE),_=>None},_=>None},
            Expr::Field(f)=>match self.field(f).ok()?.3{Scalar::Wide(w)=>Some(w),_=>None},
            Expr::Index(i) if matches!(&*i.expr,Expr::Field(_))=>{let Expr::Field(f)=&*i.expr else{unreachable!()};match self.record_array(f).ok()?.4{Scalar::Wide(w)=>Some(w),_=>None}},
            Expr::Index(i) if self.is_slice(&i.expr)=>Some(2),
            Expr::Index(i)=>match self.var(&ident(&i.expr).ok()?).ok()?.layout{Layout::WideArray(_,w)=>Some(w),_=>None},
            Expr::Paren(p)=>self.wide_hint(&p.expr),
            Expr::Unsafe(b)=>self.wide_hint(globals::unsafe_tail(b).ok()?),
            Expr::Call(c)=>{let name=volatile::call_name(&c.func).ok()?;if name=="atomic_read_u16"{return Some(2)}if name=="read_volatile"{return match self.volatile_type(c).ok()?{Scalar::Wide(w)=>Some(w),_=>None}}let f=self.functions.get(&name)?;match f.returns{Some(Scalar::Wide(w))=>Some(w),_=>None}},
            Expr::Cast(c)=>width_of_type(&c.ty),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>match self.deref_loan(&u.expr).ok()?.1.ty{Scalar::Wide(w)=>Some(w),_=>None},
            Expr::Unary(u)=>self.wide_hint(&u.expr),
            Expr::MethodCall(m) if self.method_record(m).is_some()=>match self.method_signature(m).ok()?.1.returns{Some(Scalar::Wide(w))=>Some(w),_=>None},
            Expr::MethodCall(m) if m.method=="sum"&&super::iterator::reduction_parts(m).is_ok()=>Some(4),
            Expr::MethodCall(m) if m.method=="len"=>Some(USIZE),
            Expr::MethodCall(m)=>self.wide_hint(&m.receiver),
            Expr::Binary(b) if matches!(b.op,BinOp::BitAnd(_)|BinOp::BitOr(_)|BinOp::BitXor(_)|BinOp::Div(_)|BinOp::Rem(_))=>self.wide_hint(&b.left).or_else(||self.wide_hint(&b.right)),
            Expr::Binary(b) if matches!(b.op,BinOp::Shl(_)|BinOp::Shr(_))=>self.wide_hint(&b.left),
            Expr::Binary(b) if matches!(b.op,BinOp::Add(_)|BinOp::Sub(_))&&(self.wide_hint(&b.left)==Some(USIZE)||self.wide_hint(&b.right)==Some(USIZE))=>Some(USIZE),
            _=>None,
        }
    }
    pub(super) fn wide_alloc(&mut self,w:u8)->R<u8>{
        let base=self.next;for _ in 0..bytes(w){self.alloc()?;}Ok(base)
    }
    pub(super) fn wide_copy(&mut self,from:u8,to:u8,w:u8){
        for i in 0..bytes(w){self.emit(I::Byte(O::Movf,from+i,Dest::W));self.emit(I::Movwf(to+i));}
    }
    fn wide_literal(&mut self,n:u32,to:u8,w:u8)->R<()>{
        if bytes(w)==2&&n>65535{return err("16-bit integer literal out of range")}
        for i in 0..bytes(w){self.byte(((n>>(8*i))&255)as u16)?;self.emit(I::Movwf(to+i));}Ok(())
    }
    pub(super) fn wide_value(&mut self,e:&Expr,to:u8,w:u8)->R<()>{
        self.wide_inner(e,to,w).map_err(|message|located(message,e.span()))
    }
    fn wide_inner(&mut self,e:&Expr,to:u8,w:u8)->R<()>{
        if let Some(actual)=self.wide_hint(e){if actual!=w{return err("wide integer type mismatch")}}
        match e{
            Expr::Lit(l)=>{
                let Lit::Int(n)=&l.lit else{return err("expected wide integer literal")};
                if !matches!((w,n.suffix()),(_,"")|(2,"u16")|(4,"u32")|(USIZE,"usize")){return err("wide integer literal suffix mismatch")}
                self.wide_literal(n.base10_parse::<u32>().map_err(|e|e.to_string())?,to,w)
            }
            Expr::Path(_)=>{
                let v=self.var(&ident(e)?)?;
                if v.layout!=Layout::Wide(w){return err("wide integer binding type mismatch")}
                self.observe(v.binding_id,Projection::Whole,wide_place(w),AccessKind::CopyRead,e.span());
                self.wide_copy(v.addr,to,w);Ok(())
            }
            Expr::Field(f)=>{let (v,offset,i,ty)=self.field(f)?;if ty!=Scalar::Wide(w){return err("wide field type mismatch")}self.observe(v.binding_id,Projection::Field(i),wide_place(w),AccessKind::CopyRead,e.span());self.record_load(&v,offset,to,bytes(w));Ok(())},
            Expr::Index(i) if matches!(&*i.expr,Expr::Field(_))=>{let Expr::Field(f)=&*i.expr else{unreachable!()};self.record_array_access(f,&i.index,Scalar::Wide(w),Some(to),false)},
            Expr::Index(i) if self.is_slice(&i.expr)=>self.slice_index(i,to,w),
            Expr::Index(i)=>{let v=self.var(&ident(&i.expr)?)?;if !matches!(v.layout,Layout::WideArray(_,width) if width==w){return err("wide array element type mismatch")}self.wide_array_access(v,&i.index,to,false)},
            Expr::Paren(p)=>self.wide_value(&p.expr,to,w),
            Expr::Unsafe(b)=>{let e=globals::unsafe_tail(b)?;self.with_unsafe(|c|c.wide_value(e,to,w))},
            Expr::Call(c) if ident(&c.func)?=="atomic_read_u16"=>self.atomic_read_u16(c,to,w),
            Expr::Call(c) if volatile::call_name(&c.func).ok().as_deref()==Some("read_volatile")=>self.volatile_read(c,Scalar::Wide(w),Some(to)),
            Expr::Call(c)=>self.user_call_into(c,Some(Scalar::Wide(w)),Some(to)),
            Expr::Cast(c)=>{
                if width_of_type(&c.ty)!=Some(w){return err("wide cast target mismatch")}
                if let Some(src)=self.wide_hint(&c.expr){
                    let saved=self.next;let tmp=self.wide_alloc(src)?;
                    self.wide_value(&c.expr,tmp,src)?;
                    self.wide_copy(tmp,to,bytes(w).min(bytes(src)));
                    for i in bytes(src)..bytes(w){self.emit(I::Clrf(to+i));}
                    self.next=saved;Ok(())
                }else{
                    // Restrict casts from narrow values to established u8 expressions.
                    if self.infer_local(&c.expr)?!=Scalar::Byte{return err("cast source must be u8 or wide integer")}
                    self.expr(&c.expr)?;self.emit(I::Movwf(to));
                    for i in 1..bytes(w){self.emit(I::Clrf(to+i));}Ok(())
                }
            }
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>{self.deref_read(&u.expr,Scalar::Wide(w),e.span(),Some(to))},
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>{
                self.wide_value(&u.expr,to,w)?;
                for i in 0..bytes(w){self.emit(I::Byte(O::Comf,to+i,Dest::F));}Ok(())
            }
            Expr::MethodCall(m) if self.method_record(m).is_some()=>self.method_call(m,Some(Scalar::Wide(w)),Some(to)),
            Expr::MethodCall(m) if m.method=="sum"=>self.iterator_sum(m,to,w),
            Expr::MethodCall(m)=>{
                if m.method=="len"&&self.is_slice(&m.receiver){return self.slice_len(m,to,w)}
                if m.method=="len"{
                    if w!=USIZE||!m.args.is_empty()||m.turbofish.is_some()||!m.attrs.is_empty(){return err("invalid array len call")}
                    if let Expr::Field(f)=&*m.receiver{let (v,_,ordinal,n,_)=self.record_array(f)?;self.observe(v.binding_id,Projection::Field(ordinal),PlaceType::Aggregate,AccessKind::CopyRead,f.span());return self.wide_literal(n as u32,to,w)}
                    let name=ident(&m.receiver)?;
                    let n=if let Ok(v)=self.var(&name){match v.layout{Layout::Array(n)|Layout::WideArray(n,_)=>n as u32,_=>return err("len requires an array")}}
                    else{self.tables.get(&name).ok_or("len requires an array or constant table")?.len() as u32};
                    return self.wide_literal(n,to,w)
                }
                if m.args.len()!=1||m.turbofish.is_some()||!m.attrs.is_empty(){return err("expected one wide wrapping argument")}
                let method=m.method.to_string();
                if !matches!(method.as_str(),"wrapping_add"|"wrapping_sub"|"wrapping_mul"){return err("unsupported wide integer method")}
                if self.wide_hint(&m.receiver)!=Some(w){return err("wide wrapping receiver requires known type")}
                // A literal unit increment needs no separate operands or carry
                // byte. Stage the receiver in the already allocated destination,
                // then propagate zero across its little-endian bytes.
                if method=="wrapping_add"{
                    if let Expr::Lit(l)=&m.args[0]{
                        if let Lit::Int(n)=&l.lit{
                            if n.base10_parse::<u32>().ok()==Some(1)&&matches!((w,n.suffix()),(_,"")|(2,"u16")|(4,"u32")|(USIZE,"usize")){
                                self.wide_value(&m.receiver,to,w)?;
                                let mut done=Vec::new();
                                for i in 0..bytes(w){
                                    self.emit(I::Byte(O::Incf,to+i,Dest::F));
                                    if i+1<bytes(w){
                                        self.emit(I::Bit(B::Btfss,d::STATUS,2));
                                        done.push(self.jump());
                                    }
                                }
                                for p in done{self.patch(p,self.pos())?;}
                                return Ok(())
                            }
                        }
                    }
                }
                let saved=self.next;let a=self.wide_alloc(w)?;let b=self.wide_alloc(w)?;
                self.wide_value(&m.receiver,a,w)?;self.wide_value(&m.args[0],b,w)?;
                if method=="wrapping_mul"{self.wide_multiply(a,b,to,bytes(w))?;}else{self.wide_arithmetic(a,b,to,bytes(w),method=="wrapping_add")?;}
                self.next=saved;Ok(())
            }
            Expr::Binary(b)=>{
                if matches!(b.op,BinOp::Shl(_)|BinOp::Shr(_)){
                    let n=number(&b.right)?;
                    if n>=u16::from(bytes(w))*8{return err("wide shift count out of range")}
                    self.wide_value(&b.left,to,w)?;
                    for _ in 0..n{self.wide_shift(to,bytes(w),matches!(b.op,BinOp::Shl(_)),true);}
                    return Ok(())
                }
                if matches!(b.op,BinOp::Div(_)|BinOp::Rem(_)){
                    let saved=self.next;let a=self.wide_alloc(w)?;let rhs=self.wide_alloc(w)?;
                    self.wide_value(&b.left,a,w)?;self.wide_value(&b.right,rhs,w)?;
                    self.wide_divide(a,rhs,to,bytes(w),matches!(b.op,BinOp::Rem(_)))?;
                    self.next=saved;return Ok(())
                }
                if w==USIZE&&matches!(b.op,BinOp::Add(_)|BinOp::Sub(_)){
                    let saved=self.next;let a=self.wide_alloc(w)?;let rhs=self.wide_alloc(w)?;
                    self.wide_value(&b.left,a,w)?;self.wide_value(&b.right,rhs,w)?;
                    let add=matches!(b.op,BinOp::Add(_));
                    self.wide_arithmetic(a,rhs,to,bytes(w),add)?;
                    self.emit(I::Bit(if add{B::Btfsc}else{B::Btfss},d::STATUS,0));
                    let fault=self.jump();let done=self.jump();
                    self.patch(fault,self.pos())?;self.back(self.pos())?;self.patch(done,self.pos())?;
                    self.next=saved;return Ok(())
                }
                let op=match b.op{BinOp::BitAnd(_)=>O::Andwf,BinOp::BitOr(_)=>O::Iorwf,BinOp::BitXor(_)=>O::Xorwf,_=>return err("use wide wrapping_add/wrapping_sub or bitwise operations")};
                let saved=self.next;let a=self.wide_alloc(w)?;let rhs=self.wide_alloc(w)?;
                self.wide_value(&b.left,a,w)?;self.wide_value(&b.right,rhs,w)?;
                for i in 0..bytes(w){self.emit(I::Byte(O::Movf,rhs+i,Dest::W));self.emit(I::Byte(op,a+i,Dest::W));self.emit(I::Movwf(to+i));}
                self.next=saved;Ok(())
            }
            _=>err("unsupported wide expression"),
        }
    }
    // Rotate a little-endian vector through carry; clearing C makes the
    // operation a logical shift. Division feeds numerator carry into rem.
    fn wide_shift(&mut self,base:u8,w:u8,left:bool,clear:bool){
        if clear{self.emit(I::Bit(B::Bcf,d::STATUS,0));}
        if left{
            for i in 0..w{self.emit(I::Byte(O::Rlf,base+i,Dest::F));}
        }else{
            for i in (0..w).rev(){self.emit(I::Byte(O::Rrf,base+i,Dest::F));}
        }
    }
    // Exactly width*8 iterations, independent of operand magnitude.
    fn wide_multiply(&mut self,a:u8,b:u8,to:u8,w:u8)->R<()>{
        let saved=self.next;let count=self.alloc()?;
        for i in 0..w{self.emit(I::Clrf(to+i));}
        self.byte(u16::from(w)*8)?;self.emit(I::Movwf(count));
        let head=self.pos();
        self.emit(I::Bit(B::Btfss,b,0));let skip=self.jump();
        self.wide_arithmetic(to,a,to,w,true)?;
        self.patch(skip,self.pos())?;
        self.wide_shift(a,w,true,true);self.wide_shift(b,w,false,true);
        self.emit(I::Byte(O::Decfsz,count,Dest::F));self.back(head)?;
        self.next=saved;Ok(())
    }
    // Restoring binary division. The dividend becomes the quotient.
    // Keep the remainder's extra top bit separately before subtracting.
    // Zero divisor enters the established non-returning fault loop.
    fn wide_divide(&mut self,a:u8,b:u8,to:u8,w:u8,remainder:bool)->R<()>{
        let saved=self.next;let rem=self.wide_alloc(w)?;let diff=self.wide_alloc(w)?;
        let count=self.alloc()?;let overflow=self.alloc()?;
        self.emit(I::Clrw);
        for i in 0..w{self.emit(I::Byte(O::Iorwf,b+i,Dest::W));}
        self.emit(I::Bit(B::Btfss,d::STATUS,2));let nonzero=self.jump();
        self.back(self.pos())?;self.patch(nonzero,self.pos())?;
        for i in 0..w{self.emit(I::Clrf(rem+i));}
        self.byte(u16::from(w)*8)?;self.emit(I::Movwf(count));
        let head=self.pos();
        self.wide_shift(a,w,true,true);self.wide_shift(rem,w,true,false);
        self.emit(I::Clrf(overflow));
        self.emit(I::Bit(B::Btfsc,d::STATUS,0));self.emit(I::Bit(B::Bsf,overflow,0));
        self.wide_arithmetic(rem,b,diff,w,false)?;
        // Accept subtraction if the extended remainder was >= divisor.
        self.emit(I::Bit(B::Btfsc,overflow,0));let force=self.jump();
        self.emit(I::Bit(B::Btfss,d::STATUS,0));let skip=self.jump();
        self.patch(force,self.pos())?;
        self.wide_copy(diff,rem,w);self.emit(I::Bit(B::Bsf,a,0));
        self.patch(skip,self.pos())?;
        self.emit(I::Byte(O::Decfsz,count,Dest::F));self.back(head)?;
        self.wide_copy(if remainder{rem}else{a},to,w);
        self.next=saved;Ok(())
    }
    // C is carry for addition, NOT borrow for subtraction. Save previous C
    // before the next ALU operation. MOVF/INCF/DECF change Z but not C.
    pub(super) fn wide_arithmetic(&mut self,a:u8,b:u8,to:u8,w:u8,add:bool)->R<()>{
        let saved=self.next;let carry=self.alloc()?;
        for i in 0..w{
            if i>0{
                self.emit(I::Clrf(carry));
                self.emit(I::Bit(if add{B::Btfsc}else{B::Btfss},d::STATUS,0));
                self.emit(I::Bit(B::Bsf,carry,0));
            }
            self.emit(I::Byte(O::Movf,b+i,Dest::W));
            self.emit(I::Byte(if add{O::Addwf}else{O::Subwf},a+i,Dest::W));
            self.emit(I::Movwf(to+i));
            if i>0{
                self.emit(I::Bit(B::Btfss,carry,0));let done=self.jump();
                if add{
                    self.emit(I::Byte(O::Incf,to+i,Dest::F));
                    self.emit(I::Bit(B::Btfsc,d::STATUS,2));self.emit(I::Bit(B::Bsf,d::STATUS,0));
                }else{
                    self.emit(I::Byte(O::Movf,to+i,Dest::W));
                    self.emit(I::Bit(B::Btfsc,d::STATUS,2));self.emit(I::Bit(B::Bcf,d::STATUS,0));
                    self.emit(I::Byte(O::Decf,to+i,Dest::F));
                }
                self.patch(done,self.pos())?;
            }
        }
        self.next=saved;Ok(())
    }
    pub(super) fn wide_assign(&mut self,v:&Var,e:&Expr,w:u8)->R<()>{
        let saved=self.next;let tmp=self.wide_alloc(w)?;
        self.wide_value(e,tmp,w)?;
        self.observe(v.binding_id,Projection::Whole,wide_place(w),AccessKind::Write,e.span());
        self.wide_copy(tmp,v.addr,w);self.next=saved;Ok(())
    }
    pub(super) fn wide_cast_byte(&mut self,e:&syn::ExprCast)->R<()>{
        if !is_u8(&e.ty){return err("expected u8 cast target")}
        let w=self.wide_hint(&e.expr).ok_or("u8 cast requires a known wide source")?;
        let saved=self.next;let tmp=self.wide_alloc(w)?;
        self.wide_value(&e.expr,tmp,w)?;self.emit(I::Byte(O::Movf,tmp,Dest::W));self.next=saved;Ok(())
    }
    pub(super) fn wide_comparison(&mut self,b:&syn::ExprBinary,w:u8)->R<usize>{
        let saved=self.next;let a=self.wide_alloc(w)?;let rhs=self.wide_alloc(w)?;
        self.wide_value(&b.left,a,w)?;self.wide_value(&b.right,rhs,w)?;
        let (bit,skip)=match b.op{
            BinOp::Eq(_)|BinOp::Ne(_)=>{
                let acc=self.alloc()?;self.emit(I::Clrf(acc));
                for i in 0..bytes(w){
                    self.emit(I::Byte(O::Movf,rhs+i,Dest::W));self.emit(I::Byte(O::Xorwf,a+i,Dest::W));self.emit(I::Byte(O::Iorwf,acc,Dest::F));
                }
                (2,if matches!(b.op,BinOp::Eq(_)){B::Btfss}else{B::Btfsc})
            }
            BinOp::Lt(_)|BinOp::Ge(_)|BinOp::Gt(_)|BinOp::Le(_)=>{
                let out=self.wide_alloc(w)?;
                let (left,right)=if matches!(b.op,BinOp::Gt(_)|BinOp::Le(_)){(rhs,a)}else{(a,rhs)};
                self.wide_arithmetic(left,right,out,bytes(w),false)?;
                (0,if matches!(b.op,BinOp::Lt(_)|BinOp::Gt(_)){B::Btfsc}else{B::Btfss})
            }
            _=>return err("unsupported wide comparison"),
        };
        self.next=saved;self.emit(I::Bit(skip,d::STATUS,bit));Ok(self.jump())
    }
}
pub(super) fn wide_place(w:u8)->PlaceType{if w==USIZE{PlaceType::Usize}else if w==2{PlaceType::U16}else{PlaceType::U32}}
