use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine};
const BOOT:&str="fn main(){let old=hal_eeprom_read(0);let next=old.wrapping_add(1);hal_eeprom_write(0,next);write_reg(PORTD,hal_eeprom_read(0));loop{}}";
#[test]
fn persistent_boot_counter_and_fresh_machine(){
    let b=build(BOOT,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    assert_eq!(m.eeprom_byte(0).unwrap(),255);
    for expected in 0..=5{
        m.run(10000).unwrap();
        assert_eq!(m.eeprom_byte(0).unwrap(),expected);
        assert_eq!(m.latch(8),expected);
        assert_eq!(m.eeprom_byte(1).unwrap(),255);
        assert_eq!(m.memory(0x18c)&6,0);
        assert_eq!(m.memory(11)&128,0);
        m.reset();
    }
    assert_eq!(Machine::from_build(&b).unwrap().eeprom_byte(0).unwrap(),255);
}
#[test]
fn data_eeprom_address_boundaries_and_read_after_write(){
    let b=build("fn main(){hal_eeprom_write(255,0xA5);hal_eeprom_write(0,0x5A);write_reg(PORTD,hal_eeprom_read(255)^hal_eeprom_read(0));loop{}}",TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(20000).unwrap();
    assert_eq!(m.eeprom_byte(0).unwrap(),0x5a);assert_eq!(m.eeprom_byte(255).unwrap(),0xa5);
    assert_eq!(m.eeprom_byte(254).unwrap(),255);assert_eq!(m.latch(8),255);
}
#[test]
fn reset_during_write_is_not_successful_completion(){
    let b=build(BOOT,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    for _ in 0..1000{m.step().unwrap();if m.memory(0x18c)&2!=0{break}}
    assert_ne!(m.memory(0x18c)&2,0);assert_eq!(m.eeprom_byte(0).unwrap(),255);
    m.reset();assert_eq!(m.memory(0x18c)&8,8);assert_eq!(m.eeprom_byte(0).unwrap(),255);
    m.run(10000).unwrap();assert_eq!(m.eeprom_byte(0).unwrap(),0);
}
#[test]
fn invalid_eeprom_usage_is_rejected(){
    for s in ["fn main(){let v=hal_eeprom_read(256);}","fn main(){hal_eeprom_write(256,1);}","fn main(){let a:u8=1;let v=hal_eeprom_read(a);}","fn main(){hal_eeprom_write(0,256);}","fn main(){hal_eeprom_read(0);}"]{
        assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");
    }
    assert!(build(BOOT,"pic16f877a",CLOCK_HZ).is_err());
}
