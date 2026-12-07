use rustpic::{build,DEVICES,REGISTER_NAMES,CLOCK_HZ};
#[test]
fn f88x_register_addresses_and_banking(){
 let expected=[("CM1CON0",0x107),("CM2CON0",0x108),("CM2CON1",0x109),("WPUB",0x95),("IOCB",0x96),("VRCON",0x97),("SPBRGH",0x9a),("PWM1CON",0x9b),("ECCPAS",0x9c),("PSTRCON",0x9d),("BAUDCTL",0x187),("SRCON",0x185),("PORTE",0x9),("TRISE",0x89),("OPTION_REG",0x81)];
 for d in DEVICES {
  for (name,address) in expected {
   assert_eq!(d.register(name),if d.legacy{None}else{Some(address)});
   assert!(REGISTER_NAMES.contains(&name));
   let code=format!("fn main(){{write_reg({name},0);loop{{}}}}");
   assert_eq!(build(&code,d.id,CLOCK_HZ).is_ok(),!d.legacy);
  }
 }
 let code="fn main(){write_reg(CM1CON0,0);write_reg(CM2CON0,0);write_reg(CM2CON1,0);loop{}}";
 let b=build(code,"pic16f887",CLOCK_HZ).unwrap();
 for f in [7,8,9]{assert!(b.image.windows(3).any(|w|w==[0x1283,0x1703,0x80|f]));}
}
#[test]
fn register_diagnostic_points_to_argument(){
 let source="fn main(){\n    write_reg(CM1CONO,0);\n}";
 let err=build(source,"pic16f887",CLOCK_HZ).unwrap_err();
 assert!(err.starts_with("[line 2, col 15]"),"{err}");
}
