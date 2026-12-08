use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn machine(s:&str)->Machine{Machine::from_build(&build(s,TARGET,CLOCK_HZ).unwrap()).unwrap()}
#[test]
fn port_configuration_and_dynamic_write(){
 for (port,addr) in [(2,7u16),(3,8)]{
  let s=format!("fn main(){{hal_gpio_configure({port},240,5);let x:u8=hal_gpio_read({port});hal_gpio_write({port},x ^ 3);loop{{}}}}");
  let mut m=machine(&s);m.input(addr,0xa0).unwrap();m.run(500).unwrap();
  assert_eq!(m.memory(addr+128),240);
  assert_eq!(m.latch(addr),0xa6);
  assert_eq!(m.memory(addr),0xa6);
  assert!(m.stack.is_empty());
 }
}
#[test]
fn read_and_write_inside_expressions(){
 let mut m=machine("fn inc(x:u8)->u8{x.wrapping_add(1)}fn main(){hal_gpio_configure(3,240,0);hal_gpio_write(3,1u8.wrapping_add(inc(hal_gpio_read(3))));loop{}}");
 m.input(8,0x80).unwrap();m.run(500).unwrap();assert_eq!(m.latch(8),0x82);
}
#[test]
fn rejects_hal_resource_conflicts_in_both_orders(){
 for (a,b) in [
 ("hal_pwm_dual_prepare(4,249,250,750);","hal_timer2_configure(4,1,249);"),
 ("hal_pwm_dual_stop();","hal_timer2_clear();"),
 ("hal_pwm_dual_prepare(4,249,250,750);","hal_gpio_configure(2,255,0);"),
 ("hal_pwm_dual_stop();","hal_gpio_write(2,1);"),
 ("hal_pwm_dual_prepare(4,249,250,750);","let x:u8=hal_gpio_read(2);"),
 ("let x:u8=hal_pwm_dual_connect();","let y:u8=hal_timer2_elapsed();"),
 ]{
  for (first,second) in [(a,b),(b,a)]{
   let s=format!("fn main(){{{first}{second}}}");
   assert!(build(&s,TARGET,CLOCK_HZ).unwrap_err().contains("HAL resource conflict"));
  }
 }
}
#[test]
fn conflict_across_functions_and_branches(){
 for s in [
  "fn helper(){hal_timer2_stop();}fn main(){hal_pwm_dual_stop();helper();}",
  "fn unused(){hal_gpio_configure(2,0,0);}fn main(){hal_pwm_dual_stop();}",
  "fn main(){if true{hal_pwm_dual_stop();}else{hal_timer2_clear();}}"
 ]{assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("HAL resource conflict"));}
}
#[test]
fn independent_resources_coexist(){
 let mut m=machine(include_str!("../examples/hal_gpio_pwm/main.rs"));
 m.input(8,0x80).unwrap();m.run(5000).unwrap();assert_eq!(m.latch(8),1);
 assert_eq!(m.ccp1_pwm().unwrap().1,250.);assert_eq!(m.ccp2_pwm().unwrap().1,750.);
 m.input(8,0).unwrap();m.run(100).unwrap();assert_eq!(m.latch(8),0);
 assert!(build("fn main(){hal_timer2_configure(4,1,249);hal_gpio_configure(2,255,0);hal_timer1_configure(8,0);hal_timer0_configure(2,0);}",TARGET,CLOCK_HZ).is_ok());
}
#[test]
fn invalid_gpio_rejected(){
 for s in ["hal_gpio_configure(1,0,0);","hal_gpio_configure(2,256,0);","hal_gpio_configure(3,0,256);","hal_gpio_write(4,0);","hal_gpio_write(2,256);","hal_gpio_write(2);","let p:u8=2;hal_gpio_write(p,1);","hal_gpio_read(3);","let x:u8=hal_gpio_read(0);","let x:u8=hal_gpio_read();"]{
  assert!(build(&format!("fn main(){{{s}}}"),TARGET,CLOCK_HZ).is_err(),"{s}");
 }
 assert!(build("fn main(){hal_gpio_write(3,1);}","pic16f877a",CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)]fn irq(){}fn main(){hal_gpio_write(3,1);}",TARGET,CLOCK_HZ).is_err());
}
