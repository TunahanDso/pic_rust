//! Fixed-point dataflow kernel for a future source CFG. Not wired to the
//! native access observations: those do not have sound source edge semantics.
use std::collections::{BTreeSet,VecDeque};

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) enum Op{Read(usize),Initialize(usize),Move(usize),StorageDead(usize)}
#[derive(Clone,Debug)]
pub(crate) struct Block{pub ops:Vec<Op>,pub successors:Vec<usize>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct ReadError{pub block:usize,pub operation:usize,pub binding:usize}
#[derive(Clone,Debug)]
pub(crate) struct Facts{
    pub initialized_in:Vec<Option<BTreeSet<usize>>>,
    pub initialized_out:Vec<Option<BTreeSet<usize>>>,
    pub live_in:Vec<BTreeSet<usize>>,
    pub live_out:Vec<BTreeSet<usize>>,
    pub invalid_reads:Vec<ReadError>,
}
fn transfer(set:&mut BTreeSet<usize>,op:&Op){
    match *op{
        Op::Initialize(id)=>{set.insert(id);}
        Op::Move(id)|Op::StorageDead(id)=>{set.remove(&id);}
        Op::Read(_)=>{}
    }
}
/// Whole-binding analysis of an explicitly supplied, validated graph.
/// A move consumes initialization, a read does not. At joins, definite
/// initialization is intersection; liveness is union. Unreachable blocks
/// produce no diagnostics. A caller must supply scope-exit and unwind edges.
pub(crate) fn analyze(blocks:&[Block],entry:usize,initial:BTreeSet<usize>)->Result<Facts,String>{
    let n=blocks.len();
    if entry>=n||blocks.iter().flat_map(|b|&b.successors).any(|s|*s>=n){
        return Err("invalid dataflow graph".into())
    }
    let mut initialized_in:Vec<Option<BTreeSet<usize>>>=vec![None;n];
    let mut initialized_out=vec![None;n];
    initialized_in[entry]=Some(initial);
    let mut work=VecDeque::from([entry]);
    while let Some(b)=work.pop_front(){
        let mut out=initialized_in[b].as_ref().unwrap().clone();
        for op in &blocks[b].ops{transfer(&mut out,op);}
        if initialized_out[b].as_ref()==Some(&out){continue}
        initialized_out[b]=Some(out.clone());
        for &s in &blocks[b].successors{
            let merged=match &initialized_in[s]{
                Some(old)=>old.intersection(&out).copied().collect(),
                None=>out.clone(),
            };
            if initialized_in[s].as_ref()!=Some(&merged){
                initialized_in[s]=Some(merged);work.push_back(s);
            }
        }
    }
    let mut invalid_reads=Vec::new();
    for (b,block) in blocks.iter().enumerate(){
        let Some(mut state)=initialized_in[b].clone() else{continue};
        for (i,op) in block.ops.iter().enumerate(){
            if let Op::Read(id)|Op::Move(id)=*op{
                if !state.contains(&id){invalid_reads.push(ReadError{block:b,operation:i,binding:id});}
            }
            transfer(&mut state,op);
        }
    }
    let mut live_in=vec![BTreeSet::new();n];
    let mut live_out=live_in.clone();
    loop{
        let mut changed=false;
        for b in (0..n).rev(){
            if initialized_in[b].is_none(){continue}
            let out:BTreeSet<_>=blocks[b].successors.iter().flat_map(|s|live_in[*s].iter().copied()).collect();
            let mut incoming=out.clone();
            for op in blocks[b].ops.iter().rev(){
                match *op{
                    Op::Initialize(id)|Op::StorageDead(id)=>{incoming.remove(&id);}
                    Op::Read(id)|Op::Move(id)=>{incoming.insert(id);}
                }
            }
            if incoming!=live_in[b]||out!=live_out[b]{
                live_in[b]=incoming;live_out[b]=out;changed=true;
            }
        }
        if !changed{break}
    }
    Ok(Facts{initialized_in,initialized_out,live_in,live_out,invalid_reads})
}

#[cfg(test)]
mod tests{
    use super::*;
    fn block(ops:Vec<Op>,successors:Vec<usize>)->Block{Block{ops,successors}}
    #[test]fn move_on_one_branch_invalidates_join(){
        let graph=[block(vec![Op::Initialize(0)],vec![1,2]),block(vec![Op::Move(0)],vec![3]),block(vec![],vec![3]),block(vec![Op::Read(0)],vec![])];
        let r=analyze(&graph,0,BTreeSet::new()).unwrap();
        assert_eq!(r.invalid_reads,vec![ReadError{block:3,operation:0,binding:0}]);
        assert!(!r.initialized_in[3].as_ref().unwrap().contains(&0));
        assert!(r.live_out[0].contains(&0));
        assert!(!r.live_in[0].contains(&0));
    }
    #[test]fn reinitialize_on_all_paths_is_valid(){
        let graph=[block(vec![Op::Initialize(0)],vec![1,2]),block(vec![Op::Move(0),Op::Initialize(0)],vec![3]),block(vec![],vec![3]),block(vec![Op::Read(0)],vec![])];
        let r=analyze(&graph,0,BTreeSet::new()).unwrap();
        assert!(r.invalid_reads.is_empty());
        assert!(r.initialized_in[3].as_ref().unwrap().contains(&0));
    }
    #[test]fn loop_fixed_point_and_unreachable(){
        let graph=[block(vec![],vec![1]),block(vec![Op::Read(0),Op::Move(0)],vec![1,2]),block(vec![],vec![]),block(vec![Op::Read(9)],vec![])];
        let r=analyze(&graph,0,BTreeSet::from([0])).unwrap();
        assert_eq!(r.invalid_reads.len(),2);
        assert!(r.initialized_in[3].is_none());
        assert!(r.live_in[1].contains(&0));
    }
    #[test]fn storage_dead_and_bad_edges(){
        let graph=[block(vec![Op::Initialize(0),Op::StorageDead(0),Op::Read(0)],vec![])];
        assert_eq!(analyze(&graph,0,BTreeSet::new()).unwrap().invalid_reads.len(),1);
        assert!(analyze(&[block(vec![],vec![1])],0,BTreeSet::new()).is_err());
    }
}
