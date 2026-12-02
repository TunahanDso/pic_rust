//! Classic mid-range PIC16 instruction encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest { W, F }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteOp { Addwf, Andwf, Comf, Decf, Decfsz, Incf, Incfsz, Iorwf, Movf, Rlf, Rrf, Subwf, Swapf, Xorwf }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOp { Bcf, Bsf, Btfsc, Btfss }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralOp { Addlw, Andlw, Iorlw, Movlw, Retlw, Sublw, Xorlw }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Byte(ByteOp, u8, Dest), Bit(BitOp, u8, u8), Literal(LiteralOp, u8),
    Clrf(u8), Movwf(u8), Call(u16), Goto(u16),
    Clrw, Nop, Return, Retfie, Sleep, Clrwdt,
}
impl Instruction {
    pub fn encode(self) -> Result<u16, &'static str> {
        fn file(f: u8) -> Result<u16, &'static str> {
            if f > 127 { Err("file address exceeds seven bits; select bank separately") } else { Ok(f as u16) }
        }
        Ok(match self {
            Self::Byte(op, f, d) => {
                let base = match op {
                    ByteOp::Addwf=>0x0700, ByteOp::Andwf=>0x0500, ByteOp::Comf=>0x0900,
                    ByteOp::Decf=>0x0300, ByteOp::Decfsz=>0x0B00, ByteOp::Incf=>0x0A00,
                    ByteOp::Incfsz=>0x0F00, ByteOp::Iorwf=>0x0400, ByteOp::Movf=>0x0800,
                    ByteOp::Rlf=>0x0D00, ByteOp::Rrf=>0x0C00, ByteOp::Subwf=>0x0200,
                    ByteOp::Swapf=>0x0E00, ByteOp::Xorwf=>0x0600,
                };
                base | file(f)? | if d == Dest::F { 0x80 } else { 0 }
            }
            Self::Bit(op, f, b) => {
                if b > 7 { return Err("bit index exceeds seven"); }
                let base = match op { BitOp::Bcf=>0x1000, BitOp::Bsf=>0x1400, BitOp::Btfsc=>0x1800, BitOp::Btfss=>0x1C00 };
                base | ((b as u16)<<7) | file(f)?
            }
            Self::Literal(op, k) => {
                let base = match op { LiteralOp::Addlw=>0x3E00, LiteralOp::Andlw=>0x3900,
                    LiteralOp::Iorlw=>0x3800, LiteralOp::Movlw=>0x3000, LiteralOp::Retlw=>0x3400,
                    LiteralOp::Sublw=>0x3C00, LiteralOp::Xorlw=>0x3A00 };
                base | k as u16
            }
            Self::Clrf(f)=>0x0180 | file(f)?, Self::Movwf(f)=>0x0080 | file(f)?,
            Self::Call(a) | Self::Goto(a) => {
                if a > 0x7FF { return Err("branch operand exceeds eleven bits; select page separately"); }
                (if matches!(self, Self::Call(_)) {0x2000} else {0x2800}) | a
            }
            Self::Clrw=>0x0100, Self::Nop=>0, Self::Return=>8, Self::Retfie=>9,
            Self::Sleep=>0x63, Self::Clrwdt=>0x64,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn representative_words() {
        assert_eq!(Instruction::Bit(BitOp::Bsf,3,5).encode(),Ok(0x1683));
        assert_eq!(Instruction::Byte(ByteOp::Addwf,0x20,Dest::F).encode(),Ok(0x07A0));
        assert_eq!(Instruction::Literal(LiteralOp::Movlw,255).encode(),Ok(0x30FF));
        assert_eq!(Instruction::Goto(0x7ff).encode(),Ok(0x2fff));
    }
    #[test] fn rejects_invalid_operands() {
        assert!(Instruction::Clrf(128).encode().is_err());
        assert!(Instruction::Bit(BitOp::Bcf,3,8).encode().is_err());
        assert!(Instruction::Call(0x800).encode().is_err());
    }
}
