use rustpic::{build,TARGET,CLOCK_HZ,simulator::Machine};
const SRC:&str=r#"
static mut COUNT:u8=0;
#[interrupt(timer0)]
fn tick(){unsafe{COUNT=COUNT.wrapping_add(1);}write_reg(PORTC,read_reg(PORTC)^1);}
fn main(){
    write_reg(TRISC,0);
    write_reg(TRISD,0);
    atomic_write_u8(COUNT,hal_eeprom_read(0).wrapping_add(1));
    hal_eeprom_write(0,atomic_read_u8(COUNT));
    enable_timer0_interrupt(256);
    loop{write_reg(PORTD,atomic_read_u8(COUNT));}
}
"#;
#[test]
fn shared_byte_eeprom_and_prescaled_timer(){
    let b=build(SRC,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    for boot in 0..=2u8{
        m.run(10000).unwrap();
        assert_eq!(m.eeprom_byte(0).unwrap(),boot);
        assert_eq!(m.latch(8),boot);
        assert_eq!(m.memory(0x81)&0x2f,7);
        assert_eq!(m.memory(11)&0xa0,0xa0);
        m.run(70000).unwrap();
        assert_eq!(m.latch(8),boot+1);
        assert_eq!(m.latch(7)&1,1);
        assert_eq!(m.eeprom_byte(0).unwrap(),boot);
        m.reset();
    }
}
#[test]
fn byte_atomic_policy_rejects_invalid_access(){
    for s in [
        "fn main(){let x:u8=0;let y=atomic_read_u8(x);}",
        "static mut X:u16=0;#[interrupt(timer0)]fn tick(){}fn main(){let y=atomic_read_u8(X);}",
        "static mut X:u8=0;#[interrupt(timer0)]fn tick(){}fn main(){unsafe{X=1;}}",
        "static mut X:u8=0;#[interrupt(timer0)]fn tick(){atomic_write_u8(X,1);}fn main(){}",
        "#[interrupt(timer0)]fn tick(){hal_eeprom_write(0,1);}fn main(){}",
        "#[interrupt(timer0)]fn tick(){}fn main(){enable_timer0_interrupt(3);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn all_prescale_options(){
    for n in [1u16,2,4,8,16,32,64,128,256]{
        let s=format!("#[interrupt(timer0)]fn tick(){{}}fn main(){{enable_timer0_interrupt({n});loop{{}}}}");
        let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(100).unwrap();
        let option=m.memory(0x81);assert_eq!(option&0x20,0);
        assert_eq!(if option&8!=0{1}else{2u16<<(option&7)},n);
    }
}
