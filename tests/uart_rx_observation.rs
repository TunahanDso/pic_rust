use rustpic::simulator::Machine;
#[test]
fn rx_observations(){
 for (wide,fast,lo,hi) in [(0u16,0u16,1u16,0u16),(0,1,3,0),(1,0,1,0),(1,1,1,1)]{
  let mut words=vec![0x1683,0x3000|lo,0x0099,0x3000|hi,0x009a,0x1703,0x3000|(wide<<3),0x0087,0x1303,0x3000|(fast<<2),0x0098,0x1283,0x3090,0x0098,0x280e];
  words.resize(32,0);words.extend([0x081a,0x1218,0x1618]);
  let mut m=Machine::new("pic16f887",words).unwrap();m.run(14).unwrap();
  let bit=m.uart_rx_bit_cycles().unwrap();
  for (frame,byte,ferr) in [(0,0,false),(1,165,true),(2,255,false)]{
    let start=m.cycles;m.uart_receive(byte,ferr).unwrap();
    loop{
      let t=m.cycles-start;let d=m.uart_rx_diagnostics();
      println!("RX,{wide},{fast},{lo},{hi},{frame},{t},{},{},{},{},{},{},{},{}",
        bit,m.uart_rx_len(),m.uart_rx_peek().map(|v|i32::from(v.byte)).unwrap_or(-1),
        m.memory(0x18)&6,m.memory(0x0c)&32,u8::from(m.uart_rx_pending()),d.accepted,d.overrun_lost);
      if t>=10*u64::from(bit){break}m.step().unwrap();
    }
  }
  // Recovery and consume observations are separate, without mutation of RAM.
  for (stage,pc) in [(0,32),(1,33),(2,34),(3,32)]{
   m.pc=pc;m.step().unwrap();let d=m.uart_rx_diagnostics();
   println!("REC,{wide},{fast},{lo},{hi},{stage},{},{},{},{},{},{},{}",
    m.w,m.uart_rx_len(),m.memory(0x18)&6,m.memory(0x0c)&32,m.uart_rx_peek().map(|v|i32::from(v.byte)).unwrap_or(-1),d.accepted,d.overrun_lost);
  }
 }
}
