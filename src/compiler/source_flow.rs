//! CEP-07D4: structured source CFG for the already supported native subset.
//! The native compiler validates the source first. This separate inspection
//! pass does not authorize new syntax or replace native lowering.
use super::{dataflow::{self,Block,Op,Facts},flow::BindingInfo,ident,located,R};
use std::collections::{BTreeMap,BTreeSet};
use syn::{Expr,Stmt,Pat,Item,ItemFn,BinOp,Lit};
use syn::spanned::Spanned;

#[derive(Clone,Debug)]
pub struct SourceFunctionFlow{
    pub function:String,
    pub entry:usize,
    pub blocks:Vec<Block>,
    pub facts:Facts,
}
#[derive(Clone,Debug)]
pub struct SourceFlowReport{
    pub bindings:Vec<BindingInfo>,
    pub functions:Vec<SourceFunctionFlow>,
}
#[derive(Clone,Copy)]
struct LoopTarget{head:usize,exit:usize,scope_depth:usize}
struct Builder<'a>{
    catalog:&'a [BindingInfo],
    blocks:Vec<Block>,
    scopes:Vec<BTreeMap<String,usize>>,
    loops:Vec<LoopTarget>,
    current:usize,
    conservative:bool,
}
impl<'a> Builder<'a>{
    fn new(catalog:&'a [BindingInfo],conservative:bool)->Self{
        Self{catalog,blocks:vec![Block{ops:vec![],successors:vec![]}],scopes:vec![BTreeMap::new()],loops:vec![],current:0,conservative}
    }
    fn fresh(&mut self)->usize{
        let id=self.blocks.len();self.blocks.push(Block{ops:vec![],successors:vec![]});id
    }
    fn edge(&mut self,target:usize){
        let edges=&mut self.blocks[self.current].successors;
        if !edges.contains(&target){edges.push(target);}
    }
    fn op(&mut self,op:Op){self.blocks[self.current].ops.push(op);}
    fn find(&self,name:&str)->Option<usize>{self.scopes.iter().rev().find_map(|s|s.get(name).copied()).or_else(||self.catalog.iter().find(|b|b.function==super::globals::GLOBAL_SCOPE&&b.name==name).map(|b|b.id))}
    fn scope_end(&mut self,depth:usize){
        let ids:Vec<_>=self.scopes[depth..].iter().rev().flat_map(|s|s.values().copied()).collect();
        for id in ids{self.op(Op::StorageDead(id));}
    }
    fn block(&mut self,b:&syn::Block)->R<()>{
        self.scopes.push(BTreeMap::new());
        for s in &b.stmts{self.stmt(s)?;}
        self.scope_end(self.scopes.len()-1);self.scopes.pop();Ok(())
    }
    fn stmt(&mut self,s:&Stmt)->R<()>{
        match s{
            Stmt::Local(l)=>{
                let p=match &l.pat{Pat::Type(t)=>&*t.pat,p=>p};
                if matches!(p,Pat::Wild(_)){let init=l.init.as_ref().ok_or("source flow: missing initializer")?;if let Expr::Macro(m)=&*init.expr{for arg in super::formatting::macro_args(&m.mac)?{self.value(&arg)?;}return Ok(())}return Err("source flow: unsupported wildcard".into())}
                let Pat::Ident(p)=p else{return Err("source flow: unsupported pattern".into())};
                let init=l.init.as_ref().ok_or("source flow: missing initializer")?;
                let pos=p.ident.span().start();let name=p.ident.to_string();
                let id=self.catalog.iter().find(|b|!b.parameter&&b.name==name&&b.line==pos.line&&b.column==pos.column+1)
                    .ok_or("source flow: binding identity mismatch")?.id;
                let record_move=self.catalog.iter().any(|b|b.id==id&&matches!(&b.layout,super::flow::BindingLayout::UnitRecord(_)|super::flow::BindingLayout::ByteRecord(_, _)|super::flow::BindingLayout::ScalarRecord(_, _)|super::flow::BindingLayout::EnumRecord(_, _)|super::flow::BindingLayout::AggregateRecord(_, _)));
                if record_move&&matches!(&*init.expr,Expr::Path(_))&&ident(&init.expr).ok().and_then(|n|self.find(&n)).is_some(){
                    let from=self.find(&ident(&init.expr)?).ok_or("source flow: missing record move source")?;
                    self.op(Op::Move(from));
                }else{self.value(&init.expr)?;}
                self.op(Op::Initialize(id));self.scopes.last_mut().unwrap().insert(name,id);Ok(())
            }
            Stmt::Expr(e,_)=>self.statement(e),
            _=>Err("source flow: unsupported statement".into()),
        }
    }
    fn read_path(&mut self,e:&Expr)->R<()>{
        if let Expr::Path(p)=e{if super::enumeration::variant_path(&p.path).is_some(){return Ok(())}}
        let name=ident(e)?;
        if let Some(id)=self.find(&name){self.op(Op::Read(id));}
        // Nonlocals have already been validated by native lowering (constants).
        Ok(())
    }
    fn value(&mut self,e:&Expr)->R<()>{
        match e{
            Expr::Lit(_)=>Ok(()),
            Expr::Path(_)=>self.read_path(e),
            Expr::Paren(p)=>self.value(&p.expr),
            Expr::Unsafe(b)=>self.value(super::globals::unsafe_tail(b)?),
            Expr::Cast(c)=>self.value(&c.expr),
            Expr::Reference(r)=>self.value(&r.expr),
            Expr::Range(r)=>{if let Some(s)=&r.start{self.value(s)?;}if let Some(e)=&r.end{self.value(e)?;}Ok(())},
            Expr::Match(m)=>self.match_flow(m,false),
            Expr::Unary(u)=>self.value(&u.expr),
            Expr::Binary(b) if matches!(b.op,BinOp::And(_)|BinOp::Or(_))=>{
                let yes=self.fresh();let no=self.fresh();let join=self.fresh();
                self.condition(e,yes,no)?;
                self.current=yes;self.edge(join);self.current=no;self.edge(join);self.current=join;Ok(())
            }
            Expr::Binary(b)=>{self.value(&b.left)?;self.value(&b.right)},
            Expr::Field(f)=>self.read_path(&f.base),
            Expr::Index(i)=>{self.value(&i.index)?;self.value(&i.expr)},
            Expr::Array(a)=>{for e in &a.elems{self.value(e)?;}Ok(())},
            Expr::Repeat(a)=>self.value(&a.expr),
            Expr::Struct(s)=>{for f in &s.fields{self.value(&f.expr)?;}Ok(())},
            Expr::MethodCall(m) if m.method=="sum"&&super::iterator::reduction_parts(m).is_ok()=>self.value(super::iterator::reduction_parts(m)?),
            Expr::MethodCall(m)=>{self.value(&m.receiver)?;for a in &m.args{self.value(a)?;}Ok(())},
            Expr::Call(c)=>{
                if let Expr::Path(p)=&*c.func{if super::enumeration::variant_path(&p.path).is_some(){for a in &c.args{self.value(a)?;}return Ok(())}}
                let name=super::volatile::call_name(&c.func)?;
                match name.as_str(){
                    "read_volatile"=>self.value(&c.args[0]),
                    "write_volatile"=>{self.value(&c.args[1])?;self.value(&c.args[0])},
                    "read_reg"=>Ok(()),
                    "write_reg"=>self.value(&c.args[1]),
                    "hal_uart_receive"=>{
                        let dest=ident(&c.args[0])?;
                        let id=self.find(&dest).ok_or("source flow: missing UART destination")?;
                        self.op(Op::Initialize(id));Ok(())
                    }
                    _=>{for a in &c.args{self.value(a)?;}Ok(())}
                }
            }
            _=>Err(located("source flow: unsupported value expression".into(),e.span())),
        }
    }
    fn condition(&mut self,e:&Expr,yes:usize,no:usize)->R<()>{
        match e{
            Expr::Paren(p)=>self.condition(&p.expr,yes,no),
            Expr::Lit(l) if matches!(&l.lit,Lit::Bool(_))=>{
                if self.conservative{self.edge(yes);self.edge(no);}else if let Lit::Bool(b)=&l.lit{self.edge(if b.value{yes}else{no});}Ok(())
            }
            Expr::Unary(u) if matches!(u.op,syn::UnOp::Not(_))=>self.condition(&u.expr,no,yes),
            Expr::Binary(b) if matches!(b.op,BinOp::And(_))=>{
                let rhs=self.fresh();self.condition(&b.left,rhs,no)?;self.current=rhs;self.condition(&b.right,yes,no)
            }
            Expr::Binary(b) if matches!(b.op,BinOp::Or(_))=>{
                let rhs=self.fresh();self.condition(&b.left,yes,rhs)?;self.current=rhs;self.condition(&b.right,yes,no)
            }
            _=>{self.value(e)?;self.edge(yes);self.edge(no);Ok(())}
        }
    }
    fn match_flow(&mut self,m:&syn::ExprMatch,unit:bool)->R<()>{
        self.value(&m.expr)?;
        let join=self.fresh();
        for a in &m.arms{
            let hit=self.fresh();let miss=self.fresh();
            self.edge(hit);self.edge(miss);self.current=hit;
            self.scopes.push(BTreeMap::new());
            // The native pass validates patterns; one binding is possible per arm.
            fn payload(p:&Pat)->Option<&syn::Ident>{match p{Pat::TupleStruct(t)=>match t.elems.first(){Some(Pat::Ident(i))=>Some(&i.ident),_=>None},Pat::Or(o)=>o.cases.first().and_then(payload),_=>None}}
            if let Some(name)=payload(&a.pat){
                let pos=name.span().start();let n=name.to_string();
                let id=self.catalog.iter().find(|b|b.name==n&&b.line==pos.line&&b.column==pos.column+1).ok_or("source flow: missing pattern binding")?.id;
                self.op(Op::Initialize(id));self.scopes.last_mut().unwrap().insert(n,id);
            }
            if let Some((_,g))=&a.guard{
                let yes=self.fresh();let no=self.fresh();self.condition(g,yes,no)?;
                self.current=no;self.scope_end(self.scopes.len()-1);self.edge(miss);self.current=yes;
            }
            if unit{self.statement(&a.body)?;}else{self.value(&a.body)?;}
            self.scope_end(self.scopes.len()-1);self.scopes.pop();self.edge(join);self.current=miss;
        }
        // Exhaustiveness was checked by native lowering; no unmatched join.
        self.current=join;Ok(())
    }
    fn statement(&mut self,e:&Expr)->R<()>{
        match e{
            Expr::Return(r)=>{
                if let Some(v)=&r.expr{self.value(v)?;}
                self.scope_end(0);
                // Function exit has no successor. Later syntax stays in an unreachable block.
                self.current=self.fresh();Ok(())
            }
            Expr::Assign(a)=>{
                self.value(&a.right)?;
                match &*a.left{
                    Expr::Unary(u) if matches!(u.op,syn::UnOp::Deref(_))=>self.value(&u.expr),
                    Expr::Index(i)=>{self.value(&i.index)?;self.value(&i.expr)},
                    Expr::Field(f)=>self.read_path(&f.base),
                    _=>{
                        let id=self.find(&ident(&a.left)?).ok_or("source flow: missing assignment target")?;
                        self.op(Op::Initialize(id));Ok(())
                    }
                }
            }
            Expr::Match(m)=>self.match_flow(m,true),
            Expr::Unsafe(b)=>self.block(&b.block),
            Expr::Block(b)=>self.block(&b.block),
            Expr::If(i)=>{
                let yes=self.fresh();let no=self.fresh();let join=self.fresh();
                self.condition(&i.cond,yes,no)?;
                self.current=yes;self.block(&i.then_branch)?;self.edge(join);
                self.current=no;if let Some((_,e))=&i.else_branch{self.statement(e)?;}
                self.edge(join);self.current=join;Ok(())
            }
            Expr::While(w)=>self.loop_body(Some(&w.cond),&w.body),
            Expr::Loop(l)=>self.loop_body(None,&l.body),
            Expr::Break(_)|Expr::Continue(_)=>{
                let t=*self.loops.last().ok_or("source flow: loop exit outside loop")?;
                self.scope_end(t.scope_depth);
                self.edge(if matches!(e,Expr::Break(_)){t.exit}else{t.head});
                // Lower later source statements into a disconnected block.
                self.current=self.fresh();Ok(())
            }
            _=>self.value(e),
        }
    }
    fn loop_body(&mut self,cond:Option<&Expr>,body:&syn::Block)->R<()>{
        let head=self.fresh();let inner=self.fresh();let exit=self.fresh();
        self.edge(head);self.current=head;
        if let Some(e)=cond{self.condition(e,inner,exit)?;}else{self.edge(inner);}
        self.current=inner;self.loops.push(LoopTarget{head,exit,scope_depth:self.scopes.len()});
        self.block(body)?;self.loops.pop();self.edge(head);self.current=exit;Ok(())
    }
}
fn function_flow(name:String,f:&ItemFn,catalog:&[BindingInfo],conservative:bool)->R<SourceFunctionFlow>{
    let mut b=Builder::new(catalog,conservative);
    let mut initial:BTreeSet<_>=catalog.iter().filter(|b|b.function==super::globals::GLOBAL_SCOPE).map(|b|b.id).collect();
    for p in catalog.iter().filter(|p|p.parameter){
        b.scopes[0].insert(p.name.clone(),p.id);initial.insert(p.id);
    }
    // Function params and body locals share the native root scope.
    let returns=matches!(&f.sig.output,syn::ReturnType::Type(_,t) if !matches!(&**t,syn::Type::Never(_)));
    for (i,s) in f.block.stmts.iter().enumerate(){
        if returns&&i+1==f.block.stmts.len(){
            match s{Stmt::Expr(Expr::Return(_),_)=>b.stmt(s)?,Stmt::Expr(e,None)=>b.value(e)?,_=>return Err("source flow: missing tail value".into())}
        }else{b.stmt(s)?;}
    }
    b.scope_end(0);
    let facts=dataflow::analyze(&b.blocks,0,initial)?;
    Ok(SourceFunctionFlow{function:name,entry:0,blocks:b.blocks,facts})
}
pub(super) fn report(source:&str,bindings:Vec<BindingInfo>)->R<SourceFlowReport>{
    report_with_policy(source,bindings,false)
}
pub(super) fn ownership_report(source:&str,bindings:Vec<BindingInfo>)->R<SourceFlowReport>{
    report_with_policy(source,bindings,true)
}
fn report_with_policy(source:&str,bindings:Vec<BindingInfo>,conservative:bool)->R<SourceFlowReport>{
    let ast=syn::parse_file(source).map_err(|e|located(e.to_string(),e.span()))?;
    let mut functions=Vec::new();
    for item in &ast.items{
        if let Item::Fn(f)=item{
            let name=f.sig.ident.to_string();
            let catalog:Vec<_>=bindings.iter().filter(|b|b.function==name||b.function==super::globals::GLOBAL_SCOPE).cloned().collect();
            functions.push(function_flow(name,f,&catalog,conservative)?);
        }else if let Item::Impl(i)=item{
            if ast.items.iter().any(|x|matches!(x,Item::Use(u) if super::formatting::write_import(u)))&&super::formatting::is_write_impl(i){super::formatting::sink(i)?;continue}
            for (name,f) in super::methods::lower_impl(i)?{
                let catalog:Vec<_>=bindings.iter().filter(|b|b.function==name||b.function==super::globals::GLOBAL_SCOPE).cloned().collect();
                functions.push(function_flow(name,&f.ast,&catalog,conservative)?);
            }
        }
    }
    Ok(SourceFlowReport{bindings,functions})
}
