use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine};
const SOURCE:&str=include_str!("fixtures/claude_challenge/controller.rs");
const SEG:[u8;16]=[0x3f,0x06,0x5b,0x4f,0x66,0x6d,0x7d,0x07,0x7f,0x6f,0x77,0x7c,0x39,0x5e,0x79,0x71];

#[test]
fn display_boot_and_actual_timer0_overflow_period(){
    let b=build(SOURCE,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    let mut edges=Vec::new();
    m.run(10000).unwrap();
    assert_eq!(m.eeprom_byte(0).unwrap(),0);
    assert_eq!((m.latch(6),m.latch(8)),(SEG[0],SEG[0]));
    let mut previous=m.latch(7)&1;
    for _ in 0..2_100_000{
        m.step().unwrap();
        let led=m.latch(7)&1;
        if led!=previous{
            edges.push(m.cycles);
            previous=led;
            if edges.len()==2{break}
        }
    }
    assert_eq!(edges.len(),2);
    // The divider is exactly 15 overflows; instruction-boundary ISR
    // entry and LED write latency can introduce a few cycles of jitter.
    assert!((983000..=983080).contains(&(edges[1]-edges[0])));
    m.run(500).unwrap();
    assert_eq!((m.latch(6),m.latch(8)),(SEG[0],SEG[2]));
    assert_eq!(m.eeprom_byte(0).unwrap(),0);
    m.reset();m.run(10000).unwrap();
    assert_eq!(m.eeprom_byte(0).unwrap(),1);
    assert_eq!((m.latch(6),m.latch(8)),(SEG[0],SEG[1]));
    println!("TRS-CH-004 RustPIC candidate words={} foreground slots={} heartbeat_cycles={}",b.words,b.bank_zero_slots,edges[1]-edges[0]);
}

#[test]
fn eeprom_foreground_write_preserves_enabled_timer0(){
    let s=r#"static mut COUNT:u8=0;
#[interrupt(timer0)]
fn tick(){unsafe{COUNT=COUNT.wrapping_add(1);}}
fn main(){
    enable_timer0_interrupt();
    hal_eeprom_write(255,0x5a);
    write_reg(PORTD,atomic_read_u8(COUNT));
    loop{}
}"#;
    let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();
    assert_eq!(m.eeprom_byte(255).unwrap(),0x5a);
    assert_eq!(m.memory(11)&0xa0,0xa0);
    // The write blocks foreground, not Timer0 ISR execution.
    assert!(m.latch(8)>0);
}
