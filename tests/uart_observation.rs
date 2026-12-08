use rustpic::simulator::Machine;
#[test]
fn uart_observations(){
 for (wide,fast,low,high) in [(0u16,0u16,1u16,0u16),(0,0,3,0),(0,1,1,0),(0,1,3,0),(1,0,1,0),(1,0,1,1),(1,1,1,0),(1,1,1,1)]{
  let image=vec![0x1683,0x3000|low,0x0099,0x3000|high,0x009a,
    0x1703,0x3000|(wide<<3),0x0087,0x1303,0x3020|(fast<<2),0x0098,
    0x1283,0x3080,0x0098,0x30a5,0x0099,0x305a,0x0099,0x30ff,0x0099,0x2814];
  let mut m=Machine::new("pic16f887",image).unwrap();m.run(15).unwrap();
  let start=m.cycles;
  let bit=m.uart_bit_cycles().unwrap();
  loop{
   let t=m.cycles-start;
   let last=m.uart_tx_events().back();
   println!("UART,{wide},{fast},{low},{high},{t},{},{},{},{},{},{},{},{},{}",
     bit,u8::from(m.uart_tx_level().unwrap()),(m.memory(0x0c)>>4)&1,(m.memory(0x98)>>1)&1,
     m.uart_tx_events().len(),m.uart_tx_diagnostics().0,last.map(|f|f.byte as i32).unwrap_or(-1),
     last.map(|f|f.start_cycle).unwrap_or(0),last.map(|f|f.end_cycle).unwrap_or(0));
   if t>=20*u64::from(bit)+2{break}
   m.step().unwrap();
  }
 }
}
