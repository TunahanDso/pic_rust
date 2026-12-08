use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn fixture(channel:u8,clock:u8,right:bool,analog:bool,input:bool)->Machine{
 // Raw instruction fixture: configure TRISA/ANSEL/ADCON1, then GO.
 // Clock bits 01=Fosc/8, 10=Fosc/32.
 let ansel=if analog{1u16<<channel}else{0};
 let tris=if input{255}else{0};
 let mut words=vec![0x1683,0x3000|tris,0x0085,0x3000|if right{128}else{0},0x009f,
  0x1703,0x3000|ansel,0x0088,0x1283,0x1303,
  0x3000|((clock as u16)<<6)|((channel as u16)<<2)|1,0x009f,0x149f];
 words.resize(256,0);
 Machine::new(TARGET,words).unwrap()
}
#[test]
fn conversion_matrix_and_exact_boundary(){
 for channel in 0..4{
  for (clock,cycles) in [(1,22),(2,88)]{
   for right in [false,true]{
    for code in [0u16,1,255,256,511,512,1023]{
     let mut m=fixture(channel,clock,right,true,true);m.analog_input(channel,Some(code)).unwrap();
     m.run(13).unwrap();assert_eq!(m.memory(0x1f)&2,2);assert!(m.adc_conversion_pending());
     // Start instruction counts as first cycle in the boundary model.
     m.run(cycles-2).unwrap();assert_eq!(m.memory(0x1f)&2,2);assert_eq!(m.memory(0x0c)&64,0);
     m.step().unwrap();assert_eq!(m.memory(0x1f)&2,0);assert!(!m.adc_conversion_pending());
     let result=u16::from_le_bytes([m.memory(0x9e),m.memory(0x1e)]);
     assert_eq!(result,if right{code}else{code<<6});assert_eq!(m.memory(0x0c)&64,64);
     m.run(10).unwrap();assert_eq!(m.memory(0x0c)&64,64);
    }
   }
  }
 }
}
#[test]
fn unsupported_and_unavailable_stall_instead_of_faking_data(){
 for (clock,analog,input,code) in [(1,true,true,None),(1,false,true,Some(500)),(1,true,false,Some(500)),(0,true,true,Some(500)),(3,true,true,Some(500))]{
  let mut m=fixture(0,clock,true,analog,input);m.analog_input(0,code).unwrap();
  m.run(200).unwrap();assert!(!m.adc_conversion_pending());assert_eq!(m.memory(0x1f)&2,2);assert_eq!(m.memory(0x0c)&64,0);
 }
}
#[test]
fn sample_is_latched_and_reset_clears_stimuli(){
 let mut m=fixture(0,1,true,true,true);m.analog_input(0,Some(512)).unwrap();
 m.run(13).unwrap();m.analog_input(0,Some(1023)).unwrap();m.run(21).unwrap();
 assert_eq!((m.memory(0x1e),m.memory(0x9e)),(2,0));
 m.reset();m.run(200).unwrap();assert!(!m.adc_conversion_pending());assert_eq!(m.memory(0x0c)&64,0);
 assert!(m.analog_input(4,Some(0)).is_err());assert!(m.analog_input(0,Some(1024)).is_err());
 let mut legacy=Machine::new("pic16f877a",vec![0;32]).unwrap();assert!(legacy.analog_input(0,Some(0)).is_err());
}
#[test]
fn generated_firmware_abort_retry_and_flag_clear(){
 let s="fn main(){write_reg(TRISA,255);write_reg(ANSEL,1);write_reg(ADCON1,128);
 write_reg(ADCON0,0x43);write_reg(ADCON0,0x41);
 delay_ms(1);
 if read_reg(PIR1)&64 == 64{write_reg(PORTD,99);}
 write_reg(ADCON0,0x43);while (read_reg(ADCON0)&2)!=0{}
 write_reg(PORTD,read_reg(ADRESL));write_reg(PIR1,0);loop{}}";
 // Parenthesize masked comparison to match the restricted parser.
 let s=s.replace("read_reg(PIR1)&64 == 64","(read_reg(PIR1)&64) == 64");
 let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.analog_input(0,Some(777)).unwrap();
 m.run(4000).unwrap();assert_eq!(m.latch(8),9);assert_eq!(m.memory(0x1e),3);
 assert_eq!(m.memory(0x0c)&64,0);assert_eq!(m.memory(0x1f)&2,0);
 assert!(!m.gpio_events.iter().any(|(_,v)|*v==99));
}
#[test]
fn external_reference_unsupported(){
 let b=build("fn main(){write_reg(TRISA,255);write_reg(ANSEL,1);write_reg(ADCON1,144);write_reg(ADCON0,0x43);loop{}}",TARGET,CLOCK_HZ).unwrap();
 let mut m=Machine::from_build(&b).unwrap();m.analog_input(0,Some(300)).unwrap();m.run(500).unwrap();
 assert_eq!(m.memory(0x1f)&2,2);assert_eq!(m.memory(0x0c)&64,0);
}
