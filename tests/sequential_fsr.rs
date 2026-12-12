use rustpic::{build,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
const RECORD:&str="struct R{tag:u8,a:u16,b:u32,tail:u8} impl R{fn update(&mut self,a:u16,b:u32){self.a=a;self.b=b;}fn valid(&self)->bool{self.tag==17&&self.a==0xABCD&&self.b==0x12345678&&self.tail==29}} fn main(){let mut r=R{tag:17,a:0,b:0,tail:29};r.update(0xABCD,0x12345678);if r.valid(){gpio_high();}loop{}}";
const SCALAR:&str="fn f(a:&mut u16,b:&mut u32){*a=(*a).wrapping_add(1);*b=(*b).wrapping_add(1);}fn main(){let mut a=65535u16;let mut b=0x12FFFFFFu32;f(&mut a,&mut b);if a==0&&b==0x13000000{gpio_high();}loop{}}";
fn check(s:&str,target:&str){
    let b=build(s,target,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();
    assert!(m.stack.is_empty());
    assert_eq!(m.latch(if target=="pic16f882"||target=="pic16f883"||target=="pic16f886"||target=="pic16f873a"||target=="pic16f876a"{6}else{8})&1,1,"{target}");
    assert!(b.image.contains(&0x0A84),"expected contiguous INCF FSR,F");
}
#[test]fn record_field_transfers_preserve_neighbors(){check(RECORD,TARGET);}
#[test]fn scalar_reference_transfers_preserve_carry(){check(SCALAR,TARGET);}
#[test]fn all_classic_profiles_use_general_indirect_transfers(){
    for d in DEVICES{
        let b=build(SCALAR,d.id,CLOCK_HZ).unwrap();
        let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();
        assert!(m.stack.is_empty());
        assert_eq!(m.latch(d.gpio_port() as u16)&1,1,"{}",d.id);
        assert!(b.image.contains(&0x0A84));
    }
}
