use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};
const SOURCE:&str=include_str!("../examples/timer2_interrupt/main.rs");
#[test]
fn generated_vector_and_periodic_timer2(){
 let b=build(SOURCE,TARGET,CLOCK_HZ).unwrap();
 assert_eq!(b.image[4],0x00fd);
 assert!(b.image.contains(&9));
 assert_ne!(b.image[0],0x2805);
 let mut m=Machine::from_build(&b).unwrap();
 let mut count=0;let mut was=false;
 for _ in 0..2400{
    m.step().unwrap();
    let active=m.interrupt_active();
    if active&&!was{count+=1;}
    was=active;
 }
 assert!(count>=4,"{count}");
 assert_eq!(m.latch(8),1);
 assert_eq!(m.latch(7),1);
 assert!(m.stack.len()<=1);
 while m.interrupt_active(){m.step().unwrap();}
 assert!(m.stack.is_empty());
}
#[test]
fn interrupt_masks_and_enable_are_explicit(){
 let s=SOURCE.replace("enable_timer2_interrupt();","");
 let b=build(&s,TARGET,CLOCK_HZ).unwrap();
 let mut m=Machine::from_build(&b).unwrap();m.run(3000).unwrap();
 assert_eq!(m.latch(8),0);assert_eq!(m.latch(7),1);assert_eq!(m.latch(0x0c)&2,2);
}
#[test]
fn invalid_handlers_fail_closed(){
 for s in [
 "#[interrupt(timer0)] fn irq(){} fn main(){}",
 "#[interrupt(timer2)] fn irq(a:u8){} fn main(){}",
 "#[interrupt(timer2)] fn irq()->u8{1} fn main(){}",
 "#[interrupt(timer2)] fn irq(){delay_ms(1);}fn main(){}",
 "#[interrupt(timer2)] fn irq(){loop{}}fn main(){}",
 "#[interrupt(timer2)] fn irq(){write_reg(T2CON,4);}fn main(){}",
 "#[interrupt(timer2)] fn irq(){enable_timer2_interrupt();}fn main(){}",
 "#[interrupt(timer2)] fn irq(){} #[interrupt(timer2)] fn irq2(){}fn main(){}",
 "#[interrupt(timer2)] fn irq(){} fn irq(){}fn main(){}",
 "#[interrupt(timer2)] fn irq(){} fn main(){write_reg(PIR1,0);}",
 "#[interrupt(timer2)] fn irq(){} fn main(){irq();}",
 "fn main(){enable_timer2_interrupt();}",
 ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
 assert!(build(SOURCE,"pic16f877a",CLOCK_HZ).is_err());
 let large=format!("#[interrupt(timer2)] fn irq(){{}}fn main(){{{}}}","write_reg(PORTC,0);".repeat(450));
 assert!(build(&large,TARGET,CLOCK_HZ).unwrap_err().contains("2048"));
}
