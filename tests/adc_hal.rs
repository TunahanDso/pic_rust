use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn machine(s:&str)->Machine{Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap()}
#[test]
fn complete_conversion_and_result_bytes(){
 for channel in 0..4{
  for clock in [8,32]{
   for code in [0u16,1,255,256,511,512,1023]{
    let src=format!("fn main(){{let ok:u8=hal_adc_sample({channel},{clock},64);write_reg(PORTD,ok);write_reg(PORTB,hal_adc_result_low());write_reg(PORTC,hal_adc_result_high());loop{{}}}}");
    let mut m=machine(&src);m.analog_input(channel,Some(code)).unwrap();m.run(1000).unwrap();
    assert_eq!(m.latch(8),1);
    assert_eq!(m.latch(6),code as u8);assert_eq!(m.latch(7),(code>>8)as u8);
    assert_eq!(m.memory(0x1f)&2,0);assert_eq!(m.memory(0x0c)&64,64);
    assert_eq!(m.memory(0x8c)&64,0);assert!(m.stack.is_empty());
   }
  }
 }
}
#[test]
fn timeout_invalidates_old_sample_and_allows_retry(){
 let src="fn main(){
 let first:u8=hal_adc_sample(0,8,64);write_reg(PORTD,first);
 write_reg(PORTB,hal_adc_result_low());
 let second:u8=hal_adc_sample(1,32,255);write_reg(PORTD,second);
 write_reg(PORTB,hal_adc_result_low());write_reg(PORTC,hal_adc_result_high());
 delay_ms(2);
 let third:u8=hal_adc_sample(0,8,64);write_reg(PORTD,third);
 write_reg(PORTB,hal_adc_result_low());write_reg(PORTC,hal_adc_result_high());loop{}}";
 let mut m=machine(src);m.analog_input(0,Some(777)).unwrap();
 m.run(1500).unwrap();
 assert_eq!((m.latch(8),m.latch(6),m.latch(7)),(0,0,0));
 assert_eq!(m.memory(0x1f)&3,0);assert_eq!(m.memory(0x0c)&64,0);
 assert!(!m.adc_conversion_pending());assert_eq!(m.memory(0x9e),9); // stale raw result exists, HAL masks it
 m.run(4000).unwrap();assert_eq!((m.latch(8),m.latch(6),m.latch(7)),(1,9,3));
}
#[test]
fn short_timeout_and_missing_stimulus_terminate(){
 for code in [None,Some(900)]{
  let mut m=machine("fn main(){let ok:u8=hal_adc_sample(0,32,1);write_reg(PORTD,ok);write_reg(PORTB,hal_adc_result_low());write_reg(PORTC,hal_adc_result_high());loop{}}");
  m.analog_input(0,code).unwrap();m.run(500).unwrap();
  assert_eq!((m.latch(8),m.latch(6),m.latch(7)),(0,0,0));assert_eq!(m.memory(0x1f)&3,0);
  assert!(!m.adc_conversion_pending());
 }
}
#[test]
fn expression_scratch_and_paged_branching(){
 let body="let x:u8=9u8.wrapping_add(hal_adc_sample(3,32,64));write_reg(PORTD,x);write_reg(PORTB,hal_adc_result_low());loop{}";
 for count in [0,400]{
  let src=format!("fn main(){{{}{body}}}","write_reg(PORTC,0);".repeat(count));
  let b=build(&src,TARGET,CLOCK_HZ).unwrap();
  if count>0{assert!(b.words>2048);}
  let mut m=Machine::from_build(&b).unwrap();m.analog_input(3,Some(511)).unwrap();m.run(9000).unwrap();
  assert_eq!(m.latch(8),10);assert_eq!(m.latch(6),255);assert!(m.stack.is_empty());
 }
}
#[test]
fn invalid_arguments_targets_and_isr(){
 for s in ["let a:u8=hal_adc_sample(4,8,64);","let a:u8=hal_adc_sample(0,2,64);",
 "let a:u8=hal_adc_sample(0,8,0);","let a:u8=hal_adc_sample(0,8,256);",
 "let a:u8=hal_adc_sample(0,8);","let c:u8=0;let a:u8=hal_adc_sample(c,8,64);",
 "hal_adc_sample(0,8,64);","let a:u8=hal_adc_result_high(0);","hal_adc_result_low();"]{
  assert!(build(&format!("fn main(){{{s}}}"),TARGET,CLOCK_HZ).is_err(),"{s}");
 }
 assert!(build("fn main(){let a:u8=hal_adc_sample(0,8,64);}","pic16f877a",CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)]fn irq(){}fn main(){let a:u8=hal_adc_sample(0,8,64);}",TARGET,CLOCK_HZ).is_err());
}
#[test]
fn example_success_and_timeout(){
 let src=include_str!("../examples/hal_adc_poll/main.rs");
 let mut m=machine(src);m.analog_input(0,Some(1023)).unwrap();m.run(2000).unwrap();assert_eq!(m.latch(8),3);
 let mut m=machine(src);m.run(2000).unwrap();assert_eq!(m.latch(8),128);
}
