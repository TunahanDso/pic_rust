//! RustPIC native compiler library, shared by the CLI and RS Code.
#![allow(dead_code)]
mod pic16;
mod device;
mod compiler;

pub use device::{Device, DEVICES, REGISTER_NAMES, lookup as device_info};
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TARGET: &str = "pic16f887";
pub const CLOCK_HZ: u32 = device::CLOCK_HZ;

#[derive(Debug, Clone)]
pub struct Build {
    pub hex: String,
    pub words: usize,
    pub page_limit: usize,
    pub flash_words: usize,
}
pub fn build(source: &str, target: &str, clock_hz: u32) -> Result<Build, String> {
    let device=*device_info(target).ok_or_else(||format!("Unsupported native target: {target}; see device catalog"))?;
    if clock_hz != CLOCK_HZ { return Err("Only XT 4 MHz is supported by this compiler".into()); }
    let words = compiler::compile_for(source,device)?;
    Ok(Build { hex: hex_for(&words,device)?, words: words.len(), page_limit: 2048, flash_words: device.flash_words })
}

fn record(address: u16, kind: u8, data: &[u8]) -> String {
    let mut bytes = vec![data.len() as u8, (address >> 8) as u8, address as u8, kind];
    bytes.extend(data);
    let checksum = 0u8.wrapping_sub(bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    bytes.push(checksum);
    format!(":{}\n", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>())
}
fn hex(words: &[u16]) -> Result<String,String> {
    hex_for(words,Device::default())
}
fn hex_for(words:&[u16],device:Device)->Result<String,String>{
    if words.len()>device.flash_words || words.iter().any(|w| *w>0x3fff) {
        return Err("invalid PIC16 program image".into());
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut out = String::new();
    for (i, chunk) in bytes.chunks(16).enumerate() {
        out.push_str(&record((i * 16) as u16, 0, chunk));
    }
    for (addr,value) in device.config(){out.push_str(&record(addr*2,0,&value.to_le_bytes()));}
    out.push_str(&record(0, 1, &[]));
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config_and_checksum(){
        let h=hex(&[0]).unwrap();
        assert!(h.contains(":02400E00E123AC\n"));
        assert!(h.contains(":02401000FF3F70\n"));
        assert!(h.ends_with(":00000001FF\n"));
        assert!(hex(&[0x4000]).is_err());
    }
}

#[cfg(test)]
mod api_tests {
    use super::*;
    #[test] fn api() {
        let b=build("fn main(){loop{gpio_high();delay_ms(500);gpio_low();delay_ms(500);}}",TARGET,CLOCK_HZ).unwrap();
        assert!(b.words>0 && b.words<b.page_limit);
        assert!(b.hex.ends_with(":00000001FF\n"));
        assert!(build("fn main(){}", "pic18f4550", CLOCK_HZ).is_err());
        assert!(build("fn main(){}", TARGET, 8_000_000).is_err());
    }
}

#[cfg(test)]
mod profile_tests{
use super::*;
#[test]fn every_device_builds(){
 for d in DEVICES{
   let b=build("fn main(){loop{gpio_high();delay_ms(500);gpio_low();delay_ms(500);}}",d.id,CLOCK_HZ).unwrap();
   assert_eq!(b.flash_words,d.flash_words);
   assert!(b.hex.contains(if d.legacy{":02400E00713F00"}else{":02400E00E123AC"}));
   assert_eq!(b.hex.contains(":02401000FF3F70"),!d.legacy);
   assert_eq!(build("fn main(){write_reg(PORTD,1);}",d.id,CLOCK_HZ).is_ok(),d.port_d);
   assert_eq!(build("fn main(){write_reg(ANSEL,0);}",d.id,CLOCK_HZ).is_ok(),!d.legacy);
 }
}
#[test]fn legacy_config_exact(){let h=hex_for(&[0],*device_info("pic16f877a").unwrap()).unwrap();assert!(h.contains(":02400E00713F00"));assert!(!h.lines().any(|l|l.starts_with(":024010")));}
}
