//! Restricted u8 language, lexical scopes, symbolic control flow and native PIC16 lowering.
use crate::{device as d, pic16::{Instruction as I, BitOp as B, ByteOp as O, LiteralOp as L, Dest}};
use syn::{BinOp, Expr, Item, Stmt, Lit, Pat, Type, FnArg, ReturnType, ItemFn};
use std::collections::BTreeMap;
use syn::spanned::Spanned;
fn located(message:String,span:proc_macro2::Span)->String{
    if message.starts_with("[line "){return message;}
    let p=span.start();format!("[line {}, col {}] {}",p.line,p.column+1,message)
}

mod aggregate;
mod iterator;
mod slice;
mod recursion;
mod globals;
mod volatile;
mod timer0;
mod freestanding;
mod methods;
mod traits;
mod devirtualize;
mod formatting;
mod frames;
mod bank_opt;
mod ranges;
mod retlw;
mod enumeration;
mod reference;
mod wide;
mod memory;
mod inference;
pub(crate) mod flow;
pub(crate) mod place;
pub(crate) mod dataflow;
pub(crate) mod source_flow;
use place::{Projection,PlaceType,AccessKind};
use aggregate::{Layout,FieldType};
use memory::MemoryLayout;

type R<T> = Result<T,String>;
// CEP-07A: typed boolean HIR. Byte operands retain the established native
// expression lowering; boolean values are canonical bytes (0 or 1).
enum BoolExpr<'a> {
    Literal(bool), Deref(&'a syn::ExprUnary), Load(Var,proc_macro2::Span), Field(Var,u8,u8,proc_macro2::Span), Not(Box<BoolExpr<'a>>),
    And(Box<BoolExpr<'a>>, Box<BoolExpr<'a>>),
    Or(Box<BoolExpr<'a>>, Box<BoolExpr<'a>>),
    Equal(Box<BoolExpr<'a>>, Box<BoolExpr<'a>>, bool),
    SliceEmpty(&'a syn::ExprMethodCall), Unsafe(&'a syn::ExprUnsafe), ByteComparison(&'a Expr), Call(&'a syn::ExprCall), Method(&'a syn::ExprMethodCall),
}
#[derive(Clone)]
struct Var { addr:u8, mutable:bool, layout:Layout, binding_id:usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scalar { Byte, Bool, Wide(u8) }
impl Scalar {
    fn layout(self)->Layout { match self { Self::Byte=>Layout::Byte, Self::Bool=>Layout::Bool, Self::Wide(w)=>Layout::Wide(w) } }
    fn width(self)->u8{match self{Self::Wide(w)=>wide::bytes(w),_=>1}}
    fn from_type(t:&Type)->Option<Self>{
        if is_u8(t){Some(Self::Byte)}
        else if let Some(w)=wide::width_of_type(t){Some(Self::Wide(w))}
        else if matches!(t,Type::Path(p) if p.qself.is_none()&&p.path.is_ident("bool")){Some(Self::Bool)}
        else{None}
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
enum Parameter{Value(Scalar),Reference(Scalar,bool),RecordReference(String,bool),SliceU16,DynReference(String,bool)}
impl Parameter{
    fn width(&self)->u8{match self{Self::Value(t)=>t.width(),Self::Reference(_,_)|Self::RecordReference(_,_)|Self::DynReference(_,_)=>1,Self::SliceU16=>2}}
    fn layout(&self)->Layout{match self{Self::Value(t)=>t.layout(),Self::Reference(t,m)=>Layout::ReferenceParam(*t,*m),Self::RecordReference(n,m)=>Layout::RecordReference(n.clone(),*m),Self::SliceU16=>Layout::SliceU16,Self::DynReference(n,m)=>Layout::DynReference(n.clone(),*m)}}
    fn from_type(t:&Type)->Option<Self>{
        if let Type::Reference(r)=t{
            if r.lifetime.is_some(){return None}
            if let Type::TraitObject(t)=&*r.elem{return devirtualize::trait_name(t).map(|n|Self::DynReference(n,r.mutability.is_some()))}
            if let Type::Slice(s)=&*r.elem{return if r.mutability.is_none()&&Scalar::from_type(&s.elem)==Some(Scalar::Wide(2)){Some(Self::SliceU16)}else{None}}
            if let Some(ty)=Scalar::from_type(&r.elem){return Some(Self::Reference(ty,r.mutability.is_some()))}
            if let Type::Path(p)=&*r.elem{if p.qself.is_none(){return p.path.get_ident().map(|n|Self::RecordReference(n.to_string(),r.mutability.is_some()))}}
            return None
        }
        Scalar::from_type(t).map(Self::Value)
    }
}
#[derive(Clone)]
struct Function { ast:ItemFn, params:Vec<(String,Parameter)>, returns:Option<Scalar> }
#[derive(Default)]
struct Compiler {
    device:d::Device, code:Vec<I>, scopes:Vec<BTreeMap<String,Var>>, next:u8, memory:MemoryLayout, timer2_isr:bool, timer0_isr:bool, uart_rx_isr:bool, uart_rx_leaf:bool, hal_claims:crate::hal::Claims,
    depth:u8, breaks:Vec<Vec<usize>>, loop_heads:Vec<usize>, records:BTreeMap<String,Vec<(String,FieldType)>>, tables:BTreeMap<String,Vec<u8>>, constants:BTreeMap<String,u8>, delays:Vec<usize>, high:u8,
    range_facts:BTreeMap<usize,ranges::Interval>,
    shared_tables:retlw::Tables,
    shared_tables_enabled:bool,
    frame_calls:Vec<(String,String,u8)>,
    unit_records:std::collections::BTreeSet<String>,
    fmt_sinks:std::collections::BTreeSet<String>,
    trait_contracts:traits::Traits,
    trait_impls:std::collections::BTreeSet<(String,String)>,
    functions:BTreeMap<String,Function>, calls:Vec<(usize,String)>, addresses:BTreeMap<String,usize>, edges:BTreeMap<String,Vec<String>>, current:String,
    bindings:Vec<flow::BindingInfo>,
    accesses:Vec<place::PlaceAccess>,
    has_record_moves:bool,
    loan_error:Option<String>,
    call_loans:Vec<reference::CallLoan>,
    enums:BTreeMap<String,enumeration::EnumDef>,
    return_context:Option<Option<Scalar>>,
    globals:BTreeMap<String,Var>,
    in_unsafe:bool,
    freestanding:bool,
    irq_snapshots:std::collections::BTreeSet<usize>,
    pointers:BTreeMap<String,volatile::Pointer>,
    volatile_imports:std::collections::BTreeSet<String>,
}
fn err<T>(s:&str)->R<T>{Err(s.into())}
fn ident(e:&Expr)->R<String>{
    if let Expr::Path(p)=e {
        if p.qself.is_none() && p.attrs.is_empty() {
            if let Some(i)=p.path.get_ident(){return Ok(i.to_string());}
        }
    }
    err("expected simple identifier")
}
fn number(e:&Expr)->R<u16>{
    if let Expr::Lit(l)=e {
        if l.attrs.is_empty() {
            if let Lit::Int(n)=&l.lit {
                if n.suffix().is_empty() || n.suffix()=="u8" {
                    return n.base10_parse::<u16>().map_err(|e|e.to_string());
                }
            }
        }
    }
    err("expected integer literal")
}
fn is_u8(t:&Type)->bool{matches!(t,Type::Path(p) if p.qself.is_none() && p.path.is_ident("u8"))}
impl Compiler{
    fn register(&self,e:&Expr)->R<u16>{
        let n=ident(e)?;
        if self.memory.leaf&&n!="PORTD"&&!(self.timer0_isr&&n=="PORTC")&&!(self.uart_rx_leaf&&n=="RCREG"){return Err(located("ISR leaf register not permitted for this source".into(),e.span()));}
        if self.uart_rx_isr&&!self.uart_rx_leaf&&n=="RCREG"{return Err(located("RCREG belongs to UART RX interrupt handler".into(),e.span()));}
        self.device.register(&n).ok_or_else(||located(format!("Register {n} unavailable on {}",self.device.id),e.span()))
    }
    fn emit(&mut self,i:I){self.code.push(i)}
    fn pos(&self)->usize{self.code.len()}
    fn jump(&mut self)->usize{let p=self.pos();self.emit(I::Nop);p}
    fn patch(&mut self,p:usize,to:usize)->R<()>{
        if to>=self.device.flash_words{return err("program exceeds target flash");}
        self.code[p]=I::Goto(to as u16);Ok(())
    }
    fn back(&mut self,to:usize)->R<()>{let p=self.jump();self.patch(p,to)}
    fn var(&self,n:&str)->R<Var>{
        let v=self.type_var(n)?;
        if self.is_global(&v)&&v.mutable{
            if self.timer2_isr||self.timer0_isr&&!self.memory.leaf{return err("interrupt-shared mutable static requires explicit atomic access")}
            if !self.in_unsafe{return err("mutable static access requires unsafe block")}
        }
        Ok(v)
    }
    fn alloc(&mut self)->R<u8>{
        let a=self.memory.allocation(self.next)?;self.next+=1;self.high=self.high.max(self.next);Ok(a)
    }
    fn hal_call(&mut self,c:&syn::ExprCall,name:&str,wants_value:bool)->R<()>{
        if self.device.id!="pic16f887"{return err("HAL currently supports PIC16F887 only");}
        if self.memory.leaf||self.timer2_isr||(self.timer0_isr&&!matches!(name,"hal_eeprom_read"|"hal_eeprom_write")){return err("HAL currently requires non-interrupt firmware (EEPROM also permits Timer0 foreground)");}
        if !c.attrs.is_empty()||crate::hal::value(name)!=wants_value{return err("HAL call argument or return mismatch");}
        if matches!(name,"hal_eeprom_read"|"hal_eeprom_write"){
            let write=name=="hal_eeprom_write";
            if c.args.len()!=if write{2}else{1}{return err("EEPROM argument count mismatch")}
            let address=number(&c.args[0])?;
            if address>255{return err("EEPROM address must be 0..255")}
            // Evaluate the data expression before touching EEPROM registers.
            // Save it in common scratch while waiting for any prior write.
            let slot=self.memory.scratch(self.depth)?;
            if write{self.expr(&c.args[1])?;self.emit(I::Movwf(slot));}
            self.bank(0x18c)?;
            let poll=self.pos();self.emit(I::Bit(B::Btfsc,0x0c,1));self.back(poll)?;
            self.bank(0x10d)?;self.byte(address)?;self.emit(I::Movwf(0x0d));
            if write{self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Movwf(0x0c));}
            self.bank(0x18c)?;self.emit(I::Bit(B::Bcf,0x0c,7)); // data, not Flash
            if !write{
                self.emit(I::Bit(B::Bsf,0x0c,0));
                self.bank(0x10c)?;self.emit(I::Byte(O::Movf,0x0c,Dest::W));self.bank(0)?;
                return Ok(())
            }
            // Save only the former GIE bit, not the mutable interrupt flags.
            self.emit(I::Byte(O::Movf,d::INTCON,Dest::W));self.emit(I::Movwf(slot));
            self.emit(I::Bit(B::Bcf,d::INTCON,7));
            self.emit(I::Bit(B::Bsf,0x0c,2)); // WREN
            self.emit(I::Literal(L::Movlw,0x55));self.emit(I::Movwf(0x0d));
            self.emit(I::Literal(L::Movlw,0xaa));self.emit(I::Movwf(0x0d));
            self.emit(I::Bit(B::Bsf,0x0c,1)); // WR: exact unlock adjacency
            self.emit(I::Bit(B::Bcf,0x0c,2));
            self.emit(I::Bit(B::Btfsc,slot,7));self.emit(I::Bit(B::Bsf,d::INTCON,7));
            let poll=self.pos();self.emit(I::Bit(B::Btfsc,0x0c,1));self.back(poll)?;
            self.bank(0)?;self.emit(I::Bit(B::Bcf,0x0d,4)); // consume EEIF
            return Ok(())
        }
        if name=="hal_gpio_write"{
            if c.args.len()!=2{return err("hal_gpio_write requires a literal port and a byte expression");}
            let port=number(&c.args[0]).map_err(|e|located(e,c.args[0].span()))?;
            let addr=crate::hal::gpio_port(port)?;
            self.hal_claims.claim(name,&[port])?;
            self.expr(&c.args[1])?;
            return self.write_reg(addr);
        }
        if matches!(name,"hal_uart_rx_enable"|"hal_uart_rx_recover"|"hal_uart_receive"){
            let receive=name=="hal_uart_receive";
            if c.args.len()!=if receive{2}else{0}{return err("UART RX argument count mismatch");}
            self.hal_claims.claim(name,&[])?;
            let base=self.next;
            let dest=if receive{
                let v=self.var(&ident(&c.args[0])?)?;
                if !v.mutable||!matches!(v.layout,Layout::Byte){return err("UART receive destination must be a mutable u8 variable");}
                self.observe(v.binding_id,Projection::Whole,PlaceType::U8,AccessKind::IntrinsicWrite,c.args[0].span());
                self.emit(I::Clrf(v.addr));Some(v.addr)
            }else{None};
            let mut invalid=Vec::new();
            // Require configure's normal 8N1 BRG16/BRGH mode. RXEN may
            // initially be clear for rx_enable. Ignore read-only status bits.
            self.read_reg(0x18)?;
            self.emit(I::Literal(L::Andlw,if name=="hal_uart_rx_enable"{0xe8}else{0xf8}));
            self.emit(I::Literal(L::Xorlw,if name=="hal_uart_rx_enable"{0x80}else{0x90}));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));invalid.push(self.jump());
            self.read_reg(0x98)?;
            self.emit(I::Literal(L::Andlw,0x7c));self.emit(I::Literal(L::Xorlw,0x24));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));invalid.push(self.jump());
            self.read_reg(0x187)?;
            self.emit(I::Literal(L::Andlw,0x1b));self.emit(I::Literal(L::Xorlw,8));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));invalid.push(self.jump());
            if let Some(dest)=dest{
                let polls=number(&c.args[1])?;
                if !(1..=255).contains(&polls){return err("UART RX poll limit must be 1..255");}
                let counter=self.alloc()?;
                self.byte(polls)?;self.emit(I::Movwf(counter));
                let poll=self.pos();
                self.emit(I::Bit(B::Btfsc,0x18,1));let overrun=self.jump();
                self.emit(I::Bit(B::Btfss,0x0c,5));let not_ready=self.jump();
                self.emit(I::Bit(B::Btfsc,0x18,1));let late_overrun=self.jump();
                // FERR refers to FIFO head before the consuming RCREG read.
                self.emit(I::Bit(B::Btfsc,0x18,2));let framing=self.jump();
                self.emit(I::Byte(O::Movf,0x1a,Dest::W));self.emit(I::Movwf(dest));
                self.byte(1)?;let ok=self.jump();
                self.patch(framing,self.pos())?;
                self.emit(I::Byte(O::Movf,0x1a,Dest::W)); // discard bad byte
                self.byte(2)?;let bad=self.jump();
                self.patch(overrun,self.pos())?;self.patch(late_overrun,self.pos())?;
                self.byte(3)?;let lost=self.jump();
                self.patch(not_ready,self.pos())?;
                self.emit(I::Byte(O::Decfsz,counter,Dest::F));self.back(poll)?;
                self.byte(0)?;let timeout=self.jump();
                let fail=self.pos();for p in invalid{self.patch(p,fail)?;}
                self.byte(4)?;
                let end=self.pos();for p in [ok,bad,lost,timeout]{self.patch(p,end)?;}
            }else{
                // Recovery cancels a pending frame; application must account
                // for data loss. Never silently read or drain RCREG.
                if name=="hal_uart_rx_recover"{self.emit(I::Bit(B::Bcf,0x18,4));}
                self.emit(I::Bit(B::Bsf,0x18,4));self.byte(1)?;let end=self.jump();
                let fail=self.pos();for p in invalid{self.patch(p,fail)?;}
                self.byte(0)?;self.patch(end,self.pos())?;
            }
            self.next=base;return Ok(())
        }
        if matches!(name,"hal_uart_send"|"hal_uart_flush"){
            let send=name=="hal_uart_send";
            if c.args.len()!=if send{2}else{1}{return err("UART send/flush argument count mismatch");}
            let arg=&c.args[if send{1}else{0}];
            let polls=number(arg).map_err(|e|located(e,arg.span()))?;
            if !(1..=255).contains(&polls){return err("UART poll limit must be 1..255");}
            self.hal_claims.claim(name,&[])?;
            let base=self.next;
            let data=if send{
                self.expr(&c.args[0])?;
                let a=self.alloc()?;self.emit(I::Movwf(a));Some(a)
            }else{None};
            let counter=self.alloc()?;
            // Fail if the expected TX-only asynchronous mode is not enabled.
            // All checks end in bank zero. No raw SFR changes may race the poll.
            let mut invalid=Vec::new();
            self.emit(I::Bit(B::Btfss,0x18,7));invalid.push(self.jump());
            self.read_reg(0x98)?;
            self.emit(I::Literal(L::Andlw,0x7c));self.emit(I::Literal(L::Xorlw,0x24));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));invalid.push(self.jump());
            self.read_reg(0x187)?;
            self.emit(I::Literal(L::Andlw,0x1b));self.emit(I::Literal(L::Xorlw,8));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));invalid.push(self.jump());
            self.byte(polls)?;self.emit(I::Movwf(counter));
            let poll=self.pos();
            // TXIF=1 means a free holding register, not wire completion.
            self.emit(I::Bit(B::Btfss,0x0c,4));let not_ready=self.jump();
            let mut not_idle=None;
            if !send{
                self.read_reg(0x98)?;
                self.emit(I::Literal(L::Andlw,2));
                self.emit(I::Bit(B::Btfsc,d::STATUS,2));not_idle=Some(self.jump());
            }
            if let Some(a)=data{
                self.emit(I::Byte(O::Movf,a,Dest::W));self.emit(I::Movwf(0x19));
                // Real TXIF can lag the TXREG write. Ensure at least two
                // subsequent instructions before another HAL readiness check.
                self.emit(I::Nop);self.emit(I::Nop);
            }
            self.byte(1)?;let end=self.jump();
            let retry=self.pos();
            self.patch(not_ready,retry)?;
            if let Some(p)=not_idle{self.patch(p,retry)?;}
            self.emit(I::Byte(O::Decfsz,counter,Dest::F));self.back(poll)?;
            let failure=self.pos();
            for p in invalid{self.patch(p,failure)?;}
            self.byte(0)?;self.patch(end,self.pos())?;
            self.next=base;
            return Ok(())
        }
        let args=c.args.iter().map(|a|number(a).map_err(|e|located(e,a.span()))).collect::<R<Vec<_>>>()?;
        if name=="hal_adc_sample"{
            let (setup,polls)=crate::hal::adc_prepare(&args)?;
            let base=self.next;
            let counter=self.alloc()?;
            self.code.extend(setup);
            self.byte(u16::from(polls))?;self.emit(I::Movwf(counter));
            self.emit(I::Bit(B::Bsf,0x1f,1)); // GO
            let poll=self.pos();
            self.emit(I::Bit(B::Btfss,0x1f,1));let completed=self.jump();
            self.emit(I::Byte(O::Decfsz,counter,Dest::F));self.back(poll)?;
            // Timeout path and failed completion both invalidate ADIF.
            let failure=self.pos();
            self.emit(I::Clrf(0x1f));self.emit(I::Bit(B::Bcf,0x0c,6));
            self.byte(0)?;let end=self.jump();
            self.patch(completed,self.pos())?;
            self.emit(I::Bit(B::Btfss,0x0c,6));self.back(failure)?;
            self.byte(1)?;
            self.patch(end,self.pos())?;
            self.next=base;
            return Ok(())
        }
        if matches!(name,"hal_adc_result_low"|"hal_adc_result_high"){
            if !args.is_empty(){return err("ADC result read expects no arguments");}
            self.byte(0)?;
            self.emit(I::Bit(B::Btfsc,0x1f,1));let busy=self.jump();
            self.emit(I::Bit(B::Btfss,0x0c,6));let invalid=self.jump();
            self.read_reg(if name=="hal_adc_result_low"{0x9e}else{0x1e})?;
            self.patch(busy,self.pos())?;self.patch(invalid,self.pos())?;
            return Ok(())
        }
        let code=crate::hal::plan(name,&args)?;
        self.hal_claims.claim(name,&args)?;
        self.code.extend(code);Ok(())
    }
    fn scalar_value(&mut self,e:&Expr,ty:Scalar)->R<()>{
        match ty { Scalar::Byte=>self.expr(e), Scalar::Bool=>self.bool_value(e),Scalar::Wide(_)=>err("wide result requires a destination") }
    }
    fn user_call(&mut self,c:&syn::ExprCall,wants_value:Option<Scalar>)->R<()>{
        self.user_call_into(c,wants_value,None)
    }
    fn user_call_into(&mut self,c:&syn::ExprCall,wants_value:Option<Scalar>,destination:Option<u8>)->R<()>{
        if !c.attrs.is_empty(){return err("call attributes unsupported");}
        if self.memory.leaf&&(self.timer0_isr||self.uart_rx_leaf||self.freestanding){
            return err("ISR leaf permits only declared Timer2 helpers")
        }
        let name=ident(&c.func)?;
        let f=self.functions.get(&name).cloned().ok_or_else(||format!("unknown function {name}"))?;
        let args:Vec<_>=c.args.iter().cloned().collect();
        self.call_function(name,f,&args,wants_value,destination)
    }
    fn call_function(&mut self,name:String,f:Function,args:&[Expr],wants_value:Option<Scalar>,destination:Option<u8>)->R<()>{
        if self.memory.leaf&&(self.timer0_isr||self.uart_rx_leaf||self.freestanding||!self.functions.contains_key(&name)||!irq_helper_signature(&f)||destination.is_some()){
            return err("ISR leaf permits only declared Timer2 byte/unit helpers")
        }
        if f.returns!=wants_value || args.len()!=f.params.len(){return err("function argument or return type mismatch");}
        let wide_return=match wants_value{Some(Scalar::Wide(w))=>Some(w),_=>None};
        if wide_return.is_some()!=destination.is_some(){return err("invalid wide return destination");}
        let arg_bytes:u8=f.params.iter().map(|(_,t)|t.width()).sum();
        if arg_bytes>self.memory.scratch_len{return err("function argument bytes exceed ABI scratch budget");}
        // Common scratch belongs to the currently evaluating expression, not the callee.
        // Spill live bytes into this caller's statically disjoint frame BEFORE argument
        // evaluation; nested argument calls may also clobber common scratch.
        let live=self.depth;
        let spill_base=self.next;
        for i in 0..live{
            let slot=self.alloc()?;
            self.emit(I::Byte(O::Movf,self.memory.scratch(i)?,Dest::W));self.emit(I::Movwf(slot));
        }
        self.depth=0;
        let loan_base=self.call_loans.len();
        if arg_bytes<=1 {
            if let Some(a)=args.first(){match &f.params[0].1{Parameter::Value(t)=>self.scalar_value(a,*t)?,Parameter::Reference(t,m)=>self.reference_argument(a,*t,*m)?,Parameter::RecordReference(n,m)=>self.record_argument(a,n,*m)?,Parameter::SliceU16=>return err("slice requires multi-byte ABI"),Parameter::DynReference(n,m)=>self.dyn_argument(a,n,*m)?,}}
        }else{
            // Caller-owned temporaries survive nested calls while later arguments evaluate.
            let base=self.next;
            for (arg,(_,ty)) in args.iter().zip(&f.params) {
                match ty{
                    Parameter::SliceU16=>{let slot=self.wide_alloc(2)?;self.slice_argument(arg,slot)?;}
                    Parameter::Value(Scalar::Wide(w))=>{let slot=self.wide_alloc(*w)?;self.wide_value(arg,slot,*w)?;}
                    other=>{match other{Parameter::Value(t)=>self.scalar_value(arg,*t)?,Parameter::Reference(t,m)=>self.reference_argument(arg,*t,*m)?,Parameter::RecordReference(n,m)=>self.record_argument(arg,n,*m)?,Parameter::SliceU16=>unreachable!(),Parameter::DynReference(n,m)=>self.dyn_argument(arg,n,*m)?,}let slot=self.alloc()?;self.emit(I::Movwf(slot));}
                }
            }
            for index in 0..arg_bytes {
                self.emit(I::Byte(O::Movf,base+index,Dest::W));self.emit(I::Movwf(self.memory.scratch(index)?));
            }
            self.next=base;
        }
        self.call_loans.truncate(loan_base);
        self.frame_calls.push((self.current.clone(),name.clone(),self.next));
        let p=self.pos();self.emit(I::Nop);self.calls.push((p,name.clone()));
        self.edges.entry(self.current.clone()).or_default().push(name);
        // Callee result in W. The selected memory layout supplies the
        // private temporary (foreground 0x72, ISR 0x68). No calls intervene
        // between the save and reload.
        if let (Some(w),Some(to))=(wide_return,destination){
            // Capture all return bytes before restoring caller scratch.
            for i in 0..wide::bytes(w){
                self.emit(I::Byte(O::Movf,self.memory.scratch(i)?,Dest::W));self.emit(I::Movwf(to+i));
            }
            for i in 0..live{
                self.emit(I::Byte(O::Movf,spill_base+i,Dest::W));self.emit(I::Movwf(self.memory.scratch(i)?));
            }
        }else if live>0{
            self.emit(I::Movwf(self.memory.temp));
            for i in 0..live{
                self.emit(I::Byte(O::Movf,spill_base+i,Dest::W));self.emit(I::Movwf(self.memory.scratch(i)?));
            }
            self.emit(I::Byte(O::Movf,self.memory.temp,Dest::W));
        }
        self.next=spill_base;self.depth=live;Ok(())
    }
    fn observe(&mut self,binding:usize,projection:Projection,ty:PlaceType,kind:AccessKind,span:proc_macro2::Span){
        if self.loan_error.is_none(){
            let p=place::Place{binding,projection:projection.clone()};
            if let Err(e)=self.check_loan(&p,kind!=AccessKind::CopyRead){self.loan_error=Some(located(e,span));}
        }
        self.observe_raw(binding,projection,ty,kind,span);
    }
    fn observe_raw(&mut self,binding:usize,projection:Projection,ty:PlaceType,kind:AccessKind,span:proc_macro2::Span){
        let p=span.start();
        self.accesses.push(place::PlaceAccess{place:place::Place{binding,projection},ty,kind,line:p.line,column:p.column+1,symbolic_pc:self.pos()});
    }
    fn enter(&mut self){self.scopes.push(BTreeMap::new());}
    fn bind(&mut self,name:String,addr:u8,mutable:bool,layout:Layout,parameter:bool,span:proc_macro2::Span){
        if self.globals.contains_key(&name)||self.pointers.contains_key(&name)||self.volatile_imports.contains(&name)||self.unit_records.contains(&name){self.loan_error=Some(located("local cannot shadow scalar static".into(),span));}
        let id=self.bindings.len();
        let p=span.start();
        self.bindings.push(flow::BindingInfo{id,function:self.current.clone(),name:name.clone(),
            layout:flow::BindingLayout::from(&layout),mutable,parameter,line:p.line,column:p.column+1,
            bank_zero_address:addr,storage_begin:self.code.len(),lexical_end:None});
        let ty=match &layout{Layout::Byte=>PlaceType::U8,Layout::Bool=>PlaceType::Bool,Layout::Wide(w)=>wide::wide_place(*w),Layout::Reference(_)|Layout::ReferenceParam(_,_)|Layout::RecordReference(_,_)|Layout::SliceU16|Layout::DynReference(_,_)=>PlaceType::Reference,_=>PlaceType::Aggregate};
        self.observe(id,Projection::Whole,ty,AccessKind::Initialize,span);
        self.scopes.last_mut().unwrap().insert(name,Var{addr,mutable,layout,binding_id:id});
    }
    fn leave(&mut self){
        let scope=self.scopes.pop().unwrap();
        let end=self.pos();
        for v in scope.values(){self.bindings[v.binding_id].lexical_end=Some(end);}
        let count=scope.values().map(|v|v.layout.width()).sum::<u8>();
        self.next-=count;
    }
    fn bank(&mut self,a:u16)->R<()>{self.code.extend(d::bank_select(a)?);Ok(())}
    fn write_reg(&mut self,a:u16)->R<()>{self.bank(a)?;self.emit(I::Movwf(d::file(a)));self.bank(0)}
    fn read_reg(&mut self,a:u16)->R<()>{self.bank(a)?;self.emit(I::Byte(O::Movf,d::file(a),Dest::W));self.bank(0)}
    fn byte(&mut self,n:u16)->R<()>{
        if n>255{return err("u8 literal out of range");}
        self.emit(I::Literal(L::Movlw,n as u8));Ok(())
    }
    // left operand saved in common RAM; right operand ends in W.
    fn operands(&mut self,a:&Expr,b:&Expr)->R<u8>{
        self.expr(a)?;
        let slot=self.memory.scratch(self.depth)?;
        self.emit(I::Movwf(slot));self.depth+=1;
        self.expr(b)?;self.depth-=1;Ok(slot)
    }
    fn expr(&mut self,e:&Expr)->R<()>{self.expr_inner(e).map_err(|error|located(error,e.span()))}
    fn lookup_table(&mut self,index:&syn::ExprIndex)->R<()> {
        if self.memory.leaf{return err("ISR leaf cannot index arrays or tables");}
        if let Expr::Field(f)=&*index.expr{return self.record_array_access(f,&index.index,Scalar::Byte,None,false)}
        let name=ident(&index.expr)?;
        if let Ok(v)=self.var(&name){return self.array_access(v,&index.index,None)}
        let table=self.tables.get(&name).cloned().ok_or("expected a constant byte table")?;
        if let Ok(i)=wide::index_literal(&index.index){
            return self.byte(*table.get(i as usize).ok_or("constant table index out of bounds")? as u16);
        }
        self.index_byte(&index.index)?;
        if self.shared_tables_enabled&&(4..=64).contains(&table.len()){
            let proven=self.table_index_proven(&index.index,table.len());
            self.shared_tables.lower(&mut self.code,table,proven);return Ok(())
        }
        let slot=self.alloc()?;
        self.emit(I::Movwf(slot));
        let mut exits=Vec::new();
        for (i,byte) in table.into_iter().enumerate(){
            self.emit(I::Byte(O::Movf,slot,Dest::W));self.emit(I::Literal(L::Xorlw,i as u8));
            self.emit(I::Bit(B::Btfss,d::STATUS,2));
            let miss=self.jump(); self.byte(byte as u16)?;exits.push(self.jump());
            self.patch(miss,self.pos())?;
        }
        // A dynamic bounds violation stops here, without reading unrelated RAM.
        self.back(self.pos())?;
        for exit in exits{self.patch(exit,self.pos())?;}
        self.next=slot;
        Ok(())
    }
    fn expr_inner(&mut self,e:&Expr)->R<()>{
        match e {
            Expr::Field(e)=>{let (v,offset,i,ty)=self.field(e)?;if ty!=Scalar::Byte{return err("expected u8 record field")}self.observe(v.binding_id,Projection::Field(i),PlaceType::U8,AccessKind::CopyRead,e.span());self.record_read_byte(&v,offset);Ok(())}
            Expr::Index(index)=>self.lookup_table(index),
            Expr::Match(m)=>self.enum_match(m,enumeration::MatchResult::Byte),
            Expr::Cast(c)=>self.wide_cast_byte(c),
            Expr::Lit(_)=>self.byte(number(e)?),
            Expr::Path(_)=>{let name=ident(e)?;if let Ok(v)=self.var(&name){if !matches!(v.layout,Layout::Byte){return err("select a byte element or field");}self.observe(v.binding_id,Projection::Whole,PlaceType::U8,AccessKind::CopyRead,e.span());self.emit(I::Byte(O::Movf,v.addr,Dest::W));Ok(())}else if let Some(&n)=self.constants.get(&name){self.byte(n as u16)}else{Err(format!("unknown variable {name}"))}}
            Expr::Paren(p)=>self.expr(&p.expr),
            Expr::Unsafe(b)=>{let tail=globals::unsafe_tail(b)?;self.with_unsafe(|c|c.expr(tail))},
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>{self.deref_read(&u.expr,Scalar::Byte,e.span(),None)},
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>{self.expr(&u.expr)?;self.emit(I::Literal(L::Xorlw,255));Ok(())}
            Expr::Binary(b)=>{
                if matches!(b.op,BinOp::Shl(_)|BinOp::Shr(_)){
                    if self.wide_hint(&b.left).is_some(){return err("byte shift requires u8 operand")}
                    let n=number(&b.right)?;
                    if n>=8{return err("byte shift count out of range")}
                    self.expr(&b.left)?;
                    if n==0{return Ok(())}
                    let slot=self.memory.scratch(self.depth)?;
                    let left=matches!(b.op,BinOp::Shl(_));
                    self.emit(I::Movwf(slot));
                    if n==4{
                        self.emit(I::Byte(O::Swapf,slot,Dest::W));
                        self.emit(I::Literal(L::Andlw,if left{0xf0}else{0x0f}));
                    }else{
                        for _ in 0..n{
                            self.emit(I::Bit(B::Bcf,d::STATUS,0));
                            self.emit(I::Byte(if left{O::Rlf}else{O::Rrf},slot,Dest::F));
                        }
                        self.emit(I::Byte(O::Movf,slot,Dest::W));
                    }
                    return Ok(())
                }
                if matches!(b.op,BinOp::Add(_)|BinOp::Sub(_)){
                    if self.memory.leaf{return err("checked arithmetic unsupported in ISR leaf")}
                    let add=matches!(b.op,BinOp::Add(_));
                    let proven=self.checked_byte_proven(b);
                    if !self.memory.leaf&&(add||proven)&&number(&b.right).is_ok_and(|k|k<=255){
                        let k=number(&b.right)? as u8;
                        self.expr(&b.left)?;
                        self.emit(I::Literal(L::Addlw,if add{k}else{0u8.wrapping_sub(k)}));
                    }else{
                        let f=self.operands(&b.left,&b.right)?;
                        self.emit(I::Byte(if add{O::Addwf}else{O::Subwf},f,Dest::W));
                    }
                    if proven{return Ok(())}
                    // Carry means addition overflow; cleared carry means subtraction underflow.
                    // A distinct fault block avoids entering a relocated skip/branch pair.
                    self.emit(I::Bit(if add{B::Btfsc}else{B::Btfss},d::STATUS,0));
                    let fault=self.jump();let done=self.jump();
                    self.patch(fault,self.pos())?;self.back(self.pos())?;self.patch(done,self.pos())?;
                    return Ok(())
                }
                let op=match b.op{BinOp::BitAnd(_)=>O::Andwf,BinOp::BitOr(_)=>O::Iorwf,BinOp::BitXor(_)=>O::Xorwf,
                    _=>return err("use wrapping_add/wrapping_sub for arithmetic; comparisons only in conditions")};
                // Literal bitwise operands need no common scratch spill.
                if self.freestanding{
                    if let Ok(k)=number(&b.right){
                        if k<=255{
                            self.expr(&b.left)?;
                            self.emit(I::Literal(match op{O::Andwf=>L::Andlw,O::Iorwf=>L::Iorlw,O::Xorwf=>L::Xorlw,_=>unreachable!()},k as u8));
                            return Ok(())
                        }
                    }
                }
                let f=self.operands(&b.left,&b.right)?;self.emit(I::Byte(op,f,Dest::W));Ok(())
            }
            Expr::MethodCall(m) if self.method_record(m).is_some()=>self.method_call(m,Some(Scalar::Byte),None),
            Expr::MethodCall(m)=>{
                if m.args.len()!=1 || m.turbofish.is_some() || !m.attrs.is_empty(){return err("expected one argument to u8 wrapping method");}
                let op=match m.method.to_string().as_str(){"wrapping_add"=>O::Addwf,"wrapping_sub"=>O::Subwf,_=>return err("unsupported method")};
                if !self.memory.leaf{
                    if let Ok(k)=number(&m.args[0]){
                        if k<=255{
                            self.expr(&m.receiver)?;
                            self.emit(I::Literal(L::Addlw,if op==O::Addwf{k as u8}else{0u8.wrapping_sub(k as u8)}));
                            return Ok(())
                        }
                    }
                }
                let f=self.operands(&m.receiver,&m.args[0])?;self.emit(I::Byte(op,f,Dest::W));Ok(())
            }
            Expr::Call(c) if volatile::call_name(&c.func).ok().as_deref()==Some("read_volatile")=>self.volatile_read(c,Scalar::Byte,None),
            Expr::Call(c) if ident(&c.func)?=="read_reg" && c.args.len()==1 && c.attrs.is_empty()=>self.read_reg(self.register(&c.args[0])?),
            Expr::Call(c) if ident(&c.func)?=="atomic_read_u8"=>self.atomic_byte(c,false),
            Expr::Call(c) if ident(&c.func)?=="atomic_exchange_u8"=>self.atomic_exchange_byte(c),
            Expr::Call(c) if ident(&c.func)?=="shared_read_or_zero"=>self.shared_index(c,false),
            Expr::Call(c) if crate::hal::known(&ident(&c.func)?)=>self.hal_call(c,&ident(&c.func)?,true),
            Expr::Call(c)=>self.user_call(c,Some(Scalar::Byte)),
            _=>err("unsupported u8 expression"),
        }
    }
    // Recognize the syntactic forms whose result type is bool, not u8.
    fn bool_shape(&self,e:&Expr)->bool{
        match e {
            Expr::Lit(l)=>matches!(l.lit,Lit::Bool(_)),
            Expr::Path(_)=>ident(e).ok().and_then(|n|self.type_var(&n).ok()).map_or(false,|v|matches!(v.layout,Layout::Bool)),
            Expr::Field(f)=>self.field(f).map_or(false,|(_,_,_,ty)|ty==Scalar::Bool),
            Expr::Paren(p)=>self.bool_shape(&p.expr),
            Expr::Unsafe(b)=>globals::unsafe_tail(b).map_or(false,|e|self.bool_shape(e)),
            Expr::Call(c)=>ident(&c.func).ok().and_then(|n|self.functions.get(&n)).map_or(false,|f|f.returns==Some(Scalar::Bool)),
            Expr::MethodCall(m) if m.method=="is_empty"&&self.is_slice(&m.receiver)=>true,
            Expr::MethodCall(m) if self.method_record(m).is_some()=>self.method_signature(m).map_or(false,|(_,f)|f.returns==Some(Scalar::Bool)),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>self.deref_loan(&u.expr).map_or(false,|(_,l)|l.ty==Scalar::Bool),
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>self.bool_shape(&u.expr),
            Expr::Binary(b)=>matches!(b.op,BinOp::Eq(_)|BinOp::Ne(_)|BinOp::Lt(_)|BinOp::Le(_)|BinOp::Gt(_)|BinOp::Ge(_)|BinOp::And(_)|BinOp::Or(_)),
            _=>false,
        }
    }
    fn bool_ir<'a>(&self,e:&'a Expr)->R<BoolExpr<'a>>{
        let result=match e {
            Expr::Lit(l)=>match &l.lit { Lit::Bool(b)=>Ok(BoolExpr::Literal(b.value)),_=>err("expected bool, found non-boolean literal") },
            Expr::Path(_)=>{let v=self.var(&ident(e)?)?;if matches!(v.layout,Layout::Bool){Ok(BoolExpr::Load(v,e.span()))}else{err("expected bool binding")}},
            Expr::Field(f)=>{let (v,offset,i,ty)=self.field(f)?;if ty!=Scalar::Bool{return err("expected bool field")}Ok(BoolExpr::Field(v,offset,i,e.span()))},
            Expr::Paren(p)=>self.bool_ir(&p.expr),
            Expr::Unsafe(b)=>{globals::unsafe_tail(b)?;Ok(BoolExpr::Unsafe(b))},
            Expr::MethodCall(m) if m.method=="is_empty"&&self.is_slice(&m.receiver)=>Ok(BoolExpr::SliceEmpty(m)),
            Expr::MethodCall(m) if self.method_record(m).is_some()=>{let (_,f)=self.method_signature(m)?;if f.returns==Some(Scalar::Bool)&&f.params.len()==m.args.len()+1{Ok(BoolExpr::Method(m))}else{err("method argument count or bool return type mismatch")}},
            Expr::Call(c)=>{
                let name=ident(&c.func)?;
                let f=self.functions.get(&name).ok_or_else(||format!("unknown boolean function {name}"))?;
                if f.returns==Some(Scalar::Bool)&&f.params.len()==c.args.len(){Ok(BoolExpr::Call(c))}
                else{err("function argument count or bool return type mismatch")}
            },
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>{if self.deref_loan(&u.expr)?.1.ty!=Scalar::Bool{return err("expected bool reference")}Ok(BoolExpr::Deref(u))},
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>Ok(BoolExpr::Not(Box::new(self.bool_ir(&u.expr)?))),
            Expr::Binary(b)=>{
                match b.op{
                    BinOp::And(_)=>Ok(BoolExpr::And(Box::new(self.bool_ir(&b.left)?),Box::new(self.bool_ir(&b.right)?))),
                    BinOp::Or(_)=>Ok(BoolExpr::Or(Box::new(self.bool_ir(&b.left)?),Box::new(self.bool_ir(&b.right)?))),
                    BinOp::Eq(_)|BinOp::Ne(_) if self.bool_shape(&b.left)||self.bool_shape(&b.right)=>{
                        Ok(BoolExpr::Equal(Box::new(self.bool_ir(&b.left)?),Box::new(self.bool_ir(&b.right)?),matches!(b.op,BinOp::Eq(_))))
                    }
                    BinOp::Eq(_)|BinOp::Ne(_)|BinOp::Lt(_)|BinOp::Le(_)|BinOp::Gt(_)|BinOp::Ge(_)=>{
                        if self.bool_shape(&b.left)||self.bool_shape(&b.right){err("ordered comparison currently requires u8 operands")}else{Ok(BoolExpr::ByteComparison(e))}
                    }
                    _=>err("unsupported bool operator"),
                }
            }
            _=>err("expected bool expression"),
        };
        result.map_err(|message|located(message,e.span()))
    }
    fn materialize_condition(&mut self,no:usize)->R<()>{
        self.byte(1)?;let end=self.jump();self.patch(no,self.pos())?;
        self.byte(0)?;self.patch(end,self.pos())
    }
    fn emit_bool(&mut self,e:&BoolExpr<'_>)->R<()>{
        match e{
            BoolExpr::Literal(v)=>self.byte(if *v{1}else{0}),
            BoolExpr::Deref(u)=>{self.deref_read(&u.expr,Scalar::Bool,u.span(),None)},
            BoolExpr::Load(v,span)=>{self.observe(v.binding_id,Projection::Whole,PlaceType::Bool,AccessKind::CopyRead,*span);self.emit(I::Byte(O::Movf,v.addr,Dest::W));Ok(())}
            BoolExpr::Field(v,offset,i,span)=>{self.observe(v.binding_id,Projection::Field(*i),PlaceType::Bool,AccessKind::CopyRead,*span);self.record_read_byte(v,*offset);Ok(())},
            BoolExpr::Unsafe(b)=>{let e=globals::unsafe_tail(b)?;self.with_unsafe(|c|c.bool_value(e))},
            BoolExpr::SliceEmpty(m)=>self.slice_empty(m),
            BoolExpr::Call(c)=>self.user_call(c,Some(Scalar::Bool)),
            BoolExpr::Method(m)=>self.method_call(m,Some(Scalar::Bool),None),
            BoolExpr::Not(inner)=>{self.emit_bool(inner)?;self.emit(I::Literal(L::Xorlw,1));Ok(())}
            BoolExpr::And(left,right)|BoolExpr::Or(left,right)=>{
                self.emit_bool(left)?;
                self.emit(I::Literal(L::Xorlw,0));
                let skip=if matches!(e,BoolExpr::And(_, _)){B::Btfsc}else{B::Btfss};
                self.emit(I::Bit(skip,d::STATUS,2));let end=self.jump();
                self.emit_bool(right)?;self.patch(end,self.pos())
            }
            BoolExpr::Equal(left,right,equal)=>{
                self.emit_bool(left)?;let saved_next=self.next;let slot=self.alloc()?;self.emit(I::Movwf(slot));
                self.emit_bool(right)?;self.emit(I::Byte(O::Xorwf,slot,Dest::W));self.next=saved_next;
                self.emit(I::Bit(if *equal{B::Btfss}else{B::Btfsc},d::STATUS,2));let no=self.jump();
                self.materialize_condition(no)
            }
            BoolExpr::ByteComparison(expr)=>{let no=self.byte_condition(expr)?;self.materialize_condition(no)}
        }
    }
    fn bool_value(&mut self,e:&Expr)->R<()>{
        let ir=self.bool_ir(e)?;self.emit_bool(&ir).map_err(|message|located(message,e.span()))
    }
    // Preserve existing direct comparison lowering and HEX for old programs.
    fn condition(&mut self,e:&Expr)->R<usize>{
        let ir=self.bool_ir(e)?;
        match &ir{
            BoolExpr::Literal(_)|BoolExpr::ByteComparison(_)=>self.byte_condition(e),
            _=>{
                self.emit_bool(&ir)?;
                self.emit(I::Literal(L::Xorlw,0));self.emit(I::Bit(B::Btfsc,d::STATUS,2));Ok(self.jump())
            }
        }
    }
    // Emit a branch taken only when a literal or byte comparison is false.
    fn byte_condition(&mut self,e:&Expr)->R<usize>{
        if let Expr::Paren(p)=e{return self.byte_condition(&p.expr);}
        if let Expr::Lit(l)=e {
            if let Lit::Bool(b)=&l.lit{
                if b.value {
                    // always skip false branch by setting Z from MOVF of known zero using XORLW
                    self.emit(I::Literal(L::Movlw,0));self.emit(I::Literal(L::Xorlw,0));
                    self.emit(I::Bit(B::Btfss,d::STATUS,2));return Ok(self.jump());
                }
                return Ok(self.jump());
            }
        }
        let Expr::Binary(b)=e else{return err("condition requires ==, !=, <, >, <=, >= or boolean literal");};
        if let Some(w)=self.wide_hint(&b.left).or_else(||self.wide_hint(&b.right)){return self.wide_comparison(b,w)}
        // SUBLW k computes k-W; its carry means W<=k.
        // For strict < and >=, use k-1, except zero (legacy path).
        // The nonliteral operand is evaluated once, even at boundaries.
        if !self.memory.leaf{
            if let Ok(k)=number(&b.right){
                if k<=255{
                    let plan=match b.op{
                        BinOp::Eq(_)=>Some((L::Xorlw,k,2,B::Btfss)),
                        BinOp::Ne(_)=>Some((L::Xorlw,k,2,B::Btfsc)),
                        BinOp::Lt(_) if k>0=>Some((L::Sublw,k-1,0,B::Btfss)),
                        BinOp::Ge(_) if k>0=>Some((L::Sublw,k-1,0,B::Btfsc)),
                        BinOp::Gt(_)=>Some((L::Sublw,k,0,B::Btfsc)),
                        BinOp::Le(_)=>Some((L::Sublw,k,0,B::Btfss)),
                        _=>None,
                    };
                    if let Some((op,k,bit,skip))=plan{
                        self.expr(&b.left)?;self.emit(I::Literal(op,k as u8));
                        self.emit(I::Bit(skip,d::STATUS,bit));return Ok(self.jump())
                    }
                }
            }
        }
        let (op,bit,skip)=match b.op{
            BinOp::Eq(_)=>(O::Xorwf,2,B::Btfss),BinOp::Ne(_)=>(O::Xorwf,2,B::Btfsc),
            BinOp::Lt(_)=>(O::Subwf,0,B::Btfsc),BinOp::Ge(_)=>(O::Subwf,0,B::Btfss),
            BinOp::Gt(_)=>(O::Subwf,0,B::Btfsc),BinOp::Le(_)=>(O::Subwf,0,B::Btfss),
            _=>return err("unsupported comparison; use == != < > <= >=")
        };
        let f=self.operands(&b.left,&b.right)?;
        if matches!(b.op,BinOp::Gt(_)|BinOp::Le(_)){self.emit(I::Movwf(self.memory.temp));self.emit(I::Byte(O::Movf,f,Dest::W));self.emit(I::Byte(op,self.memory.temp,Dest::W));}else{self.emit(I::Byte(op,f,Dest::W));}
        self.emit(I::Bit(skip,d::STATUS,bit));Ok(self.jump())
    }
    fn block(&mut self,b:&syn::Block)->R<()>{
        self.enter();for s in &b.stmts{self.stmt(s)?;}self.leave();Ok(())
    }
    fn delay(&mut self,n:u16)->R<()>{
        if self.memory.leaf{return err("ISR leaf cannot delay");}
        if n==0 || n>1000{return err("delay_ms requires 1..=1000");}
        let mut left=n;
        while left>0{
            let count=left.min(250);left-=count;
            self.byte(count)?;self.emit(I::Movwf(0x71));
            let p=self.pos();self.delays.push(p);self.emit(I::Nop);
            self.emit(I::Byte(O::Decfsz,0x71,Dest::F));self.back(p)?;
        }Ok(())
    }
    fn stmt(&mut self,s:&Stmt)->R<()>{self.stmt_inner(s).map_err(|e|located(e,s.span()))}
    fn stmt_inner(&mut self,s:&Stmt)->R<()>{
        match s{
            Stmt::Local(l)=>{
                if !l.attrs.is_empty(){return err("local attributes unsupported");}
                let (p,ty)=match &l.pat{Pat::Type(t)=>(&*t.pat,Some(&*t.ty)),other=>(other,None)};
                let init=l.init.as_ref().ok_or("initializer required")?;
                if init.diverge.is_some(){return err("let-else unsupported");}
                if matches!(p,Pat::Wild(w) if w.attrs.is_empty())&&ty.is_none(){
                    if let Expr::Macro(m)=&*init.expr{if m.attrs.is_empty(){return self.fmt_writeln(&m.mac)}}
                    return err("wildcard initializer requires supported writeln")
                }
                if let Expr::Reference(r)=&*init.expr{
                    let Pat::Ident(p)=p else{return err("expected simple reference binding")};
                    if p.by_ref.is_some()||p.subpat.is_some()||p.mutability.is_some()||!p.attrs.is_empty(){return err("reference binding must be immutable and simple")}
                    let n=p.ident.to_string();
                    if self.scopes.last().unwrap().contains_key(&n){return err("same-scope shadowing unsupported")}
                    return self.bind_loan(n,ty,r,p.ident.span())
                }
                let layout=match ty{
                    Some(ty)=>self.local_layout(ty)?,
                    None=>if let Some(def)=self.enum_hint(&init.expr){Layout::Enum(def)}else{match &*init.expr{
                        Expr::Struct(s)=>{let name=s.path.get_ident().ok_or("expected named record initializer")?.to_string();let fields=self.records.get(&name).ok_or("unknown record type")?;Layout::Record(name,fields.clone())}
                        Expr::Path(_)=>{let name=ident(&init.expr)?;if self.unit_records.contains(&name){Layout::Record(name,vec![])}else{match self.var(&name){Ok(v)=>v.layout,Err(_)=>self.infer_local(&init.expr)?.layout()}}}
                        Expr::Repeat(a)=>{let len=number(&a.len)?;let t=self.array_repeat_type(&a.expr)?;if len==0||len>64/u16::from(t.width()){return err("inferred repeat array exceeds layout budget")}match t{Scalar::Byte=>Layout::Array(len as u8),Scalar::Wide(w)=>Layout::WideArray(len as u8,w),_=>return err("unsupported inferred repeat element")}}
                        _=>if let Some(w)=self.wide_hint(&init.expr){Layout::Wide(w)}else{self.infer_local(&init.expr)?.layout()},
                    }},
                };
                if matches!(layout,Layout::Reference(_)|Layout::ReferenceParam(_, _)|Layout::RecordReference(_, _)|Layout::SliceU16|Layout::DynReference(_, _)){return err("reference copying, moving or reassignment unsupported")}
                if self.memory.leaf&&!matches!(layout,Layout::Byte){return err("ISR leaf supports byte locals only");}
                let Pat::Ident(p)=p else{return err("expected simple local binding");};
                if p.by_ref.is_some() || p.subpat.is_some() || !p.attrs.is_empty(){return err("unsupported binding");}
                let n=p.ident.to_string();
                if self.scopes.last().unwrap().contains_key(&n){return err("same-scope shadowing unsupported");}
                let addr=if let Layout::Wide(w)=layout{let addr=self.wide_alloc(w)?;self.wide_value(&init.expr,addr,w)?;addr}else if matches!(layout,Layout::Byte|Layout::Bool){if matches!(layout,Layout::Bool){self.bool_value(&init.expr)?;}else{self.expr(&init.expr)?;}let addr=self.alloc()?;self.emit(I::Movwf(addr));addr}else{self.init_aggregate(&layout,&init.expr)?};
                let snapshot=self.memory.leaf&&self.freestanding&&!p.mutability.is_some()&&self.is_intcon_snapshot(&init.expr);
                let id=self.bindings.len();self.bind(n,addr,p.mutability.is_some(),layout,false,p.ident.span());
                if snapshot{self.irq_snapshots.insert(id);}
                Ok(())
            }
            Stmt::Expr(e,_)=>self.statement_expr(e),
            _=>err("unsupported statement"),
        }
    }
    fn return_value(&mut self,e:&Expr,ty:Scalar)->R<()>{
        if let Scalar::Wide(w)=ty{
            let saved=self.next;let result=self.wide_alloc(w)?;self.wide_value(e,result,w)?;
            for i in 0..wide::bytes(w){self.emit(I::Byte(O::Movf,result+i,Dest::W));self.emit(I::Movwf(self.memory.scratch(i)?));}
            self.next=saved;Ok(())
        }else{self.scalar_value(e,ty)}
    }
    fn statement_expr(&mut self,e:&Expr)->R<()>{
        match e {
            Expr::Return(r)=>{
                if !r.attrs.is_empty(){return err("return attributes unsupported")}
                let ty=self.return_context.ok_or("explicit return requires a private user function or method")?;
                match (ty,&r.expr){
                    (Some(t),Some(v))=>self.return_value(v,t)?,
                    (None,None)=>{},
                    _=>return err("return value does not match function signature"),
                }
                self.emit(I::Return);Ok(())
            }
            Expr::Assign(a)=>{
                if let Expr::Unary(u)=&*a.left{if matches!(u.op,syn::UnOp::Deref(_)){return self.deref_write(&u.expr,&a.right,a.left.span())}}
                if let Expr::Index(i)=&*a.left{
                    if let Expr::Field(f)=&*i.expr{
                        let (_,_,_,_,t)=self.record_array(f)?;
                        let saved=self.next;let temp=self.next;for _ in 0..t.width(){self.alloc()?;}
                        match t{Scalar::Wide(w)=>self.wide_value(&a.right,temp,w)?,Scalar::Byte=>{self.expr(&a.right)?;self.emit(I::Movwf(temp));},_=>return err("unsupported array element")}
                        self.record_array_access(f,&i.index,t,Some(temp),true)?;self.next=saved;return Ok(())
                    }
                    let v=self.var(&ident(&i.expr)?)?;if !v.mutable{return err("array is immutable")}
                    if let Layout::WideArray(_,w)=v.layout{let saved=self.next;let temp=self.wide_alloc(w)?;self.wide_value(&a.right,temp,w)?;self.wide_array_access(v,&i.index,temp,true)?;self.next=saved;return Ok(())}
                    self.expr(&a.right)?;let temp=self.alloc()?;self.emit(I::Movwf(temp));
                    self.array_access(v,&i.index,Some(temp))?;self.next=temp;return Ok(())
                }
                if let Expr::Field(e)=&*a.left{let (v,offset,i,field)=self.record_field(e)?;if !self.record_writable(&v){return err("record is immutable or shared reference")}
                    let ty=match field{
                        FieldType::Scalar(t)=>t,
                        FieldType::Array(_,_)=>return err("whole record array field assignment unsupported"),
                        FieldType::Enum(def)=>{
                            let saved=self.next;let temp=self.next;for _ in 0..def.width(){self.alloc()?;}
                            self.enum_value(&a.right,&def,temp)?;
                            self.observe(v.binding_id,Projection::Field(i),PlaceType::Aggregate,AccessKind::Write,e.span());
                            self.record_store(&v,offset,temp,def.width());
                            self.next=saved;return Ok(())
                        }
                    };
                    let kind=match ty{Scalar::Wide(w)=>{let saved=self.next;let temp=self.wide_alloc(w)?;self.wide_value(&a.right,temp,w)?;self.record_store(&v,offset,temp,wide::bytes(w));self.next=saved;wide::wide_place(w)},_=>{self.scalar_value(&a.right,ty)?;self.record_store_w(&v,offset)?;if ty==Scalar::Bool{PlaceType::Bool}else{PlaceType::U8}}};
                    self.observe(v.binding_id,Projection::Field(i),kind,AccessKind::Write,e.span());return Ok(())}
                let v=self.var(&ident(&a.left)?)?;
                if !v.mutable{return err("assignment to immutable variable");}
                if let Layout::Enum(def)=&v.layout{
                    let saved=self.next;let tmp=self.next;for _ in 0..def.width(){self.alloc()?;}
                    self.enum_value(&a.right,def,tmp)?;
                    self.observe(v.binding_id,Projection::Whole,PlaceType::Aggregate,AccessKind::Write,a.left.span());
                    for i in 0..def.width(){self.emit(I::Byte(O::Movf,tmp+i,Dest::W));self.emit(I::Movwf(v.addr+i));}
                    self.next=saved;return Ok(())
                }
                if let Layout::Wide(w)=v.layout{return self.wide_assign(&v,&a.right,w)}
                if !matches!(v.layout,Layout::Byte|Layout::Bool){return err("assign an element or field")};
                let ty=if matches!(v.layout,Layout::Bool){self.bool_value(&a.right)?;PlaceType::Bool}else{self.expr(&a.right)?;PlaceType::U8};self.observe(v.binding_id,Projection::Whole,ty,AccessKind::Write,a.left.span());self.emit(I::Movwf(v.addr));Ok(())
            }
            Expr::Call(c)=>{
                if !c.attrs.is_empty(){return err("call attributes unsupported");}
                match volatile::call_name(&c.func)?.as_str(){
                    "gpio_high"|"gpio_low" if c.args.is_empty()=>{
                        self.byte(if ident(&c.func)?=="gpio_high"{1}else{0})?;self.write_reg(self.device.gpio_port())
                    }
                    "delay_ms" if c.args.len()==1=>self.delay(number(&c.args[0])?),
                    "enable_timer0_interrupt" if c.args.len()<=1=>self.enable_timer0(if c.args.is_empty(){1}else{number(&c.args[0])?}),
                    "atomic_write_u8"=>self.atomic_byte(c,true),
                    "shared_write_if_valid"=>self.shared_index(c,true),
                    "enable_uart_rx_interrupt" if c.args.is_empty()=>{
                        if !self.uart_rx_isr||self.memory.leaf{return err("enable_uart_rx_interrupt requires paired Timer2/UART RX handlers in foreground");}
                        self.bank(0x8c)?;self.emit(I::Bit(B::Bsf,0x0c,5));
                        self.bank(0)?;self.emit(I::Bit(B::Bsf,d::INTCON,6));self.emit(I::Bit(B::Bsf,d::INTCON,7));Ok(())
                    }
                    "enable_timer2_interrupt" if c.args.is_empty()=>{
                        if !self.timer2_isr||self.memory.leaf{return err("enable_timer2_interrupt requires #[interrupt(timer2)] in foreground");}
                        self.bank(0)?;self.emit(I::Bit(B::Bcf,0x0c,1));
                        self.bank(0x8c)?;self.emit(I::Bit(B::Bsf,0x0c,1));
                        self.bank(0)?;self.emit(I::Bit(B::Bsf,d::INTCON,6));self.emit(I::Bit(B::Bsf,d::INTCON,7));Ok(())
                    }
                    "write_volatile"=>self.volatile_write(c),
                    "write_reg" if c.args.len()==2=>{
                        let a=self.register(&c.args[0])?;
                        if self.uart_rx_leaf&&a==0x1a{return err("RCREG is read-only")}
                        if (self.timer2_isr||self.timer0_isr)&&matches!(a,0x0c|0x0d)||self.timer0_isr&&matches!(a,0x01|0x81){return err("interrupt firmware reserves peripheral flag writes");}
                        self.expr(&c.args[1])?;self.write_reg(a)
                    }
                    name if crate::hal::known(name)=>self.hal_call(c,name,false),
                    _=>self.user_call(c,None),
                }
            }
            Expr::MethodCall(m) if self.method_record(m).is_some()=>self.method_call(m,None,None),
            Expr::Match(m)=>self.enum_match(m,enumeration::MatchResult::Unit),
            Expr::If(i)=>{
                if !i.attrs.is_empty(){return err("if attributes unsupported");}
                let no=self.condition(&i.cond)?;self.with_guard(&i.cond,true,|c|c.block(&i.then_branch))?;
                if let Some((_,other))=&i.else_branch{
                    let end=self.jump();self.patch(no,self.pos())?;self.with_guard(&i.cond,false,|c|c.statement_expr(other))?;self.patch(end,self.pos())?;
                }else{self.patch(no,self.pos())?;}Ok(())
            }
            Expr::Unsafe(b) if b.attrs.is_empty()=>self.with_unsafe(|c|c.block(&b.block)),
            Expr::Block(b) if b.label.is_none() && b.attrs.is_empty()=>self.block(&b.block),
            Expr::Loop(l)=>{
                if self.memory.leaf{return err("ISR leaf cannot loop");}
                if l.label.is_some() || !l.attrs.is_empty(){return err("loop labels/attributes unsupported");}
                let start=self.pos();self.breaks.push(Vec::new());self.loop_heads.push(start);self.block(&l.body)?;self.back(start)?;
                self.loop_heads.pop();let end=self.pos();for p in self.breaks.pop().unwrap(){self.patch(p,end)?;}Ok(())
            }
            Expr::While(w)=>{
                if self.memory.leaf{return err("ISR leaf cannot loop");}
                if w.label.is_some() || !w.attrs.is_empty(){return err("while labels/attributes unsupported");}
                let start=self.pos();let no=self.condition(&w.cond)?;self.breaks.push(Vec::new());self.loop_heads.push(start);self.with_guard(&w.cond,true,|c|c.block(&w.body))?;self.back(start)?;
                self.loop_heads.pop();let end=self.pos();self.patch(no,end)?;for p in self.breaks.pop().unwrap(){self.patch(p,end)?;}Ok(())
            }
            Expr::Continue(b) if b.label.is_none() && b.attrs.is_empty()=>{let head=*self.loop_heads.last().ok_or("continue outside loop")?;self.back(head)}
            Expr::Break(b) if b.label.is_none() && b.expr.is_none() && b.attrs.is_empty()=>{
                if self.breaks.is_empty(){return err("break outside loop");}if self.freestanding&&self.current=="main"&&self.breaks.len()==1{return err("freestanding main outer loop cannot break") }let p=self.jump();self.breaks.last_mut().unwrap().push(p);Ok(())
            }
            _=>err("unsupported statement expression"),
        }
    }
}
fn signature(f:&ItemFn)->R<Function>{
    let s=&f.sig;
    let inline_hint=f.attrs.len()==1&&f.attrs[0].path().is_ident("inline")&&f.attrs[0].parse_args::<syn::Ident>().is_ok_and(|i|i=="never");
    if (!f.attrs.is_empty()&&!inline_hint) || !matches!(f.vis,syn::Visibility::Inherited) || s.constness.is_some() || s.asyncness.is_some() || s.unsafety.is_some() || s.abi.is_some() || s.variadic.is_some() || !s.generics.params.is_empty() || s.generics.where_clause.is_some() || s.inputs.len()>4||s.inputs.len()==4&&!s.inputs.iter().any(|a|matches!(a,FnArg::Typed(t) if matches!(Parameter::from_type(&t.ty),Some(Parameter::DynReference(_, _))))){return err("unsupported function signature");}
    let mut params=Vec::new();
    for a in &s.inputs{
        let FnArg::Typed(t)=a else{return err("expected scalar parameter");};
        let Pat::Ident(p)=&*t.pat else{return err("expected named parameter");};
        let ty=Parameter::from_type(&t.ty).ok_or("expected scalar or scalar reference parameter")?;
        if p.by_ref.is_some() || p.mutability.is_some() || p.subpat.is_some() || !p.attrs.is_empty(){return err("expected immutable scalar parameter");}
        let name=p.ident.to_string();if params.iter().any(|(n,_)|n==&name){return err("duplicate parameter");}params.push((name,ty));
    }
    let returns=match &s.output{ReturnType::Default=>None,ReturnType::Type(_,t)=>Some(Scalar::from_type(t).ok_or("expected unit, u8, u16, u32 or bool return")?)};
    Ok(Function{ast:f.clone(),params,returns})
}
// Deliberately bounded typed ISR ABI; no pointers, references, wide
// results or shared foreground parameter storage.
fn irq_helper_signature(f:&Function)->bool{
    f.params.len()<=2&&f.params.iter().all(|(_,p)|*p==Parameter::Value(Scalar::Byte))
        &&matches!(f.returns,None|Some(Scalar::Byte))
}
fn check_depth(name:&str,edges:&BTreeMap<String,Vec<String>>,stack:&mut Vec<String>,max_calls:usize)->R<()>{
    if stack.iter().any(|n|n==name){return err("recursive calls unsupported");}
    // Reserve one hardware stack level for the delay routine.
    if stack.len()>max_calls{return Err(format!("call depth exceeds {max_calls} user calls"));}
    stack.push(name.into());
    if let Some(next)=edges.get(name){for n in next{check_depth(n,edges,stack,max_calls)?;}}
    stack.pop();Ok(())
}
pub fn compile(source:&str)->R<Vec<u16>>{compile_for(source,d::Device::default())}
pub fn compile_for(source:&str,device:d::Device)->R<Vec<u16>>{compile_image(source,device).map(|(words,_)|words)}
fn selected_layout(source:&str)->R<MemoryLayout>{
    let ast=syn::parse_file(source).map_err(|e|located(e.to_string(),e.span()))?;
    let free=freestanding::crate_mode(&ast)?;
    let irq=ast.items.iter().any(|item|matches!(item,Item::Fn(f) if f.attrs.iter().any(|a|a.path().is_ident("interrupt"))||free&&f.sig.ident=="isr"));
    Ok(if irq{MemoryLayout::interrupt_main()}else{MemoryLayout::default()})
}
pub fn compile_image(source:&str,device:d::Device)->R<(Vec<u16>,u8)>{
    compile_with_layout(source,device,selected_layout(source)?)
}
pub(crate) fn compile_source_flow(source:&str,device:d::Device)->R<source_flow::SourceFlowReport>{
    let report=compile_flow(source,device)?;
    source_flow::report(source,report.bindings)
}
pub(crate) fn compile_flow(source:&str,device:d::Device)->R<flow::FlowReport>{
    let (_,_,report)=compile_with_report(source,device,selected_layout(source)?,true)?;
    report.ok_or_else(||"internal flow report unavailable".into())
}
fn compile_with_layout(source:&str,device:d::Device,memory:MemoryLayout)->R<(Vec<u16>,u8)>{
    let (words,slots,_)=compile_with_report(source,device,memory,false)?;
    Ok((words,slots))
}
fn compile_with_report(source:&str,device:d::Device,memory:MemoryLayout,inspect:bool)->R<(Vec<u16>,u8,Option<flow::FlowReport>)>{
    match compile_with_tables(source,device,memory,inspect,true){
        Err(e) if e==retlw::FALLBACK=>compile_with_tables(source,device,memory,inspect,false),
        result=>result,
    }
}
fn compile_with_tables(source:&str,device:d::Device,memory:MemoryLayout,inspect:bool,shared:bool)->R<(Vec<u16>,u8,Option<flow::FlowReport>)>{
    match compile_pass(source,device,memory,inspect,None,None,shared){
        Err(e) if memory==MemoryLayout::default()&&e.contains("bank-zero variable RAM exhausted")=>{
            let mut measured=frames::Measure::default();
            compile_pass(source,device,memory,false,Some(&mut measured),None,shared)?;
            let bases=measured.bases(memory)?;
            compile_pass(source,device,memory,inspect,None,Some(&bases),shared)
        }
        result=>result
    }
}
fn compile_pass(source:&str,device:d::Device,memory:MemoryLayout,inspect:bool,mut measure:Option<&mut frames::Measure>,bases:Option<&BTreeMap<String,u8>>,shared:bool)->R<(Vec<u16>,u8,Option<flow::FlowReport>)>{
    if memory.leaf{return err("leaf layout is for isolated handler lowering only");}
    if memory!=MemoryLayout::default()&&device.id!="pic16f887"{return err("experimental interrupt memory layout requires PIC16F887");}
    let ast=syn::parse_file(source).map_err(|e|located(e.to_string(),e.span()))?;
    let free=freestanding::crate_mode(&ast)?;
    let trait_contracts=traits::collect(&ast)?;
    let fmt_imports=ast.items.iter().filter(|i|matches!(i,Item::Use(u) if formatting::write_import(u))).count();
    if fmt_imports>1||fmt_imports==1&&trait_contracts.contains_key("Write"){return err("duplicate Write trait import")}
    let mut c=Compiler{device,code:d::startup_for(device),next:memory.vars_start,high:memory.vars_start,memory,current:"main".into(),..Default::default()};
    c.shared_tables_enabled=free&&shared;
    let mut handler:Option<Function>=None;
    let mut rx_handler:Option<Function>=None;
    let mut irq_helpers:BTreeMap<String,Function>=BTreeMap::new();
    let timer0=ast.items.iter().any(|item|matches!(item,Item::Fn(f) if f.attrs.iter().any(|a|a.path().is_ident("interrupt")&&a.parse_args::<syn::Ident>().is_ok_and(|n|n=="timer0"))));
    let timer0=timer0||free&&ast.items.iter().any(|i|matches!(i,Item::Fn(f) if f.sig.ident=="isr"));
    let uart_rx=ast.items.iter().any(|item|matches!(item,Item::Fn(f) if f.attrs.iter().any(|a|a.path().is_ident("interrupt")&&a.parse_args::<syn::Ident>().is_ok_and(|n|n=="uart_rx"))));
    if uart_rx&&(free||timer0){return err("UART RX interrupt currently requires paired Timer2 handler, not Timer0 or freestanding")}
    let timer2=ast.items.iter().any(|item|matches!(item,Item::Fn(f) if f.attrs.iter().any(|a|a.path().is_ident("interrupt")&&a.parse_args::<syn::Ident>().is_ok_and(|n|n=="timer2"))));
    c.timer0_isr=timer0;c.timer2_isr=timer2;c.uart_rx_isr=uart_rx;c.freestanding=free;
    let mut interrupt_name=None;
    // Collect enum definitions first, independently of declaration order.
    for item in &ast.items{
        if let Item::Enum(e)=item{
            let def=enumeration::declaration(e)?;
            if c.enums.insert(def.name.clone(),def).is_some(){return err("duplicate nominal type")}
        }
    }
    for item in &ast.items{
        if matches!(item,Item::Enum(_)|Item::Impl(_)|Item::Trait(_)){continue}
        if let Item::Use(u)=item{if !formatting::write_import(u){c.collect_ptr_import(u)?;}continue}
        if let Item::Static(s)=item{c.collect_static(s)?;continue}
        if let Item::Struct(st)=item{
            if !st.attrs.is_empty()||!matches!(st.vis,syn::Visibility::Inherited)||!st.generics.params.is_empty()||st.generics.where_clause.is_some(){return err("expected a private non-generic record")}
            if matches!(st.fields,syn::Fields::Unit){let n=st.ident.to_string();if c.enums.contains_key(&n)||c.records.insert(n.clone(),vec![]).is_some(){return err("duplicate record type")}c.unit_records.insert(n);continue;}
            let syn::Fields::Named(fields)=&st.fields else{return err("expected named or unit record fields")};
            if fields.named.is_empty()||fields.named.len()>64{return err("expected 1..64 fields")}
            let mut names=Vec::new();
            for field in &fields.named{let n=field.ident.as_ref().unwrap().to_string();let ty=if let Some(t)=Scalar::from_type(&field.ty){FieldType::Scalar(t)}else if let Type::Array(a)=&field.ty{let t=Scalar::from_type(&a.elem).filter(|t|*t!=Scalar::Bool).ok_or("record array requires integer elements")?;let n=number(&a.len)?;if n==0||n>64/u16::from(t.width()){return err("record array exceeds 64 byte layout budget")}FieldType::Array(n as u8,t)}else if let Type::Path(p)=&field.ty{let name=p.path.get_ident().filter(|_|p.qself.is_none()).ok_or("expected scalar or Copy enum field")?;FieldType::Enum(c.enums.get(&name.to_string()).ok_or("expected scalar or Copy enum field")?.clone())}else{return err("expected scalar or Copy enum field")};if !field.attrs.is_empty()||!matches!(field.vis,syn::Visibility::Inherited)||names.iter().any(|(name,_)|name==&n){return err("expected distinct private scalar fields")}names.push((n,ty));}
            if names.iter().map(|(_,t)|usize::from(t.width())).sum::<usize>()>64{return err("record exceeds 64 byte layout budget")}
            if c.enums.contains_key(&st.ident.to_string())||c.records.insert(st.ident.to_string(),names).is_some(){return err("duplicate record type")}continue;
        }
        if let Item::Const(k)=item{
            if !k.attrs.is_empty()||!matches!(k.vis,syn::Visibility::Inherited)||!k.generics.params.is_empty(){return err("only private literal u8 constants supported");}
            let name=k.ident.to_string();
            if c.constants.contains_key(&name)||c.tables.contains_key(&name)||c.globals.contains_key(&name)||c.pointers.contains_key(&name){return err("duplicate constant");}
            if let Type::Ptr(t)=&*k.ty{c.collect_mmio_const(k,t)?;continue}
            if let Type::Array(ty)=&*k.ty{
                let len=number(&ty.len)? as usize;
                let Expr::Array(values)=&*k.expr else{return err("expected literal byte table");};
                if !is_u8(&ty.elem)||!(1..=64).contains(&len)||len!=values.elems.len(){return err("expected 1..64 u8 table elements matching the declaration");}
                let mut bytes=Vec::with_capacity(len);
                for e in &values.elems {bytes.push(u8::try_from(number(e)?).map_err(|_|"table element exceeds u8")?);}
                c.tables.insert(name,bytes);continue;
            }
            if !is_u8(&k.ty){return err("expected u8 or a constant byte table");}
            let n=number(&k.expr)?;if n>255{return err("u8 constant out of range");}
            if c.constants.insert(k.ident.to_string(),n as u8).is_some(){return err("duplicate constant");}continue;
        }
        let Item::Fn(f)=item else{return err("only functions and literal u8 constants supported at module scope");};
        let name=f.sig.ident.to_string();
        if ["gpio_high","gpio_low","delay_ms","read_reg","write_reg","enable_timer2_interrupt","enable_timer0_interrupt","enable_uart_rx_interrupt","atomic_read_u16","atomic_read_u8","atomic_write_u8","atomic_exchange_u8","shared_read_or_zero","shared_write_if_valid"].contains(&name.as_str())||crate::hal::known(&name)||volatile::intrinsic_name(&name){return err("reserved intrinsic name");}
        if free&&name=="main"{if c.functions.insert(name,freestanding::entry(f,false)?).is_some(){return err("duplicate main")}continue}
        if free&&name=="isr"{
            if device.id!="pic16f887"||handler.is_some(){return err("freestanding ISR requires a single F887 Timer0 handler")}
            handler=Some(freestanding::entry(f,true)?);continue
        }
        if f.attrs.iter().any(|a|a.path().is_ident("interrupt_helper")){
            if free||timer0||device.id!="pic16f887"||memory!=MemoryLayout::interrupt_main()||name=="main"||f.attrs.len()!=1||!f.attrs[0].path().is_ident("interrupt_helper")||!f.attrs[0].parse_args::<syn::Ident>().is_ok_and(|x|x=="timer2"){
                return err("expected private #[interrupt_helper(timer2)] in Timer2 firmware");
            }
            let mut bare=f.clone();bare.attrs.clear();
            let fun=signature(&bare)?;
            if !irq_helper_signature(&fun){return err("interrupt helper accepts up to two u8 parameters and unit or u8 return")}
            if irq_helpers.insert(name,fun).is_some(){return err("duplicate interrupt helper")}
            continue
        }
        if f.attrs.iter().any(|a|a.path().is_ident("interrupt")){
            if free{return err("freestanding mode uses exported isr, not interrupt attribute")}
            if device.id!="pic16f887"||memory!=MemoryLayout::interrupt_main(){return err("interrupt compiler supports PIC16F887 only");}
            let source=f.attrs[0].parse_args::<syn::Ident>().map(|x|x.to_string()).unwrap_or_default();
            if f.attrs.len()!=1||!f.attrs[0].path().is_ident("interrupt")||!(source==if timer0{"timer0"}else{"timer2"}||uart_rx&&source=="uart_rx"){
                return Err(located("expected #[interrupt(timer0)], #[interrupt(timer2)] or paired #[interrupt(uart_rx)]".into(),f.span()));
            }
            if name=="main"{return err("expected distinct ISR name");}
            let mut bare=f.clone();bare.attrs.clear();
            let fun=signature(&bare)?;
            if fun.returns.is_some()||!fun.params.is_empty(){return err("ISR must have no arguments or return");}
            let slot=if source=="uart_rx"{&mut rx_handler}else{&mut handler};
            if slot.replace(fun).is_some(){return err("duplicate interrupt source")}
            continue;
        }
        if c.functions.insert(name,signature(f)?).is_some(){return err("duplicate function");}
    }
    for name in trait_contracts.keys(){if c.records.contains_key(name)||c.enums.contains_key(name){return err("duplicate nominal type")}}
    let mut trait_impls=std::collections::BTreeSet::new();
    for item in &ast.items{
        if let Item::Impl(i)=item{
            if fmt_imports==1&&formatting::is_write_impl(i){
                let n=formatting::sink(i)?;
                if !c.unit_records.contains(&n)||!c.fmt_sinks.insert(n){return err("Write sink must be a distinct declared unit record")}
                continue
            }
            traits::validate(i,&trait_contracts)?;
            let Type::Path(t)=&*i.self_ty else{return err("impl requires named record")};
            let n=t.path.get_ident().ok_or("impl requires named record")?.to_string();
            if !c.records.contains_key(&n){return err("impl requires declared record")}
            if let Some((_,t,_))=&i.trait_{if !trait_impls.insert((n.clone(),t.get_ident().unwrap().to_string())){return err("duplicate trait implementation")}}
            for (key,f) in methods::lower_impl(i)?{if c.functions.insert(key,f).is_some(){return err("duplicate or ambiguous record method")}}
        }
    }
    c.trait_contracts=trait_contracts;c.trait_impls=trait_impls;
    for n in &c.unit_records{if c.functions.contains_key(n)||c.globals.contains_key(n)||c.constants.contains_key(n)||c.tables.contains_key(n)||c.pointers.contains_key(n)||c.volatile_imports.contains(n){return err("duplicate unit constructor value name")}}
    for n in c.functions.keys(){if c.globals.contains_key(n)||c.tables.contains_key(n)||c.constants.contains_key(n)||c.pointers.contains_key(n){return err("duplicate module value name")}}
    for n in &c.volatile_imports{if c.globals.contains_key(n)||c.tables.contains_key(n)||c.constants.contains_key(n)||c.pointers.contains_key(n){return err("duplicate volatile import name")}}
    if rx_handler.is_some()&&handler.is_none(){return err("UART RX interrupt requires paired Timer2 handler")}
    if !irq_helpers.is_empty(){
        if handler.is_none(){return err("interrupt helper requires Timer2 handler")}
        for name in irq_helpers.keys(){
            if c.functions.contains_key(name)||c.globals.contains_key(name)||c.constants.contains_key(name)||c.tables.contains_key(name)||c.pointers.contains_key(name)||c.unit_records.contains(name)||c.volatile_imports.contains(name)||handler.as_ref().is_some_and(|f|f.ast.sig.ident.to_string()==*name)||rx_handler.as_ref().is_some_and(|f|f.ast.sig.ident.to_string()==*name){
                return err("duplicate interrupt helper name")
            }
        }
        // Conservative reservation: 4 foreground calls + delay + IRQ + 2
        // helper calls = all eight hardware return stack entries.
        c.memory.max_calls=4;
    }
    if let Some(handler)=handler{
        if c.functions.contains_key(&handler.ast.sig.ident.to_string())||rx_handler.as_ref().is_some_and(|rx|rx.ast.sig.ident==handler.ast.sig.ident||c.functions.contains_key(&rx.ast.sig.ident.to_string())){return err("duplicate ISR name");}
        // Vector begins with context save, not a page-dependent branch.
        // Handler is a separate compiler instance with private bank-zero scratch.
        let leaf_memory=MemoryLayout::interrupt_leaf();
        let mut leaf=Compiler{device,code:vec![I::Goto(0),I::Nop,I::Nop,I::Nop],
            next:leaf_memory.vars_start,high:leaf_memory.vars_start,memory:leaf_memory,
            constants:c.constants.clone(),current:handler.ast.sig.ident.to_string(),timer0_isr:timer0,timer2_isr:timer2,uart_rx_isr:uart_rx,freestanding:free,globals:c.globals.clone(),bindings:c.bindings.clone(),pointers:c.pointers.clone(),volatile_imports:c.volatile_imports.clone(),in_unsafe:free,functions:irq_helpers,..Default::default()};
        leaf.code.extend(crate::interrupt_abi::enter());
        if let Some(rx)=rx_handler{
            // Both sources share one context frame. Test enables AND flags;
            // RCIF is hardware-owned and is never cleared by a software bit write.
            for (fun,bit,is_rx) in [(&handler,1,false),(&rx,5,true)]{
                leaf.current=fun.ast.sig.ident.to_string();
                leaf.uart_rx_leaf=is_rx;
                leaf.bank(0x8c)?;
                leaf.emit(I::Bit(B::Btfss,0x0c,bit));let disabled=leaf.jump();
                leaf.bank(0)?;
                leaf.emit(I::Bit(B::Btfss,0x0c,bit));let absent=leaf.jump();
                if !is_rx{leaf.emit(I::Bit(B::Bcf,0x0c,bit));}
                leaf.block(&fun.ast.block)?;
                let end=leaf.pos();
                leaf.patch(disabled,end)?;leaf.patch(absent,end)?;
                leaf.bank(0)?;
            }
            leaf.current=handler.ast.sig.ident.to_string();
            leaf.uart_rx_leaf=false;
        }else{
            let skip=if timer0{leaf.emit(I::Bit(B::Btfss,d::INTCON,2));let p=leaf.jump();if !free{leaf.emit(I::Bit(B::Bcf,d::INTCON,2));}Some(p)}else{leaf.emit(I::Bit(B::Bcf,0x0c,1));None};
            leaf.block(&handler.ast.block)?;
            if let Some(p)=skip{leaf.patch(p,leaf.pos())?;}
        }
        leaf.code.extend(crate::interrupt_abi::leave());
        // Helpers live after RETFIE, before the reset entry. Each receives
        // a disjoint fixed frame above the high-water mark of both handlers.
        // No foreground function addresses or scratch can enter this domain.
        let helpers:Vec<_>=leaf.functions.iter().map(|(n,f)|(n.clone(),f.clone())).collect();
        for (name,fun) in helpers{
            leaf.current=name.clone();leaf.addresses.insert(name,leaf.pos());
            leaf.next=leaf.high;
            leaf.enter();
            let bytes=fun.params.len();
            for (i,(param,_)) in fun.params.iter().enumerate(){
                let addr=leaf.alloc()?;
                if bytes>1{leaf.emit(I::Byte(O::Movf,leaf.memory.scratch(i as u8)?,Dest::W));}
                leaf.emit(I::Movwf(addr));
                leaf.bind(param.clone(),addr,false,Layout::Byte,true,fun.ast.sig.inputs[i].span());
            }
            leaf.return_context=Some(fun.returns);
            let stmts=&fun.ast.block.stmts;
            if let Some(ty)=fun.returns{
                let Some((last,rest))=stmts.split_last() else{return err("missing interrupt helper return value")};
                for stmt in rest{leaf.stmt(stmt)?;}
                match last{
                    Stmt::Expr(Expr::Return(_),_)=>leaf.stmt(last)?,
                    Stmt::Expr(e,None)=>leaf.return_value(e,ty)?,
                    _=>return err("byte interrupt helper requires tail expression or explicit return"),
                }
            }else{for stmt in stmts{leaf.stmt(stmt)?;}}
            leaf.return_context=None;
            leaf.leave();
            leaf.emit(I::Return);
        }
        check_depth(&handler.ast.sig.ident.to_string(),&leaf.edges,&mut Vec::new(),2)?;
        // Also reject cycles/deep chains in unused helper declarations.
        for name in leaf.functions.keys(){check_depth(name,&leaf.edges,&mut Vec::new(),1)?;}
        for (p,name) in &leaf.calls{
            let a=*leaf.addresses.get(name).ok_or("unresolved interrupt helper")?;
            if a>=2048{return err("interrupt helper exceeds page zero")}
            leaf.code[*p]=I::Call(a as u16);
        }
        let reset=leaf.pos();
        if reset>=2048{return err("interrupt handler exceeds page zero");}
        leaf.code[0]=I::Goto(reset as u16);
        leaf.code.extend(d::startup_for(device).into_iter().skip(5));
        interrupt_name=Some(handler.ast.sig.ident.to_string());
        let startup_len=d::startup_for(device).len();
        let delta=leaf.code.len()-startup_len;
        for b in leaf.bindings.iter_mut().take(c.bindings.len()){b.storage_begin+=delta;}
        for a in &mut c.accesses{a.symbolic_pc+=delta;}
        leaf.code.extend_from_slice(&c.code[startup_len..]);
        c.accesses.extend(leaf.accesses);
        if let Some(e)=leaf.loan_error.take(){return Err(e)}
        c.addresses.extend(leaf.addresses);
        c.code=leaf.code;c.bindings=leaf.bindings;c.timer2_isr=!timer0;
    }
    for f in c.functions.values(){for (_,p) in &f.params{match p{Parameter::RecordReference(n,_)=>{if !c.records.contains_key(n){return err("unknown record reference parameter type")}},Parameter::DynReference(n,_)=>{c.singleton_impl(n)?;},_=>{}}}}
    let main=c.functions.remove("main").ok_or("missing fn main()")?;
    if !main.params.is_empty() || main.returns.is_some(){return err("main must have no arguments or return");}
    let main_entry=c.pos();
    let frame_floor=c.next;
    if let Some(m)=measure.as_deref_mut(){m.floor=frame_floor;}
    if let Some(b)=bases{c.next=*b.get("main").ok_or("missing main frame placement")?;}
    c.block(&main.ast.block)?;
    if let Some(m)=measure.as_deref_mut(){m.peaks.insert("main".into(),c.high);}
    let halt=c.pos();c.back(halt)?;
    let funcs:Vec<_>=c.functions.iter().map(|(n,f)|(n.clone(),f.clone())).collect();
    for (name,f) in funcs{
        c.current=name.clone();c.addresses.insert(name.clone(),c.pos());
        c.next=if measure.is_some(){c.high=frame_floor;frame_floor}else if let Some(b)=bases{*b.get(&name).ok_or("missing function frame placement")?}else{c.high};
        c.enter();
        let bytes:u8=f.params.iter().map(|(_,t)|t.width()).sum();
        if bytes>c.memory.scratch_len{return err("function argument bytes exceed ABI scratch budget");}
        let mut offset=0;
        for (index,(p,ty)) in f.params.into_iter().enumerate(){
            let addr=c.wide_alloc(ty.width())?;
            for i in 0..ty.width(){
                if bytes>1{c.emit(I::Byte(O::Movf,c.memory.scratch(offset+i)?,Dest::W));}
                c.emit(I::Movwf(addr+i));
            }
            offset+=ty.width();
            c.bind(p,addr,false,ty.layout(),true,f.ast.sig.inputs[index].span());
        }
        c.return_context=Some(f.returns);
        if let Some(plan)=recursion::recognize(&f.ast){
            c.prefix_sum(plan)?;
            c.return_context=None;c.leave();c.emit(I::Return);
            if let Some(m)=measure.as_deref_mut(){m.peaks.insert(name.clone(),c.high);}
            continue;
        }
        let stmts=&f.ast.block.stmts;
        if let Some(ty)=f.returns {
            let Some((last,rest))=stmts.split_last() else{return err("missing scalar tail expression");};
            for s in rest{c.stmt(s)?;}
            match last{
                Stmt::Expr(Expr::Return(_),_)=>c.stmt(last)?,
                Stmt::Expr(e,None)=>c.return_value(e,ty)?,
                _=>return err("scalar function must end in a tail expression or explicit return"),
            }
        }else{for s in stmts{c.stmt(s)?;}}
        c.return_context=None;c.leave();c.emit(I::Return);
        if let Some(m)=measure.as_deref_mut(){m.peaks.insert(name,c.high);}
    }
    check_depth("main",&c.edges,&mut Vec::new(),c.memory.max_calls)?;
    for name in c.functions.keys(){check_depth(name,&c.edges,&mut Vec::new(),c.memory.max_calls)?;}
    if let Some(m)=measure.as_deref_mut(){m.calls=c.frame_calls.clone();}
    if let Some(b)=bases{for (_,callee,end) in &c.frame_calls{if b[callee]<*end{return err("final call-frame overlap check failed")}}}
    for (p,name) in &c.calls{
        let a=*c.addresses.get(name).ok_or("unresolved function")?;
        if a>=device.flash_words{return err("program exceeds target flash");}
        c.code[*p]=I::Call(a as u16);
    }
    if !c.delays.is_empty(){
        let routine=c.pos();
        if routine+10>device.flash_words{return err("program exceeds target flash");}
        for p in c.delays{c.code[p]=I::Call(routine as u16);}
        // 997 cycles including CALL/RETURN; loop control adds ~3 cycles.
        let inner=if routine+10>2048{164}else{247};
        c.code.extend([I::Literal(L::Movlw,inner),I::Movwf(d::DELAY_COUNTER),I::Nop,
            I::Byte(O::Decfsz,d::DELAY_COUNTER,Dest::F),I::Goto((routine+2) as u16),
            I::Nop,I::Nop,I::Nop,I::Nop,I::Return]);
    }
    if (c.timer2_isr||c.timer0_isr)&&c.code.len()>2048{return err("interrupt firmware currently limited to 2048 program words");}
    if let Some(e)=c.loan_error.take(){return Err(e)}
    // Move-aware subset must pass the structured source dataflow gate.
    // This is independent of the native instruction graph.
    if c.has_record_moves{
        let source_report=source_flow::ownership_report(source,c.bindings.clone())?;
        for function in &source_report.functions{
            if let Some(error)=function.facts.invalid_reads.first(){
                let binding=&source_report.bindings[error.binding];
                return Err(format!("[line {}, col {}] use of moved or uninitialized binding '{}' in {} (source block {}, operation {})",binding.line,binding.column,binding.name,function.function,error.block,error.operation));
            }
        }
    }
    let mut main_entry=main_entry;
    // Stage the native optimization in the freestanding profile first.
    // Other profiles retain their established instruction timing.
    if free&&measure.is_none(){
        let entries:Vec<_>=c.addresses.values().copied().chain([main_entry]).collect();
        let (code,map)=bank_opt::compact(c.code,&entries,c.timer2_isr||c.timer0_isr);
        c.code=code;main_entry=map[main_entry];
        for pc in c.addresses.values_mut(){*pc=map[*pc];}
        for b in &mut c.bindings{b.storage_begin=map[b.storage_begin];b.lexical_end=b.lexical_end.map(|pc|map[pc]);}
        for a in &mut c.accesses{a.symbolic_pc=map[a.symbolic_pc];}
        // The shared table is a leaf call, using the existing reserved
        // delay-call level (never nested inside the delay routine).
        // The ISR cannot call it and preserves PCLATH and W/STATUS.
        for (name,pc) in std::mem::take(&mut c.shared_tables).finish(&mut c.code,&map,device.flash_words)?{c.addresses.insert(name,pc);}
    }else if !c.shared_tables.sites.is_empty(){
        // Measurement must never export an image with unresolved placeholders.
        let map:Vec<_>=(0..=c.code.len()).collect();
        std::mem::take(&mut c.shared_tables).finish(&mut c.code,&map,device.flash_words)?;
    }
    let report=if inspect{
        let mut entries:Vec<_>=c.addresses.iter().map(|(name,pc)|(name.clone(),*pc)).collect();
        entries.push(("main".into(),main_entry));
        if let Some(name)=interrupt_name{entries.push((name,4));}
        Some(flow::report(&c.code,c.bindings,entries,if c.timer2_isr||c.timer0_isr{Some(4)}else{None},c.accesses))
    }else{None};
    let code=relocate_pages(c.code,device.flash_words)?;
    let words=code.into_iter().map(|i|i.encode().map_err(str::to_owned)).collect::<R<Vec<_>>>()?;
    Ok((words,c.high-c.memory.vars_start,report))
}
// Keep the original compact page-zero layout when possible. For large images,
// every branch has its PCLATH bits set before it executes. A skip+branch pair
// receives the page selection BEFORE the skip, so the hardware skips exactly
// one instruction. Reset and interrupt vectors stay fixed.
fn relocate_pages(code:Vec<I>,limit:usize)->R<Vec<I>>{
 if code.len()<=2048{return Ok(code);}
 fn branch(i:I)->Option<u16>{match i{I::Goto(a)|I::Call(a)=>Some(a),_=>None}}
 fn skips(i:I)->bool{matches!(i,I::Bit(B::Btfsc|B::Btfss,_,_)|I::Byte(O::Decfsz|O::Incfsz,_,_))}
 let mut map=vec![0usize;code.len()];let mut outlen=0;
 let mut i=0;
 while i<code.len(){
  map[i]=outlen;
  if i>=5&&skips(code[i])&&i+1<code.len()&&branch(code[i+1]).is_some(){map[i+1]=outlen+3;outlen+=4;i+=2;}
  else{outlen+=if i>=5&&branch(code[i]).is_some(){3}else{1};i+=1;}
 }
 if outlen>limit{return err("program exceeds target flash after page relocation");}
 let mapped=|a:u16|->R<u16>{map.get(a as usize).map(|v|*v as u16).ok_or_else(||"unresolved branch address".into())};
 fn select(out:&mut Vec<I>,a:u16){out.push(I::Bit(if a&0x800!=0{B::Bsf}else{B::Bcf},d::PCLATH,3));out.push(I::Bit(if a&0x1000!=0{B::Bsf}else{B::Bcf},d::PCLATH,4));}
 fn lower(i:I,a:u16)->I{if matches!(i,I::Call(_)){I::Call(a&0x7ff)}else{I::Goto(a&0x7ff)}}
 // Direct entry into the branch half of a skip pair would bypass its page
 // select. The compiler never intentionally generates this edge; reject it.
 for ins in &code{if let Some(a)=branch(*ins){let j=a as usize;if j>=6&&j<code.len()&&skips(code[j-1])&&branch(code[j]).is_some(){return err("unsafe entry into conditional branch pair");}}}
 let mut out=Vec::with_capacity(outlen);i=0;
 while i<code.len(){
  let ins=code[i];
  if i>=5&&skips(ins)&&i+1<code.len()&&branch(code[i+1]).is_some(){let b=code[i+1];let a=mapped(branch(b).unwrap())?;select(&mut out,a);out.push(ins);out.push(lower(b,a));i+=2;}
  else if let Some(a)=branch(ins){let a=mapped(a)?;if i>=5{select(&mut out,a);}out.push(lower(ins,a));i+=1;}
  else{out.push(ins);i+=1;}
 }Ok(out)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn accepts_core(){assert!(compile("fn main(){let mut a:u8=12;let b:u8=56;a=a.wrapping_add(b);if a==68{gpio_high();}else{gpio_low();}while a>=1{a=a.wrapping_sub(1);}loop{break;}}").is_ok());}
    #[test]fn rejects_bad(){for s in ["fn main(){let a:u8=256;}","fn main(){let a:u8=1;a=2;}","fn main(){let a:u8=1;let b:u8=a+true;}","fn main(){break;}","fn main(){write_reg(UNKNOWN,1);}","fn main(){let a:u16=65536;}"]{assert!(compile(s).is_err(),"{s}");}}
    #[test]fn functions(){
        assert!(compile("fn add(a:u8)->u8{a.wrapping_add(1)} fn main(){let b:u8=add(7);if b==8{gpio_high();}}").is_ok());
        assert!(compile("fn f(){f();} fn main(){f();}").is_err());
        assert!(compile("fn f(a:u8){} fn main(){f();}").is_err());
    }
    #[test]fn compact_delay(){let w=compile("fn main(){loop{gpio_high();delay_ms(500);gpio_low();delay_ms(500);}}").unwrap();assert!(w.len()<100);assert_eq!(w[0],0x2805);}
}

#[cfg(test)]
mod interrupt_memory_tests{
 use super::*;
 fn restricted(source:&str)->R<(Vec<u16>,u8)>{
    compile_with_layout(source,d::Device::default(),MemoryLayout::interrupt_main())
 }
 fn nested(n:usize)->String{
    // A genuinely dynamic innermost operand still requires n spills.
    // Literal folding legitimately frees one spill in the old fixture.
    let mut value="x".to_string();
    for _ in 0..n{value=format!("1u8.wrapping_add({value})");}
    format!("fn main(){{let x=read_reg(PORTC);write_reg(PORTC,{value});loop{{}}}}")
 }
 #[test]fn legacy_and_interrupt_limits(){
    assert!(compile(&nested(13)).is_ok());
    assert!(compile(&nested(14)).is_err());
    assert!(restricted(&nested(10)).is_ok());
    assert!(restricted(&nested(11)).unwrap_err().contains("scratch RAM"));
    let s="fn main(){let a:[u8;64]=[0;64];}";
    assert_eq!(restricted(s).unwrap().1,64);
    let s="fn main(){let a:[u8;64]=[0;64];let b:u8=0;}";
    assert!(compile(s).is_ok());assert!(restricted(s).unwrap_err().contains("RAM exhausted"));
 }
 #[test]fn stack_budget_reserves_interrupt_and_delay(){
    fn chain(n:usize)->String{
        let mut s="fn main(){f0();}".to_string();
        for i in 0..n{
            if i+1<n{s+=&format!("fn f{i}(){{f{}();}}",i+1);}
            else{s+=&format!("fn f{i}(){{delay_ms(1);}}");}
        }s
    }
    assert!(restricted(&chain(6)).is_ok());assert!(restricted(&chain(7)).unwrap_err().contains("6 user calls"));
    assert!(compile(&chain(7)).is_ok());assert!(compile(&chain(8)).is_err());
    assert!(restricted("fn main(){f();}fn f(){f();}").is_err());
 }
 #[test]fn restricted_foreground_preserves_context_slots(){
    let source="fn sum(a:u8,b:u8,c:u8)->u8{a.wrapping_add(b)^c}
    fn main(){write_reg(TRISC,0);let v:u8=10u8.wrapping_add(sum(1,2,3));write_reg(PORTC,v);loop{}}";
    let (words,_)=restricted(source).unwrap();
    // Inspect generated direct file operations, not literal/branch operand bits.
    for &w in &words{
        let file_op=w&0x3f80==0x80||w&0x3f80==0x180||w&0x3000==0x1000||(w&0x3000==0&&w>>8>=2);
        if file_op{assert!(!(0x60..0x70).contains(&(w&127)) && !(0x7d..0x80).contains(&(w&127)),"reserved file {w:04x}");}
    }
    let mut m=crate::simulator::Machine::new("pic16f887",words).unwrap();m.run(1000).unwrap();
    assert_eq!(m.latch(7),10);assert!(m.stack.is_empty());
    assert!(compile_with_layout(source,*d::lookup("pic16f877a").unwrap(),MemoryLayout::interrupt_main()).is_err());
 }
 fn leaf(source:&str)->R<Vec<I>>{
    let memory=MemoryLayout::interrupt_leaf();
    let mut c=Compiler{device:d::Device::default(),next:memory.vars_start,high:memory.vars_start,memory,..Default::default()};
    let block:syn::Block=syn::parse_str(source).map_err(|e|e.to_string())?;
    c.block(&block)?;Ok(c.code)
 }
 #[test]fn isolated_leaf_lowering_and_limits(){
    let code=leaf("{let a:u8=3;let b:u8=4;if a>b{write_reg(PORTD,a);}else{write_reg(PORTD,a.wrapping_add(b));}}").unwrap();
    for i in code{
        match i{
            I::Byte(_,f,_)|I::Movwf(f)|I::Clrf(f)=>assert!(f<0x20||(0x60..0x70).contains(&f)),
            I::Call(_)=>panic!("leaf emitted CALL"),
            _=>{}
        }
    }
    for bad in ["{write_reg(PORTC,1);}","{delay_ms(1);}","{f();}","{loop{}}","{while true{}}","{let a:[u8;2]=[1,2];}","{let a:u8=1;let b:u8=2;let c:u8=3;let d:u8=4;let e:u8=5;let f:u8=6;let g:u8=7;let h:u8=8;}"]{
        assert!(leaf(bad).is_err(),"{bad}");
    }
 }
 #[test]fn public_build_does_not_enable_interrupts(){
    let b=crate::build("fn main(){loop{}}",crate::TARGET,crate::CLOCK_HZ).unwrap();
    assert_eq!((b.image[0],b.image[4]),(0x2805,0x2804));
    assert!(crate::build("#[interrupt] fn isr(){}fn main(){}",crate::TARGET,crate::CLOCK_HZ).is_err());
 }
}

#[cfg(test)]
mod cep07a_bool_tests {
    use crate::{build,simulator::Machine,TARGET,CLOCK_HZ};
    fn run(source:&str)->u8{
        let b=build(source,TARGET,CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.run(3000).unwrap();m.latch(8)
    }
    #[test] fn typed_boolean_assignment_and_while(){
        assert_eq!(run("fn main(){let mut go:bool=true;let mut n:u8=0;while go{n=n.wrapping_add(1);go=n<3;}if !go{write_reg(PORTD,n);}loop{}}"),3);
    }
    #[test] fn short_circuit_preserves_side_effects(){
        let s="fn probe()->u8{write_reg(PORTD,99);1} fn main(){write_reg(PORTD,7);let a:bool=false&&(probe()==1);let b:bool=true||(probe()==1);if !a&&b{loop{}}write_reg(PORTD,55);loop{}}";
        assert_eq!(run(s),7);
        let s="fn probe()->u8{write_reg(PORTD,99);1} fn main(){let a:bool=true&&(probe()==1);if a{loop{}}write_reg(PORTD,55);loop{}}";
        assert_eq!(run(s),99);
    }
    #[test] fn bool_equality_and_nested_expressions(){
        assert_eq!(run("fn main(){let a:bool=2<3;let b:bool=false;let c:bool=(a!=b)==true;if c&&(!b||a){write_reg(PORTD,42);}loop{}}"),42);
    }
    #[test] fn rejects_mixed_types_even_in_skipped_operand(){
        for source in [
            "fn main(){let a:bool=1;}",
            "fn main(){let a:u8=true;}",
            "fn main(){let a:bool=true;write_reg(PORTD,a);}",
            "fn main(){let a:bool=true;a=false;}",
            "fn main(){let mut a:bool=true;a=1;}",
            "fn main(){let a:u8=1;if a{}}",
            "fn main(){let a:bool=false&&1;}",
            "fn main(){let a:bool=false&&(true==1);}",
            "fn main(){let a:bool=true;let b:bool=a<2;}",
        ]{assert!(build(source,TARGET,CLOCK_HZ).is_err(),"{source}");}
    }
    #[test] fn all_classic_profiles_compile_typed_bool(){
        for d in crate::DEVICES{assert!(build("fn main(){let b:bool=true;if b{gpio_high();}loop{}}",d.id,CLOCK_HZ).is_ok(),"{}",d.id);}
    }
}

#[cfg(test)]
mod cep07b_scalar_abi_tests {
    use crate::{build,simulator::Machine,TARGET,CLOCK_HZ,DEVICES};
    fn run(source:&str)->u8{
        let b=build(source,TARGET,CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();
        assert!(m.stack.is_empty());m.latch(8)
    }
    #[test] fn bool_return_and_mixed_arguments(){
        let source="fn greater(a:u8,b:u8)->bool{a>b} fn choose(flag:bool,x:u8,y:u8)->u8{let mut n:u8=y;if flag{n=x;}n} fn main(){let v:u8=choose(greater(5,2),42,99);write_reg(PORTD,v);loop{}}";
        assert_eq!(run(source),42);
    }
    #[test] fn bool_calls_short_circuit_and_equality(){
        let source="fn probe()->bool{write_reg(PORTD,99);true} fn invert(x:bool)->bool{!x} fn main(){write_reg(PORTD,7);let a:bool=false&&probe();let b:bool=true||probe();if invert(a)==b{loop{}}write_reg(PORTD,55);loop{}}";
        assert_eq!(run(source),7);
        assert_eq!(run("fn probe()->bool{write_reg(PORTD,99);true} fn main(){if probe(){loop{}}}"),99);
    }
    #[test] fn nested_mixed_calls_preserve_live_byte_operands(){
        let source="fn pred(x:u8)->bool{x==3} fn choose(b:bool,v:u8)->u8{let mut n:u8=0;if b{n=v;}n} fn main(){let x:u8=10u8.wrapping_add(choose(pred(3),choose(pred(3),32)));write_reg(PORTD,x);loop{}}";
        assert_eq!(run(source),42);
    }
    #[test] fn rejects_type_mismatch_in_calls_and_returns(){
        for source in [
            "fn f(b:bool){} fn main(){f(1);}",
            "fn f(a:u8){} fn main(){f(true);}",
            "fn f()->bool{1} fn main(){}",
            "fn f()->u8{true} fn main(){}",
            "fn f()->bool{true} fn main(){let x:u8=f();}",
            "fn f()->u8{1} fn main(){let x:bool=f();}",
            "fn f(b:bool)->bool{b} fn main(){let x:bool=false&&f(1);}",
            "fn f()->bool{f()} fn main(){}",
            "fn main()->bool{true}",
        ] {assert!(build(source,TARGET,CLOCK_HZ).is_err(),"{source}");}
    }
    #[test] fn mixed_scalar_abi_all_classic_profiles(){
        for d in DEVICES{
            assert!(build("fn f(a:bool,b:u8)->bool{a&&b==7} fn main(){if f(true,7){gpio_high();}loop{}}",d.id,CLOCK_HZ).is_ok(),"{}",d.id);
        }
    }
}

#[cfg(test)]
mod cep07c_inference_tests {
    use crate::{build,simulator::Machine,TARGET,CLOCK_HZ,DEVICES};
    fn run(source:&str)->u8{
        let b=build(source,TARGET,CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();
        assert!(m.stack.is_empty());m.latch(8)
    }
    #[test] fn infer_bool_byte_and_comparison(){
        assert_eq!(run("fn main(){let mut n=10u8;let enabled=true;let mut go=enabled&&n<12;while go{n=n.wrapping_add(1);go=n<12;}if !go{write_reg(PORTD,n);}loop{}}"),12);
    }
    #[test] fn infer_calls_constants_fields_and_indices(){
        let source="const LIMIT:u8=7;struct Pair{a:u8,b:u8} fn f(x:u8)->bool{x==LIMIT} fn main(){let p:Pair=Pair{a:7,b:9};let a:[u8;2]=[4,35];let x=p.a;let ok=f(x);let y=a[1];let z=LIMIT;if ok{write_reg(PORTD,y.wrapping_add(z));}loop{}}";
        assert_eq!(run(source),42);
    }
    #[test] fn typed_and_inferred_legacy_hex_match(){
        let explicit="fn main(){let n:u8=10u8;let b:bool=n<20;if b{write_reg(PORTD,n);}loop{}}";
        let inferred="fn main(){let n=10u8;let b=n<20;if b{write_reg(PORTD,n);}loop{}}";
        for d in DEVICES.iter().filter(|d|d.port_d){
            assert_eq!(build(explicit,d.id,CLOCK_HZ).unwrap().hex,build(inferred,d.id,CLOCK_HZ).unwrap().hex);
        }
    }
    #[test] fn inference_rejects_unanchored_or_invalid_types(){
        for source in [
            "fn main(){let n=10;}",
            "fn main(){let b=1<2;}",
            "fn main(){let n=256u8;}",
            "fn main(){let n=10i32;}",
            "fn main(){let b=true==1;}",
            "fn main(){let b=true&&1u8;}",
            "fn main(){let a=1u8;let b=a==true;}",
            "fn main(){let n=1.wrapping_add(2);}",
            "fn main(){let a=[1u8,2u8];}",
            "fn f(){} fn main(){let x=f();}",
            "fn f(x:u8)->u8{x} fn main(){let x=f(true);}",
            "fn main(){let n=10u8;n=11;}",
            "fn main(){let mut n=10u8;n=false;}",
        ]{assert!(build(source,TARGET,CLOCK_HZ).is_err(),"{source}");}
    }
    #[test] fn inferred_scalar_all_classic_profiles(){
        for d in DEVICES{
            assert!(build("fn main(){let n=7u8;let b=n==7;if b{gpio_high();}loop{}}",d.id,CLOCK_HZ).is_ok(),"{}",d.id);
        }
    }
}
