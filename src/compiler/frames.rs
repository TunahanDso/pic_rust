//! Static call-frame overlay for the nonrecursive native subset.
//! Measurement is never executable: final lowering uses checked addresses.
use super::*;
#[derive(Default)]
pub(super) struct Measure{
    pub floor:u8,
    pub peaks:BTreeMap<String,u8>,
    pub calls:Vec<(String,String,u8)>,
}
impl Measure{
    pub(super) fn bases(&self,memory:MemoryLayout)->R<BTreeMap<String,u8>>{
        // The caller prefix up to its live end (including spills, borrowed
        // owners and return destination) survives the call. The callee may
        // overlap only the unused suffix. Transitive constraints protect
        // all suspended ancestors, including forwarded reference targets.
        let mut bases:BTreeMap<String,u16>=self.peaks.keys().map(|n|(n.clone(),u16::from(self.floor))).collect();
        for _ in 0..bases.len(){
            let mut changed=false;
            for (caller,callee,end) in &self.calls{
                let live=end.checked_sub(self.floor).ok_or("invalid measured caller frame")?;
                let bound=*bases.get(caller).ok_or("unknown caller frame")?+u16::from(live);
                let target=bases.get_mut(callee).ok_or("unknown callee frame")?;
                if bound>*target{*target=bound;changed=true;}
            }
            if !changed{break}
        }
        for (caller,callee,end) in &self.calls{
            if bases[callee]<bases[caller]+u16::from(end-self.floor){return err("cyclic or unsatisfied frame placement")}
        }
        let mut result=BTreeMap::new();
        for (n,base) in bases{
            let width=self.peaks[&n].checked_sub(self.floor).ok_or("invalid measured frame peak")?;
            if base+u16::from(width)>u16::from(memory.vars_end){return err("bank-zero variable RAM exhausted after call-frame placement")}
            result.insert(n,base as u8);
        }
        Ok(result)
    }
}
