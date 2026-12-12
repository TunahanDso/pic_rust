//! Shared checked RETLW tables for compact page-zero native images.
use super::*;
pub(super) const FALLBACK:&str="shared RETLW compact placement unavailable";
#[derive(Default)]
pub(super) struct Tables{
    pub sites:BTreeMap<Vec<u8>,Vec<(usize,bool)>>,
}
impl Tables{
    pub fn lower(&mut self,code:&mut Vec<I>,values:Vec<u8>,proven:bool){
        self.sites.entry(values).or_default().push((code.len(),proven));
        code.push(I::Nop); // fixed-width symbolic CALL, patched after bank compaction
    }
    pub fn finish(self,code:&mut Vec<I>,map:&[usize],limit:usize)->R<Vec<(String,usize)>>{
        let mut entries=Vec::new();
        let mut ordinal=0;
        for (values,sites) in self.sites{
            let n=values.len();
            if !(4..=64).contains(&n){return err(FALLBACK)}
            // ADDLW (256-n), skip if in range, trap, ADDLW n,
            // three low PCLATH bits and ADDWF PCL,F.
            let checked=sites.iter().any(|&(_,proven)|!proven);
            let header=if checked{8}else{4};
            let mut start=code.len();
            let first=start+header;
            if first/256!=(first+n-1)/256{
                // Only pad enough to put the first RETLW at the next page.
                start+=256-first%256;
            }
            if start+header+n>limit.min(2048){return err(FALLBACK)}
            code.resize(start,I::Nop);
            let fault=start+2;
            if checked{code.extend([
                I::Literal(L::Addlw,(256-n)as u8),
                I::Bit(B::Btfsc,d::STATUS,0),
                I::Goto(fault as u16),
                I::Literal(L::Addlw,n as u8),
            ]);}
            let page=(start+header)/256;
            for bit in 0..3{
                code.push(I::Bit(if page&(1<<bit)!=0{B::Bsf}else{B::Bcf},d::PCLATH,bit as u8));
            }
            code.push(I::Byte(O::Addwf,2,Dest::F));
            code.extend(values.into_iter().map(|v|I::Literal(L::Retlw,v)));
            let dispatch=start+if checked{4}else{0};
            let mixed=checked&&sites.iter().any(|&(_,proven)|proven);
            for (site,proven) in sites{
                let pc=*map.get(site).ok_or(FALLBACK)?;
                if code.get(pc)!=Some(&I::Nop){return err(FALLBACK)}
                code[pc]=I::Call(if proven{dispatch as u16}else{start as u16});
            }
            entries.push((format!("<retlw:{ordinal}>"),start));
            if mixed{entries.push((format!("<retlw-unchecked:{ordinal}>"),dispatch));}
            ordinal+=1;
        }
        Ok(entries)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn placement_across_256_word_boundary_and_dedup(){
        for base in 240..260{
            let mut code=vec![I::Nop;base];let mut t=Tables::default();
            t.lower(&mut code,vec![0,15,35,70,120,180,225,255],false);
            t.lower(&mut code,vec![0,15,35,70,120,180,225,255],false);
            let map:Vec<_>=(0..=code.len()).collect();
            let entries=t.finish(&mut code,&map,2048).unwrap();
            let start=entries[0].1;
            assert_eq!(entries.len(),1);
            assert_eq!((start+8)/256,(start+15)/256);
            assert_eq!(code[base],I::Call(start as u16));
            assert_eq!(code[base+1],code[base]);
            assert_eq!(code[start+7],I::Byte(O::Addwf,2,Dest::F));
        }
    }
    #[test]
    fn executes_at_every_near_boundary_placement(){
        let values=vec![0u8,15,35,70,120,180,225,255];
        for base in (240..260).chain(496..516).chain(1008..1028){
            for index in 0..8{
                let mut code=vec![I::Nop;base];
                code[0]=I::Goto(5);
                code[5]=I::Literal(L::Movlw,index);
                code[7]=I::Goto(7);
                let mut t=Tables::default();t.sites.insert(values.clone(),vec![(6,false)]);
                let map:Vec<_>=(0..=code.len()).collect();
                t.finish(&mut code,&map,2048).unwrap();
                let words=code.into_iter().map(|i|i.encode().unwrap()).collect();
                let mut m=crate::simulator::Machine::new("pic16f887",words).unwrap();
                m.run(40).unwrap();
                assert_eq!(m.w,values[index as usize],"base {base}, index {index}");
                assert_eq!(m.pc,7);
                assert!(m.stack.is_empty());
            }
        }
    }
    #[test]
    fn refuses_out_of_page_zero_placement(){
        let mut code=vec![I::Nop;2040];let mut t=Tables::default();
        t.lower(&mut code,vec![1,2,3,4,5,6,7,8],false);
        let map:Vec<_>=(0..=code.len()).collect();
        assert_eq!(t.finish(&mut code,&map,8192).unwrap_err(),FALLBACK);
    }
}
