//! Exact-source machine-code evidence. The generated listing is decoded from
//! the same instruction words written to HEX, not a hand-authored example.
use rustpic::{build,analyze_control_flow,TARGET,CLOCK_HZ};
#[test]
fn frozen_controller_machine_code_evidence(){
    let source=include_str!("fixtures/gemini_challenge/controller.rs");
    let b=build(source,TARGET,CLOCK_HZ).unwrap();
    let r=analyze_control_flow(source,TARGET,CLOCK_HZ).unwrap();
    assert!(b.words<2048); // symbolic PCs equal final PCs in compact page zero
    assert_eq!(r.interrupt_entry,Some(4));
    let step=r.function_entries.iter().find(|(n,_)|n=="Controller::step").unwrap().1;
    let main=r.function_entries.iter().find(|(n,_)|n=="main").unwrap().1;
    let reset=(b.image[0]&0x7ff) as usize;
    assert!(reset>4&&reset<=main&&step>main&&step<b.words);
    let lines:Vec<_>=b.listing.lines().skip(1).collect();
    assert_eq!(lines.len(),b.words);
    println!("TRS-CH-002 evidence: target={} words={} foreground_slots={} reset={reset:04X} ISR=0004 step={step:04X}",b.target,b.words,b.bank_zero_slots);
    println!("ISR listing:\n{}",lines[4..reset].join("\n"));
    println!("Controller::step listing:\n{}",lines[step..].join("\n"));
    if let Ok(dir)=std::env::var("RUSTPIC_EVIDENCE_DIR"){
        let dir=std::path::Path::new(&dir);std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("gemini-controller.hex"),&b.hex).unwrap();
        std::fs::write(dir.join("gemini-controller.lst"),&b.listing).unwrap();
        std::fs::write(dir.join("gemini-controller-source.rs"),source).unwrap();
        std::fs::write(dir.join("gemini-controller-layout.txt"),format!("target={}\nwords={}\nforeground_bank_zero_slots={}\nreset=0x{reset:04X}\nISR=0x0004\nController::step=0x{step:04X}\n{:#?}",b.target,b.words,b.bank_zero_slots,r.bindings)).unwrap();
    }
}
