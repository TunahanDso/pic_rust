use std::{env, fs, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 { return Err("usage: rustpic INPUT.rs OUTPUT.hex".into()); }
    let source = fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
    let build = rustpic::build(&source, rustpic::TARGET, rustpic::CLOCK_HZ)?;
    fs::write(&args[2], build.hex).map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
}
