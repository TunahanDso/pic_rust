//! Explicitly invoked external integrations; no shell interpolation.
use std::{path::PathBuf,process::Command,sync::mpsc::{self,Receiver}};
pub struct Job {rx:Receiver<String>}
impl Job {
 pub fn poll(&self)->Option<String>{match self.rx.try_recv(){Ok(s)=>Some(s),Err(mpsc::TryRecvError::Empty)=>None,Err(_)=>Some("Worker disconnected".into())}}
}
pub fn start(exe:PathBuf,args:Vec<String>)->Job{
 let (tx,rx)=mpsc::channel();
 std::thread::spawn(move||{
  let result=Command::new(exe).args(args).output().map(|o|format!("Process exit: {} (inspect tool output; exit code alone is not hardware verification)\n{}\n{}",o.status,String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr))).unwrap_or_else(|e|format!("Launch failed: {e}"));
  let _=tx.send(result.chars().take(100_000).collect());
 });Job{rx}
}
pub fn programmer_args(target:&str,tool:&str,hex:&str,program:bool)->Result<Vec<String>,String>{
 let d=rustpic::device_info(target).ok_or("Unsupported target")?;
 if !["PK3","PK4","PK5"].contains(&tool){return Err("Unsupported programmer selection".into());}
 let p=std::path::Path::new(hex);if !p.is_file()||p.extension().and_then(|x|x.to_str())!=Some("hex"){return Err("Select an existing HEX file".into());}
 let p=p.canonicalize().map_err(|e|e.to_string())?;
 let mut args=vec![format!("-P{}",d.id.trim_start_matches("pic").to_uppercase()),format!("-TP{tool}"),format!("-F{}",p.display())];
 // IPECMD's -TPPK4 etc. Tool syntax varies by installed version; inspect -? first.
 // No tool-provided target power flag. Program may erase the device.
 if program{args.push("-M".into());}args.push("-Y".into());Ok(args)
}
pub fn catalog()->Vec<crate::intelligence::Extension>{
 use crate::intelligence::{Extension,Snippet};
 [
 ("tunix-gpio","GPIO Toolkit",vec![("rbout","write_reg(PORTB, 0);\nwrite_reg(TRISB, 254);","RB0 output"),("rdinput","write_reg(TRISD, 255);","PORTD inputs (40-pin)"),("rdbit","let pin: u8 = read_reg(PORTD) & 16;","RD4 sample (40-pin)")]),
 ("tunix-timer","Timer register toolkit",vec![("timer0","write_reg(TMR0, 0);","Clear TMR0 (device configuration separate)"),("timer1off","write_reg(T1CON, 0);","Stop Timer1")]),
 ("tunix-i2c","I2C / LCD toolkit",vec![("i2cinit","write_reg(SSPCON, 0);\nwrite_reg(PORTC, 0);\nwrite_reg(TRISC, 255);","Open-drain software I2C setup"),("lcdjhd",include_str!("../../examples/jhd_soft_probe/main.rs"),"Complete JHD diagnostic; replace empty source manually")]),
 ("tunix-keypad","Matrix keypad examples",vec![("keypad",include_str!("../../examples/keypad_scan/main.rs"),"Complete 4x4 keypad example; PORTD target required")]),
 ("tunix-arithmetic","Arithmetic / Aritmetik",vec![("arithmetic_demo",include_str!("../../examples/arithmetic/main.rs"),"Complete arithmetic example"),("wrap_add","let sum: u8 = a.wrapping_add(b);","Modulo 256 addition; define a and b")]),
 ("tunix-blink","LED / GPIO labs",vec![("blink_lab",include_str!("../../examples/blink/main.rs"),"Complete blink example")]),
 ("tunix-pwm","CCP2 PWM / Motor",vec![("motor_lab",include_str!("../../examples/experiment6/main.rs"),"Complete PIC16F887 experiment 6"),("pwm_stop","write_reg(CCP2CON, 0);\nwrite_reg(T2CON, 0);","Disable modeled PWM and Timer2")]),
 ("tunix-lcd","LCD / Display labs",vec![("lcd_demo",include_str!("../../examples/lcd/main.rs"),"Complete LCD example; inspect wiring")]),
 ("tunix-jhd","JHD native I2C diagnostics",vec![("jhd_probe",include_str!("../../examples/jhd_probe/main.rs"),"Complete hardware I2C probe"),("jhd_soft",include_str!("../../examples/jhd_soft_probe/main.rs"),"Complete software I2C probe")]),
 ("tunix-calculator","Calculator / Hesap makinesi",vec![("calc_jhd",include_str!("../../examples/calculator_jhd/main.rs"),"Complete JHD example"),("calc_pcf",include_str!("../../examples/calculator/main.rs"),"Complete PCF8574 example")]),
 ("tunix-bitwise","Bit operations / Bit işlemleri",vec![("setbit0","write_reg(PORTB, read_reg(PORTB) | 1);","Set bit 0"),("clearbit0","write_reg(PORTB, read_reg(PORTB) & 254);","Clear bit 0"),("togglebit0","write_reg(PORTB, read_reg(PORTB) ^ 1);","Toggle bit 0")]),
 ("tunix-uart","UART register toolkit",vec![("uart_off","write_reg(TXSTA, 0);\nwrite_reg(RCSTA, 0);","Disable serial transmitter and receiver"),("uart_sample","let value: u8 = read_reg(RCREG);","Read RX register; check readiness first")]),
 ("tunix-adc","ADC register toolkit",vec![("adc_off","write_reg(ADCON0, 0);","Disable ADC"),("adc_hi","let value: u8 = read_reg(ADRESH);","Read high result; configure ADC first")]),
 ("tunix-timing","Timing / Delay",vec![("wait100","delay_ms(100);","100 ms delay"),("wait1000","delay_ms(1000);","1 s delay"),("timer2_off","write_reg(T2CON, 0);","Stop Timer2")]),
 ("tunix-functions","Functions / Fonksiyonlar",vec![("helper_u8","fn helper(value: u8) -> u8 {\n    value.wrapping_add(1)\n}","Byte helper"),("countdown","while value != 0 {\n    value = value.wrapping_sub(1);\n}","Requires mutable value")]),
 ].into_iter().map(|(id,name,items)|Extension{schema_version:1,id:id.into(),name:name.into(),version:"2.0.0".into(),snippets:items.into_iter().map(|(prefix,body,description)|Snippet{name:prefix.into(),prefix:prefix.into(),body:body.into(),description:description.into()}).collect()}).collect()
}
#[cfg(test)]mod tests{use super::*;#[test]fn catalog_valid(){for p in catalog(){p.validate().unwrap();}}#[test]fn args(){let d=tempfile::tempdir().unwrap();let p=d.path().join("a.hex");std::fs::write(&p,":00000001FF").unwrap();let args=programmer_args("pic16f887","PK4",p.to_str().unwrap(),true).unwrap();assert_eq!(args[0],"-P16F887");assert_eq!(args[1],"-TPPK4");assert!(args.contains(&"-M".to_string()));}}
