//! Conservative known-bank dataflow and branch-safe redundant bit elimination.
//! Compact, statically addressed images only. Compiler-generated indirect
//! accesses have validated GPR targets; arbitrary computed-PC code is excluded.
use super::*;
type State=[Option<bool>;3];
const UNKNOWN:State=[None;3];
fn skip(i:I)->bool{matches!(i,I::Bit(B::Btfsc|B::Btfss,_,_)|I::Byte(O::Decfsz|O::Incfsz,_,_))}
fn writes(i:I,f:u8)->bool{
    matches!(i,I::Movwf(a)|I::Clrf(a)|I::Byte(_,a,Dest::F)|I::Bit(B::Bcf|B::Bsf,a,_) if a==f)
}
fn bank_bit(i:I)->Option<(usize,bool)>{
    match i{I::Bit(op@ (B::Bcf|B::Bsf),d::STATUS,b@5..=7)=>Some(((b-5)as usize,op==B::Bsf)),_=>None}
}
fn transfer(i:I,mut s:State)->State{
    if let Some((b,v))=bank_bit(i){s[b]=Some(v);}
    else if writes(i,0)||writes(i,d::STATUS)&&!matches!(i,I::Bit(_,_,_)){s=UNKNOWN;}
    s
}
fn merge(states:&mut [Option<State>],work:&mut std::collections::VecDeque<usize>,pc:usize,s:State){
    let Some(slot)=states.get_mut(pc)else{return};
    let next=match *slot{None=>s,Some(old)=>std::array::from_fn(|i|if old[i]==s[i]{old[i]}else{None})};
    if *slot!=Some(next){*slot=Some(next);work.push_back(pc);}
}
pub(super) fn compact(code:Vec<I>,entries:&[usize],interrupt:bool)->(Vec<I>,Vec<usize>){
    let n=code.len();
    if n>2048||code.iter().any(|&i|writes(i,2)){return(code,(0..=n).collect())}
    let mut states=vec![None;n];let mut work=std::collections::VecDeque::new();
    for pc in [0,4].into_iter().chain(entries.iter().copied()){merge(&mut states,&mut work,pc,UNKNOWN);}
    while let Some(pc)=work.pop_front(){
        let i=code[pc];let s=transfer(i,states[pc].unwrap());
        match i{
            I::Goto(a)=>merge(&mut states,&mut work,a as usize,s),
            I::Call(a)=>{merge(&mut states,&mut work,a as usize,UNKNOWN);merge(&mut states,&mut work,pc+1,UNKNOWN);}
            I::Return|I::Retfie|I::Literal(L::Retlw,_)=>{},
            _ if skip(i)=>{merge(&mut states,&mut work,pc+1,s);merge(&mut states,&mut work,pc+2,s);}
            _=>merge(&mut states,&mut work,pc+1,s),
        }
    }
    let mut map=vec![0;n+1];let mut out=Vec::with_capacity(n);
    for (pc,&i) in code.iter().enumerate(){
        map[pc]=out.len();
        // Fixed vectors and full ISR context prologue stay verbatim.
        // A skip always skips exactly one original instruction.
        let removable=pc>=if interrupt{12}else{5};
        let redundant=removable&&!skip(code[pc.saturating_sub(1)])&&
            bank_bit(i).is_some_and(|(b,v)|states[pc].is_some_and(|s|s[b]==Some(v)));
        if !redundant{out.push(i);}
    }
    map[n]=out.len();
    for i in &mut out{
        *i=match *i{I::Goto(a)=>I::Goto(map[a as usize]as u16),I::Call(a)=>I::Call(map[a as usize]as u16),other=>other};
    }
    (out,map)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn join_and_skip_preserve_uncertain_bank(){
        let clear=I::Bit(B::Bcf,3,5);let set=I::Bit(B::Bsf,3,5);
        let code=vec![I::Goto(5),I::Nop,I::Nop,I::Nop,I::Goto(4),clear,clear,I::Bit(B::Btfsc,3,2),set,clear,clear,I::Goto(10)];
        let (out,map)=compact(code,&[],false);
        assert_eq!(map[6],map[7]);assert_eq!(map[10],map[11]);
        assert_eq!(out[map[8]],set);assert_eq!(out[map[9]],clear);
        assert_eq!(out[map[11]],I::Goto(map[10]as u16));
    }
    #[test]fn call_and_indirect_write_invalidate_facts(){
        let clear=I::Bit(B::Bcf,3,5);
        let code=vec![I::Goto(5),I::Nop,I::Nop,I::Nop,I::Goto(4),clear,I::Call(12),clear,I::Movwf(0),clear,clear,I::Goto(11),I::Return];
        let (_,m)=compact(code,&[12],false);
        assert_eq!(m[8],m[7]+1);assert_eq!(m[10],m[9]+1);assert_eq!(m[10],m[11]);
    }
    #[test]fn computed_pc_is_not_rewritten(){
        let code=vec![I::Goto(5),I::Nop,I::Nop,I::Nop,I::Goto(4),I::Byte(O::Addwf,2,Dest::F)];
        assert_eq!(compact(code.clone(),&[],false).0,code);
    }
}
