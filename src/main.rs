use std::{env, fs, process::ExitCode};
mod pic16;
mod device;
mod compiler;
use compiler::compile;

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
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 { return Err("usage: rustpic INPUT.rs OUTPUT.hex".into()); }
    let source = fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
    fs::write(&args[2], hex(&compile(&source)?)?).map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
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
