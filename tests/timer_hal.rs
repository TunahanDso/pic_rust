use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn compile(s:&str)->Machine{Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap()}
#[test]
fn all_valid_configurations_compile(){
 for p in [1,2,4,8,16,32,64,128,256]{
  for v in [0,255]{assert!(build(&format!("fn main(){{hal_timer0_configure({p},{v});}}"),TARGET,CLOCK_HZ).is_ok());}
 }
 for p in [1,2,4,8]{
  for v in [0,255,256,65535]{assert!(build(&format!("fn main(){{hal_timer1_configure({p},{v});}}"),TARGET,CLOCK_HZ).is_ok());}
 }
 for p in [1,4,16]{for post in 1..=16{assert!(build(&format!("fn main(){{hal_timer2_configure({p},{post},249);}}"),TARGET,CLOCK_HZ).is_ok());}}
}
#[test]
fn polling_and_clear_in_generated_firmware(){
 let s="fn main(){
    hal_timer0_configure(256,254);
    hal_timer1_configure(8,65534);
    hal_timer2_configure(16,1,249);
    while hal_timer0_elapsed()==0{}
    write_reg(PORTD,1);
    hal_timer0_clear();
    if hal_timer0_elapsed()==0{write_reg(PORTD,2);}
    while hal_timer1_elapsed()==0{}
    hal_timer1_stop();hal_timer1_clear();
    if hal_timer1_elapsed()==0{write_reg(PORTD,3);}
    while hal_timer2_elapsed()==0{}
    hal_timer2_stop();hal_timer2_clear();
    if hal_timer2_elapsed()==0{write_reg(PORTD,4);}
    loop{}
 }";
 let mut m=compile(s);m.run(12000).unwrap();
 assert_eq!(m.latch(8),4);
 assert_eq!(m.memory(0x81),0xc7);
 assert_eq!(m.memory(0x10),0x30);
 assert_eq!(m.memory(0x12),2);
 assert_eq!(m.memory(0x92),249);
 assert_eq!(m.memory(0x0c)&3,0);
 assert_eq!(m.memory(11)&0xc0,0);
 assert!(m.stack.is_empty());
}
#[test]
fn real_example_toggles_gpio(){
 let mut m=compile(include_str!("../examples/hal_timer_poll/main.rs"));
 m.run(35000).unwrap();
 assert!(m.gpio_events.iter().filter(|(_,v)|v&1!=0).count()>=2);
 assert!(m.gpio_events.iter().any(|(_,v)|v&1==0));
}
#[test]
fn invalid_parameters_and_modes_fail(){
 for body in ["hal_timer0_configure(3,0);","hal_timer0_configure(1,256);",
 "hal_timer1_configure(16,0);","hal_timer1_configure(1,65536);",
 "hal_timer2_configure(2,1,0);","hal_timer2_configure(1,0,0);",
 "hal_timer2_configure(1,17,0);","hal_timer2_configure(1,1,256);",
 "hal_timer2_configure(1,1);","let a:u8=4;hal_timer2_configure(a,1,0);",
 "hal_timer1_elapsed();","let a:u8=hal_timer1_stop();","hal_timer0_clear(1);"]{
  let err=build(&format!("fn main(){{{body}}}"),TARGET,CLOCK_HZ).unwrap_err();
  assert!(err.contains("line")||err.contains("HAL"),"{err}");
 }
 assert!(build("fn main(){hal_timer1_configure(8,0);}", "pic16f877a",CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)] fn irq(){}fn main(){hal_timer2_configure(4,1,10);}",TARGET,CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)] fn irq(){hal_timer0_clear();}fn main(){}",TARGET,CLOCK_HZ).is_err());
 assert!(build("fn hal_timer0_clear(){}fn main(){}",TARGET,CLOCK_HZ).is_err());
}
#[test]
fn ordinary_source_and_hal_expression_spill(){
 let mut m=compile("fn main(){hal_timer1_configure(8,65535);while hal_timer1_elapsed()==0{} let x:u8=4u8.wrapping_add(hal_timer1_elapsed());write_reg(PORTD,x);loop{}}");
 m.run(500).unwrap();assert_eq!(m.latch(8),5);
 let b=build("fn main(){loop{}}",TARGET,CLOCK_HZ).unwrap();assert_eq!((b.image[0],b.image[4]),(0x2805,0x2804));
}
