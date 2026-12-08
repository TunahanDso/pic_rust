use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn machine(s:&str)->Machine{Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap()}
#[test]
fn six_checked_baud_rates(){
 for (baud,bit) in [(1200,833),(2400,417),(4800,208),(9600,104),(19200,52),(38400,26)]{
  let mut m=machine(&format!("fn main(){{hal_uart_configure({baud});loop{{}}}}"));m.run(200).unwrap();
  assert_eq!(m.uart_bit_cycles(),Some(bit));
  assert_eq!(m.memory(0x8c)&0x30,0);
  assert_eq!(m.memory(0x87)&0xc0,0xc0);
 }
}
#[test]
fn example_and_dynamic_argument(){
 let mut m=machine(include_str!("../examples/hal_uart_tx/main.rs"));m.run(10000).unwrap();
 assert_eq!(m.uart_tx_events().iter().map(|f|f.byte).collect::<Vec<_>>(),b"OK");
 assert_eq!(m.latch(8),1);assert_eq!(m.uart_bit_cycles(),None);
 assert_eq!(m.uart_tx_diagnostics(),(0,0,0));
 let mut m=machine("fn inc(x:u8)->u8{x.wrapping_add(1)}fn main(){hal_uart_configure(9600);let ok:u8=9u8.wrapping_add(hal_uart_send(inc(64),255));write_reg(PORTD,ok);loop{}}");
 m.run(3000).unwrap();assert_eq!(m.latch(8),10);assert_eq!(m.uart_tx_events()[0].byte,65);
}
#[test]
fn timeout_does_not_discard_queued_bytes(){
 let mut m=machine("fn main(){hal_uart_configure(1200);let a:u8=hal_uart_send(1,1);let b:u8=hal_uart_send(2,1);let c:u8=hal_uart_send(3,1);let f:u8=hal_uart_flush(1);write_reg(PORTD,a.wrapping_add(b).wrapping_add(c).wrapping_add(f));loop{}}");
 m.run(500).unwrap();assert_eq!(m.latch(8),2);assert!(m.uart_tx_events().is_empty());
 m.run(20000).unwrap();assert_eq!(m.uart_tx_events().iter().map(|f|f.byte).collect::<Vec<_>>(),vec![1,2]);assert_eq!(m.uart_tx_diagnostics(),(0,0,0));
}
#[test]
fn disabled_and_unsupported_mode_fail_without_writes(){
 for setup in ["","hal_uart_configure(9600);hal_uart_stop();","hal_uart_configure(9600);write_reg(TXSTA,0x34);"]{
  let mut m=machine(&format!("fn main(){{{setup}let a:u8=hal_uart_send(42,10);let f:u8=hal_uart_flush(10);write_reg(PORTD,a.wrapping_add(f));loop{{}}}}"));
  m.run(300).unwrap();assert_eq!(m.latch(8),0);assert!(m.uart_tx_events().is_empty());assert_eq!(m.uart_tx_diagnostics().0,0);
 }
}
#[test]
fn paged_polling_and_validation(){
 let s=format!("fn main(){{{}hal_uart_configure(9600);let a:u8=hal_uart_send(65,255);while hal_uart_flush(255)==0{{}}write_reg(PORTD,a);loop{{}}}}","write_reg(PORTD,0);".repeat(400));
 let b=build(&s,TARGET,CLOCK_HZ).unwrap();assert!(b.words>2048);
 let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();assert_eq!(m.latch(8),1);assert_eq!(m.uart_tx_events()[0].byte,65);
 for body in ["hal_uart_configure(115200);","hal_uart_configure(1234);","let x:u8=hal_uart_send(256,1);","let x:u8=hal_uart_send(1,0);","let x:u8=hal_uart_flush(256);","hal_uart_send(1,1);","let x:u8=hal_uart_flush();","hal_uart_configure(9600);hal_gpio_configure(2,0,0);","hal_pwm_dual_stop();hal_uart_stop();"]{
  assert!(build(&format!("fn main(){{{body}}}"),TARGET,CLOCK_HZ).is_err(),"{body}");
 }
 assert!(build("fn main(){hal_uart_configure(9600);}","pic16f877a",CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)]fn irq(){}fn main(){hal_uart_configure(9600);}",TARGET,CLOCK_HZ).is_err());
}
