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

/// Datasheet-backed classic mid-range profiles. A buildable profile is not a silicon validation claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: &'static str,
    pub flash_words: usize,
    pub ram_bytes: usize,
    pub port_d: bool,
    pub legacy: bool,
}
pub const DEVICES: &[Device] = &[
    Device{id:"pic16f882",flash_words:2048,ram_bytes:128,port_d:false,legacy:false},
    Device{id:"pic16f883",flash_words:4096,ram_bytes:256,port_d:false,legacy:false},
    Device{id:"pic16f884",flash_words:4096,ram_bytes:256,port_d:true,legacy:false},
    Device{id:"pic16f886",flash_words:8192,ram_bytes:368,port_d:false,legacy:false},
    Device{id:"pic16f887",flash_words:8192,ram_bytes:368,port_d:true,legacy:false},
    Device{id:"pic16f873a",flash_words:4096,ram_bytes:192,port_d:false,legacy:true},
    Device{id:"pic16f874a",flash_words:4096,ram_bytes:192,port_d:true,legacy:true},
    Device{id:"pic16f876a",flash_words:8192,ram_bytes:368,port_d:false,legacy:true},
    Device{id:"pic16f877a",flash_words:8192,ram_bytes:368,port_d:true,legacy:true},
];
pub fn lookup(id:&str)->Option<&'static Device>{DEVICES.iter().find(|d|d.id.eq_ignore_ascii_case(id))}
impl Default for Device { fn default()->Self{*lookup("pic16f887").unwrap()} }
impl Device {
    pub fn gpio_port(self)->u16{if self.port_d{8}else{6}}
    pub fn gpio_pin(self)->&'static str{if self.port_d{"RD0"}else{"RB0"}}
    pub fn config(self)->Vec<(u16,u16)>{
        if self.legacy{vec![(0x2007,0x3f71)]}else{vec![(CONFIG1,CONFIG1_XT),(CONFIG2,CONFIG2_DEFAULT)]}
    }
    pub fn register(self,name:&str)->Option<u16>{
        Some(match name {
            "PORTA"=>0x05,"PORTB"=>0x06,"PORTC"=>0x07,"PORTD" if self.port_d=>0x08,
            "TRISA"=>0x85,"TRISB"=>0x86,"TRISC"=>0x87,"TRISD" if self.port_d=>0x88,
            "SSPBUF"=>0x13,"SSPCON"=>0x14,"SSPCON2"=>0x91,"SSPADD"=>0x93,"SSPSTAT"=>0x94,
            "PIR1"=>0x0c,"PIR2"=>0x0d,"TMR0"=>0x01,"TMR1L"=>0x0e,"TMR1H"=>0x0f,
            "T1CON"=>0x10,"TMR2"=>0x11,"T2CON"=>0x12,"PR2"=>0x92,
            "CCPR1L"=>0x15,"CCPR1H"=>0x16,"CCP1CON"=>0x17,
            "CCPR2L"=>0x1b,"CCPR2H"=>0x1c,"CCP2CON"=>0x1d,
            "RCSTA"=>0x18,"TXSTA"=>0x98,"TXREG"=>0x19,"RCREG"=>0x1a,"SPBRG"=>0x99,
            "ADRESH"=>0x1e,"ADRESL"=>0x9e,"ADCON0"=>0x1f,"ADCON1"=>0x9f,
            "ANSEL" if !self.legacy=>0x188,"ANSELH" if !self.legacy=>0x189,
            "CMCON" if self.legacy=>0x9c,
            "CM1CON0" if !self.legacy=>0x107,
            "CM2CON0" if !self.legacy=>0x108,
            "CM2CON1" if !self.legacy=>0x109,
            "WPUB" if !self.legacy=>0x95,
            "IOCB" if !self.legacy=>0x96,
            "VRCON" if !self.legacy=>0x97,
            "SPBRGH" if !self.legacy=>0x9a,
            "PWM1CON" if !self.legacy=>0x9b,
            "ECCPAS" if !self.legacy=>0x9c,
            "PSTRCON" if !self.legacy=>0x9d,
            "BAUDCTL" if !self.legacy=>0x187,
            "SRCON" if !self.legacy=>0x185,
            "PORTE" if !self.legacy=>0x9,
            "TRISE" if !self.legacy=>0x89,
            "OPTION_REG" if !self.legacy=>0x81,
            _=>return None,
        })
    }
}
pub const REGISTER_NAMES:&[&str]=&["PORTA","PORTB","PORTC","PORTD","TRISA","TRISB","TRISC","TRISD","SSPBUF","SSPCON","SSPCON2","SSPADD","SSPSTAT","PIR1","PIR2","TMR0","TMR1L","TMR1H","T1CON","TMR2","T2CON","PR2","CCPR1L","CCPR1H","CCP1CON","CCPR2L","CCPR2H","CCP2CON","RCSTA","TXSTA","TXREG","RCREG","SPBRG","ADRESH","ADRESL","ADCON0","ADCON1","ANSEL","ANSELH","CMCON","CM1CON0","CM2CON0","CM2CON1","WPUB","IOCB","VRCON","SPBRGH","PWM1CON","ECCPAS","PSTRCON","BAUDCTL","SRCON","PORTE","TRISE","OPTION_REG"];

pub fn startup() -> Vec<I> { startup_for(Device::default()) }
pub fn startup_for(device:Device) -> Vec<I> {
    // Reset vector -> 5; unused interrupt vector traps at 4.
    let mut code = vec![I::Goto(5), I::Nop, I::Nop, I::Nop, I::Goto(4)];
    code.extend([I::Clrf(PCLATH), I::Clrf(INTCON)]);
    if device.legacy {
        code.extend(bank_select(0x9f).unwrap());
        code.extend([I::Literal(L::Movlw,6),I::Movwf(0x1f),I::Literal(L::Movlw,7),I::Movwf(0x1c)]);
    } else {
        code.extend(bank_select(ANSEL).unwrap());
        code.extend([I::Clrf(file(ANSEL)), I::Clrf(file(ANSELH))]);
    }
    let port=device.gpio_port(); let tris=port+0x80;
    code.extend(bank_select(port).unwrap());
    code.push(I::Clrf(file(port)));
    code.extend(bank_select(tris).unwrap());
    code.extend([I::Literal(L::Movlw, 0xfe), I::Movwf(file(tris))]);
    code.extend(bank_select(port).unwrap());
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
