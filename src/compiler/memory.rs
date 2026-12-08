//! Static data and hardware-return-stack budgets for classic PIC16.
//! Interrupt policies are internal F887 experiments, not public compiler modes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct MemoryLayout {
 pub vars_start:u8,pub vars_end:u8, // exclusive
 pub scratch_start:u8,pub scratch_len:u8,pub temp:u8,
 pub max_calls:usize,pub leaf:bool,
}
impl Default for MemoryLayout{
 fn default()->Self{Self{vars_start:0x20,vars_end:0x70,scratch_start:0x73,scratch_len:13,temp:0x72,max_calls:7,leaf:false}}
}
impl MemoryLayout{
 pub fn interrupt_main()->Self{Self{vars_start:0x20,vars_end:0x60,scratch_start:0x73,scratch_len:10,temp:0x72,max_calls:6,leaf:false}}
 pub fn interrupt_leaf()->Self{Self{vars_start:0x69,vars_end:0x70,scratch_start:0x60,scratch_len:8,temp:0x68,max_calls:0,leaf:true}}
 pub fn scratch(self,index:u8)->Result<u8,String>{
    if index>=self.scratch_len{return Err("expression nesting exceeds scratch RAM".into());}
    Ok(self.scratch_start+index)
 }
 pub fn allocation(self,next:u8)->Result<u8,String>{
    if next<self.vars_start||next>=self.vars_end{return Err("bank-zero variable RAM exhausted".into());}
    Ok(next)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn ranges_do_not_overlap(){
    let main=MemoryLayout::interrupt_main();let leaf=MemoryLayout::interrupt_leaf();
    let mut used=[false;128];
    for a in (main.vars_start..main.vars_end).chain(leaf.vars_start..leaf.vars_end)
       .chain(main.scratch_start..main.scratch_start+main.scratch_len)
       .chain(leaf.scratch_start..leaf.scratch_start+leaf.scratch_len)
       .chain([main.temp,leaf.temp,0x70,0x71,crate::interrupt_abi::SAVE_W,crate::interrupt_abi::SAVE_STATUS,crate::interrupt_abi::SAVE_PCLATH]){
        assert!(!used[a as usize],"overlap at {a:02x}");used[a as usize]=true;
    }
    assert!(used[0x20..0x80].iter().all(|x|*x));
    assert_eq!(main.max_calls+1/*delay*/+1/*interrupt*/,crate::device::STACK_DEPTH);
 }
}
