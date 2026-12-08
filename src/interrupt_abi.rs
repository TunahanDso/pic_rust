//! CEP-03A: experimental F887 leaf ISR context sequences.
//! Not linked into compiler output. Requires an ISR-aware allocator reserving
//! 0x7d..0x7f across the entire image; internal CEP-03B policies reserve them,
//! but the public compiler still uses its original normal layout.
use crate::{device::{STATUS,PCLATH},pic16::{Instruction as I,ByteOp as O,BitOp as B,Dest}};
pub(crate) const SAVE_W:u8=0x7d;
pub(crate) const SAVE_STATUS:u8=0x7e;
pub(crate) const SAVE_PCLATH:u8=0x7f;
pub(crate) fn enter()->[I;8]{
    [I::Movwf(SAVE_W),I::Byte(O::Swapf,STATUS,Dest::W),I::Movwf(SAVE_STATUS),
     I::Byte(O::Movf,PCLATH,Dest::W),I::Movwf(SAVE_PCLATH),I::Clrf(PCLATH),
     I::Bit(B::Bcf,STATUS,5),I::Bit(B::Bcf,STATUS,6)]
}
pub(crate) fn leave()->[I;7]{
    [I::Byte(O::Movf,SAVE_PCLATH,Dest::W),I::Movwf(PCLATH),
     I::Byte(O::Swapf,SAVE_STATUS,Dest::W),I::Movwf(STATUS),
     I::Byte(O::Swapf,SAVE_W,Dest::F),I::Byte(O::Swapf,SAVE_W,Dest::W),I::Retfie]
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn context_words_match_independent_fixture(){
        assert_eq!(enter().map(|i|i.encode().unwrap()),[0x00fd,0x0e03,0x00fe,0x080a,0x00ff,0x018a,0x1283,0x1303]);
        assert_eq!(leave().map(|i|i.encode().unwrap()),[0x087f,0x008a,0x0e7e,0x0083,0x0efd,0x0e7d,0x0009]);
    }
}
