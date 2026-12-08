use rustpic::{build,simulator::{Machine,UartRxByte},TARGET,CLOCK_HZ};
// Setup raw instructions, then a self-loop. Dedicated test instructions at 32+
// allow isolated CPU register reads and writes at explicit boundaries.
fn fixture(txsta:u8,baudctl:u8,lo:u8,hi:u8)->Machine{
 let mut image=vec![0x1683,0x3000|lo as u16,0x0099,0x3000|hi as u16,0x009a,
  0x1703,0x3000|baudctl as u16,0x0087,0x1303,0x3000|txsta as u16,0x0098,
  0x1283,0x3090,0x0098,0x280e];
 image.resize(32,0);
 image.extend([0x081a,0x009a,0x128c,0x1098,0x1218,0x1618,0x1398,0x1798,0x081a]);
 // 32 MOVF RCREG,W; 33 MOVWF RCREG; 34 BCF PIR1,5 (corrected below);
 // 35 BCF RCSTA,1; 36 BCF RCSTA,4; 37 BSF RCSTA,4; 38 BCF SPEN; 39 BSF SPEN.
 image[34]=0x128c;image[35]=0x1098;
 let mut m=Machine::new(TARGET,image).unwrap();m.run(14).unwrap();m
}
fn cpu(m:&mut Machine,pc:u16){m.pc=pc;m.step().unwrap();m.pc=14;}
fn finish(m:&mut Machine,byte:u8,ferr:bool){
 let cycles=10*u64::from(m.uart_rx_bit_cycles().unwrap());let end=m.cycles+cycles;
 m.uart_receive(byte,ferr).unwrap();
 while m.cycles<end{m.step().unwrap();}
 assert!(!m.uart_rx_pending());
}
#[test]
fn timed_receive_independent_of_transmitter(){
 for (tx,baud,lo,hi,bit) in [(0,0,3,0,64),(4,0,25,0,104),(0,8,1,1,1032),(4,8,3,0,4)]{
  let mut m=fixture(tx,baud,lo,hi);
  assert_eq!(m.uart_bit_cycles(),None);assert_eq!(m.uart_rx_bit_cycles(),Some(bit));
  let end=m.cycles+10*u64::from(bit);
  m.uart_receive(0xa5,true).unwrap();
  assert!(m.uart_receive(0x44,false).is_err());
  while m.cycles+2<end{m.step().unwrap();assert_eq!(m.uart_rx_len(),0);assert_eq!(m.memory(0x0c)&32,0);}
  m.step().unwrap();assert!(m.cycles>=end);
  assert_eq!(m.uart_rx_peek(),Some(UartRxByte{byte:0xa5,framing_error:true}));
  assert_eq!(m.memory(0x18)&4,4);assert_eq!(m.memory(0x0c)&32,32);
  assert_eq!(m.memory(0x1a),0xa5);assert_eq!(m.memory(0x1a),0xa5); // host peek never pops
  cpu(&mut m,32);assert_eq!(m.w,0xa5);assert_eq!(m.uart_rx_len(),0);assert_eq!(m.memory(0x0c)&32,0);
 }
}
#[test]
fn fifo_ferr_overrun_and_read_only_flags(){
 let mut m=fixture(4,8,3,0);
 finish(&mut m,0,false);finish(&mut m,0x7e,true);finish(&mut m,0xff,false);
 assert_eq!(m.uart_rx_len(),2);assert_eq!(m.memory(0x18)&6,2);assert_eq!(m.uart_rx_diagnostics().overrun_lost,1);
 assert!(m.uart_receive(1,false).is_err());
 m.w=0xff;cpu(&mut m,33);assert_eq!(m.memory(0x1a),0);
 cpu(&mut m,34);assert_eq!(m.memory(0x0c)&32,32);
 cpu(&mut m,35);assert_eq!(m.memory(0x18)&2,2);
 cpu(&mut m,32);assert_eq!(m.w,0);assert_eq!(m.memory(0x18)&6,6);
 cpu(&mut m,32);assert_eq!(m.w,0x7e);assert_eq!(m.memory(0x0c)&32,0);assert_eq!(m.memory(0x18)&2,2);
 cpu(&mut m,32);assert_eq!(m.w,0);assert_eq!(m.uart_rx_diagnostics().empty_reads,1);
 cpu(&mut m,36);assert_eq!(m.memory(0x18)&2,0);assert_eq!(m.uart_rx_bit_cycles(),None);
 cpu(&mut m,37);finish(&mut m,42,false);cpu(&mut m,32);assert_eq!(m.w,42);
 assert_eq!(m.uart_rx_diagnostics().accepted,3);
}
#[test]
fn reset_and_abort_preserve_tx_independence(){
 let mut m=fixture(0x24,8,3,0);
 finish(&mut m,1,false);
 m.uart_receive(2,false).unwrap();cpu(&mut m,36);
 assert!(!m.uart_rx_pending());assert_eq!(m.uart_rx_diagnostics().aborted,1);
 assert_eq!(m.uart_rx_len(),1);assert_eq!(m.uart_bit_cycles(),Some(4));
 cpu(&mut m,37);finish(&mut m,3,true);cpu(&mut m,38);
 assert_eq!(m.uart_rx_len(),0);assert_eq!(m.memory(0x18)&7,0);assert_eq!(m.memory(0x0c)&32,0);
 cpu(&mut m,39);finish(&mut m,4,false);m.reset();
 assert_eq!(m.uart_rx_len(),0);assert_eq!(m.uart_rx_diagnostics(),Default::default());
 let mut other=Machine::new("pic16f877a",vec![0;32]).unwrap();assert!(other.uart_receive(1,false).is_err());
 let mut sync=fixture(0x10,0,3,0);assert!(sync.uart_receive(1,false).is_err());
}
#[test]
fn generated_polling_firmware_reads_ferr_before_data(){
 let s="fn main(){write_reg(SPBRG,25);write_reg(TXSTA,4);write_reg(RCSTA,144);
 while (read_reg(PIR1)&32)==0{}
 let status:u8=read_reg(RCSTA);let data:u8=read_reg(RCREG);
 write_reg(PORTD,data);write_reg(PORTB,status&4);loop{}}";
 for ferr in [false,true]{
  let b=build(s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();
  m.run(100).unwrap();assert_eq!(m.uart_rx_bit_cycles(),Some(104));assert_eq!(m.uart_rx_len(),0);
  m.uart_receive(0x5a,ferr).unwrap();m.run(2000).unwrap();
  assert_eq!(m.latch(8),0x5a);assert_eq!(m.latch(6),if ferr{4}else{0});
  assert_eq!(m.uart_rx_len(),0);assert_eq!(m.memory(0x0c)&32,0);
 }
}
