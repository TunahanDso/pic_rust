use std::{env, fs, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 && args.len()!=5 { return Err("usage: rustpic INPUT.rs OUTPUT.hex [--target DEVICE]".into()); }
    let target=if args.len()==5 {if args[3]!="--target"{return Err("expected --target".into());}&args[4]}else{rustpic::TARGET};
    let source = fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
    let build = rustpic::build(&source, target, rustpic::CLOCK_HZ)?;
    fs::write(&args[2], build.hex).map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
}
