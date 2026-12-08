use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn machine(s:&str)->Machine{Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap()}
const SETUP:&str="hal_uart_configure(9600);let enabled:u8=hal_uart_rx_enable();";
const WAIT:&str="while (read_reg(PORTD)&128)==0{}";
fn prepared(body:&str)->Machine{
 let mut m=machine(&format!("fn main(){{{SETUP}{WAIT}{body}loop{{}}}}"));
 m.run(300).unwrap();assert_eq!(m.uart_rx_bit_cycles(),Some(104));m
}
fn deliver(m:&mut Machine,data:u8,ferr:bool){
 m.uart_receive(data,ferr).unwrap();m.run(1200).unwrap();assert!(!m.uart_rx_pending());
}
fn trigger(m:&mut Machine){m.input(8,128).unwrap();m.run(3000).unwrap();}
#[test]
fn receive_success_zero_framing_timeout(){
 for (value,ferr,expected) in [(0,false,1),(255,false,1),(65,true,2)]{
  let mut m=prepared("let mut data:u8=99;let status:u8=hal_uart_receive(data,255);write_reg(PORTD,status);write_reg(PORTB,data);");
  deliver(&mut m,value,ferr);trigger(&mut m);
  assert_eq!(m.latch(8),expected);assert_eq!(m.latch(6),if ferr{0}else{value});assert_eq!(m.uart_rx_len(),0);
  assert_eq!(m.uart_rx_diagnostics().empty_reads,0);
 }
 let mut m=prepared("let mut data:u8=99;let status:u8=hal_uart_receive(data,2);write_reg(PORTD,status);write_reg(PORTB,data);");
 trigger(&mut m);assert_eq!((m.latch(8),m.latch(6)),(0,0));assert_eq!(m.uart_rx_diagnostics().empty_reads,0);
}
#[test]
fn overrun_recovery_and_fifo_order(){
 let mut m=prepared("let mut data:u8=99;let status:u8=hal_uart_receive(data,1);write_reg(PORTD,status);write_reg(PORTB,data);
 let recovered:u8=hal_uart_rx_recover();write_reg(PORTC,recovered);
 let a:u8=hal_uart_receive(data,1);write_reg(PORTB,data);
 let b:u8=hal_uart_receive(data,1);write_reg(PORTC,data);
 write_reg(PORTD,status.wrapping_add(a).wrapping_add(b));");
 deliver(&mut m,17,false);deliver(&mut m,42,false);deliver(&mut m,99,false);
 assert_eq!(m.uart_rx_len(),2);assert_eq!(m.memory(0x18)&2,2);
 trigger(&mut m);assert_eq!((m.latch(8),m.latch(6),m.latch(7)),(5,17,42));
 assert_eq!(m.memory(0x18)&2,0);assert_eq!(m.uart_rx_len(),0);
 assert_eq!(m.uart_rx_diagnostics().overrun_lost,1);
}
#[test]
fn invalid_mode_and_destination(){
 let mut m=machine("fn main(){let e:u8=hal_uart_rx_enable();let mut data:u8=99;let s:u8=hal_uart_receive(data,1);let r:u8=hal_uart_rx_recover();write_reg(PORTD,s.wrapping_add(e).wrapping_add(r));write_reg(PORTB,data);loop{}}");
 m.run(500).unwrap();assert_eq!((m.latch(8),m.latch(6)),(4,0));
 for body in ["let data:u8=0;let s:u8=hal_uart_receive(data,1);","let mut data:u8=0;let s:u8=hal_uart_receive(data,0);","let mut data:u8=0;let s:u8=hal_uart_receive(data,256);","let s:u8=hal_uart_receive(1,1);","let s:u8=hal_uart_rx_enable(1);","hal_uart_rx_recover();","let e:u8=hal_uart_rx_enable();hal_gpio_configure(2,0,0);"]{
  assert!(build(&format!("fn main(){{{body}}}"),TARGET,CLOCK_HZ).is_err(),"{body}");
 }
}
#[test]
fn echo_example_and_paged_output(){
 let b=build(include_str!("../examples/hal_uart_echo/main.rs"),TARGET,CLOCK_HZ).unwrap();
 let mut m=Machine::from_build(&b).unwrap();m.run(300).unwrap();m.uart_receive(0x55,false).unwrap();m.run(4000).unwrap();
 assert_eq!(m.uart_tx_events().iter().map(|p|p.byte).collect::<Vec<_>>(),vec![0x55]);assert_eq!(m.latch(8),1);
 let s=format!("fn main(){{{}{}{}let mut data:u8=0;let s:u8=hal_uart_receive(data,255);write_reg(PORTD,s);write_reg(PORTB,data);loop{{}}}}","write_reg(PORTD,0);".repeat(400),SETUP,WAIT);
 let b=build(&s,TARGET,CLOCK_HZ).unwrap();assert!(b.words>2048);
 let mut m=Machine::from_build(&b).unwrap();m.run(4000).unwrap();deliver(&mut m,77,false);trigger(&mut m);
 assert_eq!((m.latch(8),m.latch(6)),(1,77));
}
