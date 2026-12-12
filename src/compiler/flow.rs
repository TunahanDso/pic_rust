//! CEP-07D1: source binding identities and a symbolic native CFG.
//! Addresses are instruction indices before page relocation, not final PCs.
//! This is an inspection layer, not a source MIR or a borrow checker.
use super::{I,B,O,L,Dest,Layout};
use std::collections::BTreeSet;
use super::place::{PlaceAccess,PlaceType};
use super::{Scalar,FieldType};

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum BindingLayout { U8, Bool, U16, U32, Usize, ByteArray(u8), WideArray(u8,u8), UsizeArray(u8), UnitRecord(String), ByteRecord(String,Vec<String>), ScalarRecord(String,Vec<(String,PlaceType)>), Reference{target:super::place::Place,mutable:bool,pointee:PlaceType}, ReferenceParameter{mutable:bool,pointee:PlaceType}, CopyEnum(String,Vec<(String,bool)>), EnumRecord(String,Vec<(String,BindingLayout)>), AggregateRecord(String,Vec<(String,BindingLayout)>), RecordReferenceParameter{record:String,mutable:bool}, SharedU16SliceParameter, DynReferenceParameter{trait_name:String,mutable:bool} }
impl From<&Layout> for BindingLayout{
    fn from(layout:&Layout)->Self{
        match layout{
            Layout::DynReference(n,m)=>Self::DynReferenceParameter{trait_name:n.clone(),mutable:*m},
            Layout::SliceU16=>Self::SharedU16SliceParameter,
            Layout::RecordReference(n,m)=>Self::RecordReferenceParameter{record:n.clone(),mutable:*m},
            Layout::Enum(e)=>Self::CopyEnum(e.name.clone(),e.variants.clone()),
            Layout::ReferenceParam(ty,mutable)=>Self::ReferenceParameter{mutable:*mutable,pointee:super::reference::place_type(*ty)},
            Layout::Reference(l)=>Self::Reference{target:l.place.clone(),mutable:l.mutable,pointee:super::reference::place_type(l.ty)},
            Layout::Byte=>Self::U8,Layout::Bool=>Self::Bool,Layout::Wide(2)=>Self::U16,Layout::Wide(super::wide::USIZE)=>Self::Usize,Layout::Wide(_)=>Self::U32,
            Layout::Array(n)=>Self::ByteArray(*n),Layout::WideArray(n,super::wide::USIZE)=>Self::UsizeArray(*n),Layout::WideArray(n,w)=>Self::WideArray(*n,*w),Layout::Record(name,fields)=>if fields.is_empty(){Self::UnitRecord(name.clone())}else if fields.iter().all(|(_,t)|*t==FieldType::Scalar(Scalar::Byte)){Self::ByteRecord(name.clone(),fields.iter().map(|(n,_)|n.clone()).collect())}else if fields.iter().all(|(_,t)|matches!(t,FieldType::Scalar(_))){Self::ScalarRecord(name.clone(),fields.iter().map(|(n,t)|(n.clone(),match t{FieldType::Scalar(t)=>super::reference::place_type(*t),_=>unreachable!()})).collect())}else{let members=fields.iter().map(|(n,t)|(n.clone(),match t{FieldType::Scalar(t)=>Self::from(&t.layout()),FieldType::Enum(e)=>Self::CopyEnum(e.name.clone(),e.variants.clone()),FieldType::Array(n,Scalar::Byte)=>Self::ByteArray(*n),FieldType::Array(n,Scalar::Wide(w))=>Self::from(&Layout::WideArray(*n,*w)),FieldType::Array(_,Scalar::Bool)=>unreachable!()})).collect();if fields.iter().any(|(_,t)|matches!(t,FieldType::Array(_, _))){Self::AggregateRecord(name.clone(),members)}else{Self::EnumRecord(name.clone(),members)}},
        }
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BindingInfo{
    pub id:usize,
    pub function:String,
    pub name:String,
    pub layout:BindingLayout,
    pub mutable:bool,
    pub parameter:bool,
    pub line:usize,
    pub column:usize,
    pub bank_zero_address:u8,
    pub storage_begin:usize,
    pub lexical_end:Option<usize>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EdgeKind{Fallthrough,Jump,SkipNotTaken,SkipTaken,Call,CallContinuation}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Edge{pub kind:EdgeKind,pub target:usize}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BasicBlock{
    pub start:usize,
    pub end_exclusive:usize,
    pub successors:Vec<Edge>,
    // A direct write to PCL can redirect execution; this block is not
    // represented as if ordinary static fallthrough were guaranteed.
    pub dynamic_exit:bool,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FlowReport{
    pub symbolic_instruction_count:usize,
    pub bindings:Vec<BindingInfo>,
    pub accesses:Vec<PlaceAccess>,
    pub blocks:Vec<BasicBlock>,
    pub function_entries:Vec<(String,usize)>,
    pub interrupt_entry:Option<usize>,
    pub reset_entry:usize,
}
fn dynamic_pc(i:I)->bool{
    match i{
        I::Movwf(2)|I::Clrf(2)|I::Byte(_,2,Dest::F)|I::Bit(B::Bcf|B::Bsf,2,_)=>true,
        // INDF writes may indirectly address PCL; conservatively stop.
        I::Movwf(0)|I::Clrf(0)|I::Byte(_,0,Dest::F)|I::Bit(B::Bcf|B::Bsf,0,_)=>true,
        _=>false,
    }
}
fn edges(i:I,pc:usize,n:usize)->Vec<Edge>{
    let mut out=Vec::new();
    let mut push=|kind,target|{if target<n{out.push(Edge{kind,target});}};
    if dynamic_pc(i){return out}
    match i{
        I::Goto(a)=>push(EdgeKind::Jump,a as usize),
        I::Call(a)=>{push(EdgeKind::Call,a as usize);push(EdgeKind::CallContinuation,pc+1);}
        I::Return|I::Retfie|I::Literal(L::Retlw,_)=>{},
        I::Bit(B::Btfsc|B::Btfss,_,_)|I::Byte(O::Decfsz|O::Incfsz,_,_)=>{
            push(EdgeKind::SkipNotTaken,pc+1);push(EdgeKind::SkipTaken,pc+2);
        }
        _=>push(EdgeKind::Fallthrough,pc+1),
    }
    out
}
pub(super) fn report(code:&[I],bindings:Vec<BindingInfo>,mut function_entries:Vec<(String,usize)>,interrupt_entry:Option<usize>,accesses:Vec<PlaceAccess>)->FlowReport{
    let n=code.len();
    let mut leaders=BTreeSet::new();
    if n>0{leaders.insert(0);}
    for (_,pc) in &function_entries{if *pc<n{leaders.insert(*pc);}}
    if let Some(pc)=interrupt_entry{if pc<n{leaders.insert(pc);}}
    for (pc,&i) in code.iter().enumerate(){
        let boundary=dynamic_pc(i)||matches!(i,I::Goto(_)|I::Call(_)|I::Return|I::Retfie|I::Literal(L::Retlw,_)|I::Bit(B::Btfsc|B::Btfss,_,_)|I::Byte(O::Decfsz|O::Incfsz,_,_));
        if boundary{
            if pc+1<n{leaders.insert(pc+1);}
            for e in edges(i,pc,n){leaders.insert(e.target);}
        }
    }
    let starts:Vec<_>=leaders.into_iter().collect();
    let blocks=starts.iter().enumerate().map(|(index,&start)|{
        let end=starts.get(index+1).copied().unwrap_or(n);
        let last=code[end-1];
        BasicBlock{start,end_exclusive:end,successors:edges(last,end-1,n),dynamic_exit:dynamic_pc(last)}
    }).collect();
    function_entries.sort_by_key(|(_,pc)|*pc);
    FlowReport{symbolic_instruction_count:n,bindings,accesses,blocks,function_entries,interrupt_entry,reset_entry:0}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn skip_edges_and_call_continuation(){
        let code=[I::Bit(B::Btfsc,3,2),I::Goto(4),I::Call(5),I::Goto(4),I::Goto(4),I::Return];
        let r=report(&code,vec![],vec![("helper".into(),5)],None,vec![]);
        let b=|pc|r.blocks.iter().find(|b|b.start==pc).unwrap();
        assert_eq!(b(0).successors,vec![Edge{kind:EdgeKind::SkipNotTaken,target:1},Edge{kind:EdgeKind::SkipTaken,target:2}]);
        assert_eq!(b(2).successors,vec![Edge{kind:EdgeKind::Call,target:5},Edge{kind:EdgeKind::CallContinuation,target:3}]);
        assert!(b(5).successors.is_empty());
    }
    #[test]fn dynamic_pc_does_not_claim_fallthrough(){
        let r=report(&[I::Movwf(2),I::Nop,I::Return],vec![],vec![],None,vec![]);
        assert!(r.blocks[0].dynamic_exit);
        assert!(r.blocks[0].successors.is_empty());
        assert_eq!(r.blocks[1].start,1);
    }
}
