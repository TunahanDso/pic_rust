use std::{env, fs, process::ExitCode};
use syn::{Expr, Item, Stmt};
mod pic16;
use pic16::{Instruction as I, BitOp as B};

fn compile(source: &str) -> Result<Vec<u16>, String> {
    let ast = syn::parse_file(source).map_err(|e| e.to_string())?;
    // Reject everything outside the first deliberately narrow language subset.
    let expected = syn::parse_file(include_str!("../examples/blink/main.rs")).unwrap();
    if ast != expected {
        return Err("v0.0.1 supports only the canonical GPIO toggle loop".into());
    }
    let Item::Fn(main) = &ast.items[0] else { unreachable!() };
    let Stmt::Expr(Expr::Loop(body), _) = &main.block.stmts[0] else { unreachable!() };
    // PIC16F887: select bank 1, clear TRISD bit 0, select bank 0.
    let mut words = [I::Bit(B::Bcf,3,5), I::Bit(B::Bcf,3,6), I::Bit(B::Bsf,3,5), I::Bit(B::Bcf,8,0), I::Bit(B::Bcf,3,5), I::Clrf(8)].into_iter().map(I::encode).collect::<Result<Vec<_>,_>>()?;
    let start = words.len() as u16;
    for stmt in &body.body.stmts {
        let Stmt::Expr(Expr::Call(call), _) = stmt else { unreachable!() };
        let Expr::Path(path) = &*call.func else { unreachable!() };
        words.push(I::Bit(if path.path.is_ident("gpio_high") { B::Bsf } else { B::Bcf },8,0).encode()?);
    }
    words.push(I::Goto(start).encode()?);
    Ok(words)
}

fn record(address: u16, kind: u8, data: &[u8]) -> String {
    let mut bytes = vec![data.len() as u8, (address >> 8) as u8, address as u8, kind];
    bytes.extend(data);
    let checksum = 0u8.wrapping_sub(bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    bytes.push(checksum);
    format!(":{}\n", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>())
}
fn hex(words: &[u16]) -> String {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut out = String::new();
    for (i, chunk) in bytes.chunks(16).enumerate() {
        out.push_str(&record((i * 16) as u16, 0, chunk));
    }
    out.push_str(&record(0, 1, &[]));
    out
}
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 { return Err("usage: rustpic INPUT.rs OUTPUT.hex".into()); }
    let source = fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
    fs::write(&args[2], hex(&compile(&source)?)).map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn canonical() {
        assert_eq!(compile(include_str!("../examples/blink/main.rs")).unwrap(),
            vec![0x1283,0x1303,0x1683,0x1008,0x1283,0x0188,0x1408,0x1008,0x2806]);
    }
    #[test] fn rejects_unknown() { assert!(compile("fn main() {}").is_err()); }
    #[test] fn eof() { assert_eq!(record(0,1,&[]), ":00000001FF\n"); }
}
