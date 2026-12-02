//! RustPIC native compiler library, shared by the CLI and RS Code.
#![allow(dead_code)]
mod pic16;
mod device;
mod compiler;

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
    if target != TARGET { return Err(format!("Unsupported target: {target}; PIC16F887 only")); }
    if clock_hz != CLOCK_HZ { return Err("Only XT 4 MHz is supported by this compiler".into()); }
    let words = compiler::compile(source)?;
    Ok(Build { hex: hex(&words)?, words: words.len(), page_limit: 2048, flash_words: device::FLASH_WORDS })
}

fn record(address: u16, kind: u8, data: &[u8]) -> String {
    let mut bytes = vec![data.len() as u8, (address >> 8) as u8, address as u8, kind];
    bytes.extend(data);
    let checksum = 0u8.wrapping_sub(bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    bytes.push(checksum);
    format!(":{}\n", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>())
}
fn hex(words: &[u16]) -> Result<String,String> {
    if words.len()>device::FLASH_WORDS || words.iter().any(|w| *w>0x3fff) {
        return Err("invalid PIC16 program image".into());
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut out = String::new();
    for (i, chunk) in bytes.chunks(16).enumerate() {
        out.push_str(&record((i * 16) as u16, 0, chunk));
    }
    out.push_str(&record(device::CONFIG1*2,0,&device::CONFIG1_XT.to_le_bytes()));
    out.push_str(&record(device::CONFIG2*2,0,&device::CONFIG2_DEFAULT.to_le_bytes()));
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
