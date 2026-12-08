//! Raw opcode observation adapter; expected values computed in Python.
use rustpic::simulator::Machine;
#[test]
fn adc_observations(){
 for channel in 0..4u8{
  for clock in [1u8,2]{
   for right in [0u8,1]{
    // Include undefined stimulus as -1; distinguish from a real code 0.
    for code in [-1i32,0,1,255,256,511,512,1023]{
     let mut image=vec![0x1683,0x30ff,0x0085,0x3000|((right as u16)<<7),0x009f,
       0x1703,0x3000|(1u16<<channel),0x0088,0x1283,0x1303,
       0x3001|((clock as u16)<<6)|((channel as u16)<<2),0x009f,0x149f];
     image.resize(256,0);
     let mut m=Machine::new("pic16f887",image).unwrap();
     m.analog_input(channel,if code<0{None}else{Some(code as u16)}).unwrap();
     m.run(12).unwrap();
     let duration=if clock==1{22}else{88};
     for t in 0..=duration+3{
      println!("ADC,{channel},{clock},{right},{code},{t},{},{},{},{},{},{}",
        (m.memory(0x1f)>>1)&1,(m.memory(0x0c)>>6)&1,
        m.memory(0x1e),m.memory(0x9e),u8::from(m.adc_conversion_pending()),m.cycles);
      if t<duration+3{m.step().unwrap();}
     }
    }
   }
  }
 }
}
