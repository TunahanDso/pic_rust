use std::{env, fs, process::ExitCode};
use syn::{Expr, Item, Stmt, Lit};
mod pic16;
mod device;
use pic16::{Instruction as I, ByteOp, Dest, LiteralOp as L};

#[derive(Debug, PartialEq, Eq)]
enum Op { High, Low, Delay(u16) }

fn lower(source: &str) -> Result<Vec<Op>, String> {
    let ast = syn::parse_file(source).map_err(|e| e.to_string())?;
    if !ast.attrs.is_empty() || ast.items.len()!=1 { return Err("expected only fn main()".into()); }
    let Item::Fn(main) = &ast.items[0] else { return Err("expected fn main()".into()); };
    let signature: syn::Signature = syn::parse_quote!(fn main());
    if main.sig != signature || !main.attrs.is_empty() || !matches!(main.vis, syn::Visibility::Inherited) || main.block.stmts.len()!=1 {
        return Err("expected fn main() containing one loop".into());
    }
    let Stmt::Expr(Expr::Loop(body), _) = &main.block.stmts[0] else { return Err("expected loop".into()); };
    if body.label.is_some() || !body.attrs.is_empty() { return Err("loop attributes and labels unsupported".into()); }
    let mut ops = Vec::new();
    for stmt in &body.body.stmts {
        let Stmt::Expr(Expr::Call(call), Some(_)) = stmt else { return Err("expected intrinsic call followed by semicolon".into()); };
        let Expr::Path(path) = &*call.func else { return Err("expected intrinsic name".into()); };
        if path.qself.is_some() || !path.attrs.is_empty() || !call.attrs.is_empty() { return Err("unsupported call".into()); }
        if path.path.is_ident("gpio_high") && call.args.is_empty() { ops.push(Op::High); }
        else if path.path.is_ident("gpio_low") && call.args.is_empty() { ops.push(Op::Low); }
        else if path.path.is_ident("delay_ms") && call.args.len()==1 {
            let Expr::Lit(lit) = &call.args[0] else { return Err("delay_ms requires integer literal".into()); };
            let Lit::Int(n) = &lit.lit else { return Err("delay_ms requires integer literal".into()); };
            if !lit.attrs.is_empty() || !n.suffix().is_empty() { return Err("delay_ms requires unsuffixed integer".into()); }
            let n = n.base10_parse::<u16>().map_err(|e| e.to_string())?;
            if n==0 || n>1000 { return Err("delay_ms range is 1..=1000".into()); }
            ops.push(Op::Delay(n));
        } else { return Err("unsupported intrinsic or argument list".into()); }
    }
    if ops.is_empty() { return Err("empty loop unsupported".into()); }
    Ok(ops)
}

fn compile(source: &str) -> Result<Vec<u16>, String> {
    let ops = lower(source)?;
    let mut code = device::startup();
    let start = code.len() as u16;
    let mut calls = Vec::new();
    for op in ops {
        let required = match op { Op::Delay(n)=> n as usize, _=>2 };
        if code.len()+required+12 > 2048 { return Err("prototype limited to first program page".into()); }
        match op {
            Op::High | Op::Low => {
                code.push(I::Literal(L::Movlw, if op==Op::High {1} else {0}));
                code.push(I::Movwf(device::file(device::PORTD))); // avoid PORT read-modify-write
            }
            Op::Delay(n) => for _ in 0..n {
                calls.push(code.len()); code.push(I::Nop);
            }
        }
    }
    code.push(I::Goto(start));
    if !calls.is_empty() {
        let routine = code.len() as u16;
        for at in calls { code[at] = I::Call(routine); }
        // 4 MHz Fosc => 1 us instruction cycle.
        // CALL(2) + setup(2) + loop(4*248-1) + NOPs(3) + RETURN(2) = 1000 cycles.
        code.extend([I::Literal(L::Movlw,248), I::Movwf(device::DELAY_COUNTER),
            I::Nop, I::Byte(ByteOp::Decfsz,device::DELAY_COUNTER,Dest::F),
            I::Goto(routine+2), I::Nop,I::Nop,I::Nop,I::Return]);
    }
    code.into_iter().map(|i| i.encode().map_err(str::to_owned)).collect()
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
    #[test] fn canonical() {
        let words=compile(include_str!("../examples/blink/main.rs")).unwrap();
        assert_eq!(words[0],0x2805);
        assert!(words.len()<2048);
        assert_eq!(words.last(),Some(&8));
        assert_eq!(words.iter().filter(|w| **w & 0x3800 == 0x2000).count(),1000);
    }
    #[test] fn accepts_other_order() {
        assert_eq!(lower("fn main(){loop{gpio_low();delay_ms(1);gpio_high();}}").unwrap(),vec![Op::Low,Op::Delay(1),Op::High]);
    }
    #[test] fn rejects_unknown() {
        for s in ["fn main() {}", "fn main(){loop{foo();}}", "fn main(){loop{delay_ms(0);}}", "fn main(){loop{delay_ms(1u16);}}"] { assert!(compile(s).is_err()); }
    }
    #[test] fn config_and_checksum() {
        let h=hex(&[0]).unwrap();
        assert!(h.contains(":02400E00E123AC\n"));
        assert!(h.contains(":02401000FF3F70\n"));
        assert!(h.ends_with(":00000001FF\n"));
        assert!(hex(&[0x4000]).is_err());
    }
}
