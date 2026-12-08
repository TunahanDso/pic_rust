// Headless observation adapter; expected values are calculated in Python.
use rustpic::simulator::Machine;
#[test]
fn observations(){
 for (bits,scale) in [(0u8,1u64),(1,4),(2,16),(3,16)]{
  for pr in [0u8,3,9,31]{
   for post in [1u8,3,16]{
    // Hand-encoded MOVLW/MOVWF, bank selection, then a NOP stream.
    let mut image=vec![0x1683,0x30f9,0x0087,0x3000|pr as u16,0x0092,0x1283,
      0x3001,0x0095,0x3002,0x009b,0x303c,0x0097,0x301c,0x009d,
      0x3000|(4|bits|((post-1)<<3)) as u16,0x0092];
    let period=(pr as u64+1)*scale;
    let count=period*(post as u64+2);
    // Reuse a bounded NOP window rather than exceeding the F887 flash size.
    // Reposition only the test harness PC; all peripheral and cycle state persists.
    let start=image.len();
    let window=256usize;
    image.resize(start+window,0);
    let mut m=Machine::new("pic16f887",image).unwrap();
    for _ in 0..16{m.step().unwrap();}
    for t in 1..=count{
     let a=m.ccp1_pwm().unwrap();let b=m.ccp2_pwm().unwrap();
     println!("{bits},{pr},{post},{t},{},{},{},{},{},{},{}",m.latch(0x11),m.latch(0x0c)&2,a.0,a.1,b.1,m.memory(7)&6,m.cycles);
     if t<count{
      if m.pc as usize==start+window{m.pc=start as u16;}
      m.step().unwrap();
     }
    }
   }
  }
 }
}
