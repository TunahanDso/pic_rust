use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn fixture(txsta:u8,baudctl:u8,low:u8,high:u8,body:&[u16])->(Machine,usize){
 let mut words=vec![0x1683,0x3000|low as u16,0x0099,0x3000|high as u16,0x009a,
  0x1703,0x3000|baudctl as u16,0x0087,0x1303,0x3000|txsta as u16,0x0098,
  0x1283,0x3080,0x0098];
 // Last word writes bank-zero RCSTA; earlier word writes bank-one TXSTA.
 let setup=words.len();
 words.extend_from_slice(body);let end=words.len();words.push(0x2800|end as u16);
 (Machine::new(TARGET,words).unwrap(),setup)
}
#[test]
fn baud_modes_and_frame_duration(){
 for (tx,baud,low,high,expected) in [
 (0x20,0,3,0,64),(0x24,0,25,0,104),(0x20,8,1,1,1032),(0x24,8,3,0,4),
 (0x20,0,0,255,16),(0x24,8,0,0,1),(0x24,8,255,255,65536)]{
   let (mut m,n)=fixture(tx,baud,low,high,&[0x305a,0x0099]);
   m.run(n).unwrap();assert_eq!(m.uart_bit_cycles(),Some(expected));
   assert_eq!(m.memory(0x0c)&16,16);assert_eq!(m.memory(0x98)&2,2);
   m.step().unwrap();let start=m.cycles;m.step().unwrap();
   assert_eq!(m.memory(0x98)&2,0);
   let end=start+10*u64::from(expected);
   while m.cycles<end{m.step().unwrap();if m.cycles<end{assert!(m.uart_tx_events().is_empty());}}
   let f=m.uart_tx_events()[0];assert_eq!((f.byte,f.start_cycle,f.end_cycle,f.bit_cycles),(0x5a,start,end,expected));
   assert_eq!(m.memory(0x98)&2,2);assert_eq!(m.uart_tx_level(),Some(true));
 }
}
#[test]
fn buffer_flags_order_and_overflow(){
 let (mut m,n)=fixture(0x24,0,25,0,&[0x3041,0x0099,0x3042,0x0099,0x3043,0x0099,0x160c,0x1683,0x1498,0x1283]);
 m.run(n+2).unwrap();assert_eq!(m.memory(0x0c)&16,16);assert_eq!(m.memory(0x98)&2,0);
 m.run(2).unwrap();assert_eq!(m.memory(0x0c)&16,0);
 m.run(2).unwrap();assert_eq!(m.uart_tx_diagnostics().0,1);
 // Remain queued until the first frame completes.
 m.run(3).unwrap();assert_eq!(m.memory(0x0c)&16,0);
 m.run(2000).unwrap();
 let f=m.uart_tx_events();
 assert_eq!(f.iter().map(|x|x.byte).collect::<Vec<_>>(),vec![65,66]);
 assert_eq!(f[0].end_cycle,f[1].start_cycle);assert_eq!(m.memory(0x98)&2,2);
}
#[test]
fn waveform_start_lsb_first_stop(){
 let (mut m,n)=fixture(0x24,8,3,0,&[0x30a5,0x0099]);
 m.run(n+1).unwrap();let start=m.cycles;m.step().unwrap();
 let bits=[false,true,false,true,false,false,true,false,true,true];
 while m.cycles<start+40{
    let i=((m.cycles-start)/4)as usize;
    assert_eq!(m.uart_tx_level(),Some(bits[i]));m.step().unwrap();
 }
 assert_eq!(m.uart_tx_level(),Some(true));assert_eq!(m.uart_tx_events().len(),1);
}
#[test]
fn disable_abort_and_unsupported_modes(){
 let (mut m,n)=fixture(0x24,0,25,0,&[0x3041,0x0099,0x3042,0x0099,0x0198]);
 m.run(n+5).unwrap();assert_eq!(m.uart_tx_diagnostics(),(0,2,0));assert_eq!(m.uart_tx_level(),None);
 m.run(2000).unwrap();assert!(m.uart_tx_events().is_empty());
 m.reset();assert_eq!(m.uart_tx_diagnostics(),(0,0,0));assert_eq!(m.memory(0x98)&2,2);
 for (tx,baud) in [(0x30,0),(0x60,0),(0x28,0),(0x24,0x10)]{
  let (mut m,n)=fixture(tx,baud,25,0,&[0x3041,0x0099]);
  m.run(n+100).unwrap();assert_eq!(m.uart_tx_level(),None);assert_eq!(m.uart_tx_diagnostics().0,1);
  assert!(m.uart_tx_events().is_empty());
 }
 let other=Machine::new("pic16f877a",vec![0;32]).unwrap();assert_eq!(other.uart_bit_cycles(),None);
}
#[test]
fn generated_firmware_polls_and_sends_bytes(){
 let s="fn main(){write_reg(SPBRG,25);write_reg(TXSTA,36);write_reg(RCSTA,128);
 while (read_reg(PIR1)&16)==0{}write_reg(TXREG,79);
 while (read_reg(PIR1)&16)==0{}write_reg(TXREG,75);
 while (read_reg(TXSTA)&2)==0{}write_reg(PORTD,1);loop{}}";
 let mut m=Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap();m.run(5000).unwrap();
 assert_eq!(m.uart_tx_events().iter().map(|x|x.byte).collect::<Vec<_>>(),b"OK");
 assert_eq!(m.latch(8),1);assert_eq!(m.uart_tx_diagnostics(),(0,0,0));
}
