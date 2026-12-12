use rustpic::{build,analyze_control_flow,analyze_source_flow,TARGET,CLOCK_HZ,simulator::Machine};

const COUNTER:&str="static mut TICK_COUNT:u16=65535;#[interrupt(timer0)] fn isr(){unsafe{TICK_COUNT=TICK_COUNT.wrapping_add(1);}}";
#[test]
fn timer0_overflow_increments_shared_counter_and_wraps(){
    let s=format!("{COUNTER} fn main(){{let before=atomic_read_u16(TICK_COUNT);if before==65535{{write_reg(PORTD,7);}}enable_timer0_interrupt();loop{{let n=atomic_read_u16(TICK_COUNT);if n==0{{write_reg(PORTD,42);}}}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    let mut saw_before=false;let mut saw_wrap=false;let mut saw_irq=false;
    for _ in 0..15000{
        m.step().unwrap();
        saw_before|=m.latch(8)==7;saw_wrap|=m.latch(8)==42;
        saw_irq|=m.interrupt_active();
    }
    assert!(saw_before&&saw_wrap&&saw_irq);
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(r.interrupt_entry,Some(4));
    let counter=r.bindings.iter().find(|b|b.name=="TICK_COUNT").unwrap();
    assert_eq!(counter.bank_zero_address,0x20);
    assert!(r.bindings.iter().filter(|b|b.function!="<static>").all(|b|b.bank_zero_address>=0x22));
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn snapshot_preserves_disabled_interrupts(){
    let s=format!("{COUNTER} fn main(){{let a=atomic_read_u16(TICK_COUNT);let b=atomic_read_u16(TICK_COUNT);if a==65535&&b==65535{{write_reg(PORTD,42);}}loop{{}}}}");
    let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(3000).unwrap();
    assert_eq!(m.latch(8),42);assert_eq!(m.memory(11)&0xa0,0);
    assert!(!m.interrupt_active());assert!(m.stack.is_empty());
}
#[test]
fn snapshots_across_low_byte_rollover_do_not_read_impossible_values(){
    let s="static mut TICK_COUNT:u16=255;#[interrupt(timer0)] fn isr(){unsafe{TICK_COUNT=TICK_COUNT.wrapping_add(1);}} fn main(){enable_timer0_interrupt();write_reg(PORTD,42);loop{let n=atomic_read_u16(TICK_COUNT);if n<255||n>=511{write_reg(PORTD,99);}}}";
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
    for _ in 0..20000{m.step().unwrap();assert_ne!(m.latch(8),99);}
    assert_eq!(m.latch(8),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();let a=r.bindings.iter().find(|b|b.name=="TICK_COUNT").unwrap().bank_zero_address as u16;
    // Stop at a foreground boundary, rather than reading the counter mid-ISR.
    while m.interrupt_active(){m.step().unwrap();}
    let n=u16::from_le_bytes([m.memory(a),m.memory(a+1)]);
    assert!(n>255&&n<511);
}
#[test]
fn timer0_and_timer2_cannot_be_combined(){
    for s in [
        "#[interrupt(timer0)] fn a(){} #[interrupt(timer2)] fn b(){} fn main(){}",
        "#[interrupt(timer0)] fn a(){} #[interrupt(timer0)] fn b(){} fn main(){}",
        "#[interrupt(timer0)] fn a(){} fn main(){enable_timer2_interrupt();}",
        "fn main(){enable_timer0_interrupt();}",
        "#[interrupt(timer0)] fn a(){enable_timer0_interrupt();} fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn shared_storage_requires_explicit_atomic_foreground_reads(){
    for main in [
        "fn main(){let n=unsafe{TICK_COUNT};}",
        "fn main(){unsafe{TICK_COUNT=1;}}",
        "fn main(){let r=unsafe{read_volatile(&TICK_COUNT as *const u16)};}",
        "fn main(){let n=atomic_read_u16(1);}",
        "fn main(){let n=1u16;let r=atomic_read_u16(n);}",
    ]{
        let s=format!("use core::ptr::read_volatile;{COUNTER} {main}");
        assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
    assert!(build("static mut N:u32=0;#[interrupt(timer0)] fn a(){} fn main(){}",TARGET,CLOCK_HZ).is_err());
    assert!(build("static mut N:u16=0;fn main(){let n=atomic_read_u16(N);}",TARGET,CLOCK_HZ).is_err());
}
#[test]
fn timer0_reserved_registers_and_target_restrictions(){
    for register in ["TMR0","OPTION_REG","PIR1","PIR2"]{
        let s=format!("{COUNTER} fn main(){{write_reg({register},0);}}");
        assert!(build(&s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
    assert!(build("#[interrupt(timer0)] fn a(){} fn main(){}","pic16f877a",CLOCK_HZ).is_err());
}
