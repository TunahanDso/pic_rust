//! Narrow core::fmt specialization: proven infallible byte sink, literal
//! format grammar, bounded integer formatting, no allocated strings.
use super::*;

pub(super) fn write_import(u:&syn::ItemUse)->bool{
    let expected:syn::ItemUse=syn::parse_quote!(use core::fmt::Write;);
    *u==expected
}
pub(super) fn is_write_impl(i:&syn::ItemImpl)->bool{
    i.trait_.as_ref().is_some_and(|(_,p,_)|p.is_ident("Write"))
}
pub(super) fn sink(i:&syn::ItemImpl)->R<String>{
    let Type::Path(t)=&*i.self_ty else{return err("Write requires named unit sink")};
    let name=t.path.get_ident().filter(|_|t.qself.is_none()).ok_or("Write requires named unit sink")?;
    let [syn::ImplItem::Fn(f)]=i.items.as_slice() else{return err("Write requires one write_str method")};
    let Some(FnArg::Typed(a))=f.sig.inputs.iter().nth(1) else{return err("write_str requires str argument")};
    let Pat::Ident(s)=&*a.pat else{return err("expected string binding")};
    let [Stmt::Expr(Expr::ForLoop(l),_),_]=f.block.stmts.as_slice() else{return err("expected pure byte loop and Ok(())")};
    let Pat::Ident(b)=&*l.pat else{return err("expected byte binding")};
    let (s,b)=(&s.ident,&b.ident);
    if s==b||s=="self"||b=="self"{return err("distinct sink bindings required")}
    let expected:syn::ItemImpl=syn::parse_quote!(
        impl Write for #name {
            fn write_str(&mut self,#s:&str)->core::fmt::Result{
                for #b in #s.bytes(){
                    unsafe { core::ptr::write_volatile(0x19 as *mut u8,#b); }
                }
                Ok(())
            }
        }
    );
    if *i!=expected{return err("unsupported Write body: expected exact infallible TXREG byte loop")}
    Ok(name.to_string())
}

#[derive(Clone,Copy)]
enum Field{Decimal,Hex}
enum Part{Bytes(Vec<u8>),Field(Field)}
fn parts(s:&str)->R<Vec<Part>>{
    let mut p=Vec::new();let mut bytes=Vec::new();let mut rest=s.as_bytes();
    while !rest.is_empty(){
        if rest.starts_with(b"{{"){bytes.push(b'{');rest=&rest[2..];continue}
        if rest.starts_with(b"}}"){bytes.push(b'}');rest=&rest[2..];continue}
        let field=if rest.starts_with(b"{}"){Some((Field::Decimal,2))}
            else if rest.starts_with(b"{:#010X}"){Some((Field::Hex,8))}
            else{None};
        if let Some((f,n))=field{
            if !bytes.is_empty(){p.push(Part::Bytes(std::mem::take(&mut bytes)));}
            p.push(Part::Field(f));rest=&rest[n..];continue
        }
        if matches!(rest[0],b'{'|b'}'){return err("unsupported literal format field")}
        bytes.push(rest[0]);rest=&rest[1..];
    }
    bytes.push(b'\n');p.push(Part::Bytes(bytes));Ok(p)
}
pub(super) fn macro_args(m:&syn::Macro)->R<Vec<Expr>>{
    if !m.path.is_ident("writeln"){return err("only literal writeln supported")}
    let a=m.parse_body_with(syn::punctuated::Punctuated::<Expr,syn::Token![,]>::parse_terminated).map_err(|e|e.to_string())?;
    if a.len()<2||a.len()>6{return err("writeln requires sink, literal and up to four arguments")}
    Ok(a.into_iter().collect())
}
impl Compiler{
    fn fmt_literal(&mut self,bytes:&[u8])->R<()>{
        for &b in bytes{self.byte(b as u16)?;self.write_reg(0x19)?;}
        Ok(())
    }
    fn fmt_decimal(&mut self,value:u8)->R<()>{
        let saved=self.next;
        let divisor=self.wide_alloc(2)?;let diff=self.wide_alloc(2)?;
        let digit=self.alloc()?;let started=self.alloc()?;
        self.emit(I::Clrf(started));
        for power in [10000u16,1000,100,10,1]{
            for (i,b) in power.to_le_bytes().into_iter().enumerate(){self.byte(b as u16)?;self.emit(I::Movwf(divisor+i as u8));}
            self.emit(I::Clrf(digit));
            let head=self.pos();
            self.wide_arithmetic(value,divisor,diff,2,false)?;
            self.emit(I::Bit(B::Btfss,d::STATUS,0));let done=self.jump();
            self.wide_copy(diff,value,2);self.emit(I::Byte(O::Incf,digit,Dest::F));self.back(head)?;
            self.patch(done,self.pos())?;
            let skip=if power!=1{
                self.emit(I::Byte(O::Movf,digit,Dest::W));self.emit(I::Byte(O::Iorwf,started,Dest::W));
                self.emit(I::Bit(B::Btfsc,d::STATUS,2));Some(self.jump())
            }else{None};
            self.emit(I::Bit(B::Bsf,started,0));
            self.emit(I::Byte(O::Movf,digit,Dest::W));self.emit(I::Literal(L::Addlw,b'0'));self.write_reg(0x19)?;
            if let Some(skip)=skip{self.patch(skip,self.pos())?;}
        }
        self.next=saved;Ok(())
    }
    fn fmt_hex(&mut self,value:u8)->R<()>{
        let saved=self.next;let digit=self.alloc()?;
        self.fmt_literal(b"0x")?;
        for i in (0..4).rev(){
            for high in [true,false]{
                self.emit(I::Byte(if high{O::Swapf}else{O::Movf},value+i,Dest::W));
                self.emit(I::Literal(L::Andlw,15));self.emit(I::Movwf(digit));
                self.byte(10)?;self.emit(I::Byte(O::Subwf,digit,Dest::W));
                self.emit(I::Byte(O::Movf,digit,Dest::W));
                self.emit(I::Bit(B::Btfsc,d::STATUS,0));self.emit(I::Literal(L::Addlw,7));
                self.emit(I::Literal(L::Addlw,b'0'));self.write_reg(0x19)?;
            }
        }
        self.next=saved;Ok(())
    }
    pub(super) fn fmt_writeln(&mut self,m:&syn::Macro)->R<()>{
        if self.device.id!="pic16f887"||self.memory.leaf||self.timer0_isr||self.timer2_isr{return err("format sink requires noninterrupt F887 firmware")}
        let args=macro_args(m)?;
        let v=self.var(&ident(&args[0])?)?;
        let record=match &v.layout{Layout::Record(n,_) if v.mutable=>n,Layout::RecordReference(n,true)=>n,_=>return err("writeln requires mutable unit sink")};
        if !self.fmt_sinks.contains(record){return err("writeln requires validated core::fmt::Write sink")}
        let Expr::Lit(l)=&args[1] else{return err("format must be string literal")};
        let Lit::Str(s)=&l.lit else{return err("format must be string literal")};
        if s.value().len()>128{return err("format literal exceeds 128 bytes")}
        let parts=parts(&s.value())?;
        let fields:Vec<_>=parts.iter().filter_map(|p|if let Part::Field(f)=p{Some(*f)}else{None}).collect();
        if fields.len()!=args.len()-2{return err("format argument count mismatch")}
        // Evaluate each expression exactly once, before writing any byte.
        let saved=self.next;let mut slots=Vec::new();
        for (f,e) in fields.iter().zip(&args[2..]){
            let w=match f{Field::Decimal=>2,Field::Hex=>4};
            if self.wide_hint(e)!=Some(w){return err("decimal requires known u16; hex requires known u32")}
            let slot=self.wide_alloc(w)?;self.wide_value(e,slot,w)?;slots.push(slot);
        }
        self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::BorrowMut,args[0].span());
        let mut slots=slots.into_iter();
        for p in parts{match p{
            Part::Bytes(b)=>self.fmt_literal(&b)?,
            Part::Field(Field::Decimal)=>self.fmt_decimal(slots.next().unwrap())?,
            Part::Field(Field::Hex)=>self.fmt_hex(slots.next().unwrap())?,
        }}
        self.next=saved;Ok(())
    }
}
