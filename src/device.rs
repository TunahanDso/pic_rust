//! PIC16F887 device definitions; DS40001291H, Fig. 2-6.
use crate::pic16::{Instruction as I, BitOp as B, LiteralOp as L};

pub const FLASH_WORDS: usize = 8192;
pub const RAM_BYTES: usize = 368;
pub const STACK_DEPTH: usize = 8;
pub const CONFIG1: u16 = 0x2007;
pub const CONFIG2: u16 = 0x2008;
// XT, WDT off, PWRT on, MCLR on, BOR on, IESO/FCMEN/LVP off,
// debug and code protection off. CONFIG2: 4 V BOR, no write protection.
pub const CONFIG1_XT: u16 = 0x23e1;
pub const CONFIG2_DEFAULT: u16 = 0x3fff;
pub const CLOCK_HZ: u32 = 4_000_000;

pub const STATUS: u8 = 3;
pub const PCLATH: u8 = 10;
pub const INTCON: u8 = 11;
pub const PORTD: u16 = 0x008;
pub const TRISD: u16 = 0x088;
pub const ANSEL: u16 = 0x188;
pub const ANSELH: u16 = 0x189;
pub const SSPBUF: u16 = 0x013;
pub const SSPCON: u16 = 0x014;
pub const SSPCON2: u16 = 0x091;
pub const SSPADD: u16 = 0x093;
pub const SSPSTAT: u16 = 0x094;
pub const PORTC: u16 = 0x007;
pub const TRISC: u16 = 0x087;
pub const DELAY_COUNTER: u8 = 0x70; // common RAM, visible in every bank

pub fn bank_select(address: u16) -> Result<[I; 2], String> {
    if address > 0x1ff { return Err("data address exceeds 9 bits".into()); }
    Ok([I::Bit(if address & 0x80 != 0 {B::Bsf} else {B::Bcf}, STATUS, 5),
        I::Bit(if address & 0x100 != 0 {B::Bsf} else {B::Bcf}, STATUS, 6)])
}
pub fn file(address: u16) -> u8 { (address & 0x7f) as u8 }

pub fn startup() -> Vec<I> {
    // Reset vector -> 5; unused interrupt vector traps at 4.
    let mut code = vec![I::Goto(5), I::Nop, I::Nop, I::Nop, I::Goto(4)];
    code.extend([I::Clrf(PCLATH), I::Clrf(INTCON)]);
    code.extend(bank_select(ANSEL).unwrap());
    code.extend([I::Clrf(file(ANSEL)), I::Clrf(file(ANSELH))]);
    code.extend(bank_select(PORTD).unwrap());
    code.push(I::Clrf(file(PORTD))); // preload latch before enabling output
    code.extend(bank_select(TRISD).unwrap());
    code.extend([I::Literal(L::Movlw, 0xfe), I::Movwf(file(TRISD))]);
    code.extend(bank_select(PORTD).unwrap());
    code
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn banks() {
        let b = bank_select(ANSEL).unwrap();
        assert_eq!(b[0].encode(), Ok(0x1683));
        assert_eq!(b[1].encode(), Ok(0x1703));
        assert!(bank_select(0x200).is_err());
    }
    #[test] fn layout() {
        assert_eq!(startup()[0].encode(), Ok(0x2805));
        assert_eq!(startup()[4].encode(), Ok(0x2804));
        assert_eq!(file(TRISD), 8);
        assert_eq!(CONFIG1_XT, 0x3fff & 0x3ff9 & 0x3ff7 & 0x3fef & 0x3bff & 0x37ff & 0x2fff);
    }
}
