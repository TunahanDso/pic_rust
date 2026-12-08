use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
fn compile(source:&str)->Machine{Machine::from_build(&build(source,TARGET,CLOCK_HZ).unwrap()).unwrap()}
#[test]
fn generated_pwm_example(){
 let mut m=compile(include_str!("../examples/hal_pwm_dual/main.rs"));
 m.run(5000).unwrap();
 assert_eq!(m.memory(0x87)&6,0);
 let (p,a,_)=m.ccp1_pwm().unwrap();let (q,b,_)=m.ccp2_pwm().unwrap();
 assert_eq!((p,a,q,b),(1000,250.,1000,750.));
 assert_eq!(m.memory(0x19d),1);
 assert_eq!(m.memory(11)&0xc0,0);
}
#[test]
fn wait_for_period_and_preserve_other_pin_directions(){
 let s="fn main(){write_reg(TRISC,0xa9);hal_pwm_dual_prepare(16,249,250,750);
 let early:u8=hal_pwm_dual_connect();write_reg(PORTD,early);
 loop{}}";
 let mut m=compile(s);m.run(300).unwrap();
 assert_eq!(m.memory(0x87),0xaf);
 assert_eq!(m.latch(8),0);assert!(m.ccp1_pwm().is_none());assert!(m.ccp2_pwm().is_none());
 m.run(5000).unwrap();assert_eq!(m.memory(0x87),0xaf);
 let mut m=compile("fn main(){write_reg(TRISC,0xa9);hal_pwm_dual_prepare(16,249,250,750);
 while hal_pwm_dual_connect()==0{} write_reg(PORTD,1);loop{}}");
 m.run(7000).unwrap();assert_eq!(m.latch(8),1);assert_eq!(m.memory(0x87),0xa9);
 assert_eq!(m.ccp1_pwm().unwrap().1,1000.);assert_eq!(m.ccp2_pwm().unwrap().1,3000.);
}
#[test]
fn stop_disconnects_both_and_keeps_other_bits(){
 let mut m=compile("fn main(){write_reg(TRISC,0xa9);hal_pwm_dual_prepare(4,31,32,96);
 while hal_pwm_dual_connect()==0{} hal_pwm_dual_stop();loop{}}");
 m.run(1500).unwrap();
 assert_eq!(m.memory(0x87),0xaf);assert_eq!(m.memory(0x12)&4,0);
 assert_eq!((m.memory(0x17),m.memory(0x1d)),(0,0));
 assert!(m.ccp1_pwm().is_none()&&m.ccp2_pwm().is_none());
}
#[test]
fn valid_matrix_and_duty_boundaries(){
 for p in [1u16,4,16]{for pr in [0u16,3,31,255]{
    let top=(4*(pr+1)).min(1023);
    for (a,b) in [(0,top),(top,0),(1,top-1),(top,top)]{
      let source=format!("fn main(){{hal_pwm_dual_prepare({p},{pr},{a},{b});while hal_pwm_dual_connect()==0{{}}loop{{}}}}");
      let mut m=compile(&source);m.run(10000).unwrap();
      let (period,high1,_)=m.ccp1_pwm().unwrap();let (period2,high2,_)=m.ccp2_pwm().unwrap();
      assert_eq!(period,u32::from(pr+1)*u32::from(p));
      assert_eq!(period2,period);
      assert_eq!(high1,f32::from(a)*f32::from(p)/4.);
      assert_eq!(high2,f32::from(b)*f32::from(p)/4.);
    }
 }}
}
#[test]
fn invalid_literal_arity_target_and_interrupt_rejected(){
 for s in ["hal_pwm_dual_prepare(2,249,0,0);","hal_pwm_dual_prepare(1,256,0,0);",
 "hal_pwm_dual_prepare(1,0,5,0);","hal_pwm_dual_prepare(1,255,0,1024);",
 "hal_pwm_dual_prepare(1,249,0);","let d:u8=4;hal_pwm_dual_prepare(1,249,d,0);",
 "hal_pwm_dual_connect();","let x:u8=hal_pwm_dual_stop();"]{
  assert!(build(&format!("fn main(){{{s}}}"),TARGET,CLOCK_HZ).is_err(),"{s}");
 }
 assert!(build(include_str!("../examples/hal_pwm_dual/main.rs"),"pic16f877a",CLOCK_HZ).is_err());
 assert!(build("#[interrupt(timer2)]fn irq(){}fn main(){hal_pwm_dual_prepare(1,4,1,2);}",TARGET,CLOCK_HZ).is_err());
}
