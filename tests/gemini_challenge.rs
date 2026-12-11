//! Host-side behavioral oracle for the frozen challenge; NOT target execution.
const ORIGINAL:&str=include_str!("fixtures/gemini_challenge/original.rs");

#[derive(Default)]
struct Reference{buf:[u16;8],idx:usize}
impl Reference{
    fn step(&mut self,raw:u8)->String{
        self.buf[self.idx]=u16::from(raw);
        self.idx=(self.idx+1)%self.buf.len();
        let filtered=(self.buf.iter().map(|&v|u32::from(v)).sum::<u32>()/8) as u16;
        let depth=usize::from(raw&15).min(12);
        let chk=u32::from(filtered)*depth as u32;
        format!("Val: {}, Chk: {:#010X}\n",filtered,chk)
    }
}
#[test]
fn frozen_challenge_compiles_without_source_rewrite(){
    assert!(syn::parse_file(ORIGINAL).is_ok());
    let b=rustpic::build(ORIGINAL,rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
    assert!(b.words<=8192);assert!(b.bank_zero_slots<=80);
    assert!(rustpic::analyze_source_flow(ORIGINAL,rustpic::TARGET,rustpic::CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn cold_start_and_checksum_depth_cap(){
    let mut r=Reference::default();
    assert_eq!(r.step(15),"Val: 1, Chk: 0x0000000C\n");
    assert_eq!(r.step(255),"Val: 33, Chk: 0x0000018C\n");
    assert_eq!(r.step(0),"Val: 33, Chk: 0x00000000\n");
}
#[test]
fn steady_state_and_ring_wrap(){
    let mut r=Reference::default();
    for _ in 0..7{r.step(255);}
    assert_eq!(r.step(255),"Val: 255, Chk: 0x00000BF4\n");
    assert_eq!(r.step(0),"Val: 223, Chk: 0x00000000\n");
}


const CONTROLLER:&str=include_str!("fixtures/gemini_challenge/controller.rs");
#[derive(Clone,Copy)]
enum Mode{Idle,Ramp(u8),Hold(u8)}
struct Controller{mode:Mode,last:u16}
impl Controller{
    fn step(&mut self,now:u16)->u8{
        if now.wrapping_sub(self.last)>=10{
            self.last=now;
            self.mode=match self.mode{
                Mode::Idle=>Mode::Ramp(0),
                Mode::Ramp(i) if i<7=>Mode::Ramp(i+1),
                Mode::Ramp(_)=>Mode::Hold(7),
                Mode::Hold(i) if i>0=>Mode::Hold(i-1),
                Mode::Hold(_)=>Mode::Idle,
            };
        }
        const LUT:[u8;8]=[0,15,35,70,120,180,225,255];
        match self.mode{Mode::Idle=>0,Mode::Ramp(i)|Mode::Hold(i)=>LUT[(i&7) as usize]}
    }
}
#[test]
fn controller_frozen_source_compiles_and_reset_is_idle(){
    assert!(syn::parse_file(CONTROLLER).is_ok());
    let b=rustpic::build(CONTROLLER,rustpic::TARGET,rustpic::CLOCK_HZ).unwrap();
    assert_eq!(b.image[4],0x00fd);
    assert!(b.image.contains(&0x0009));
    let mut m=rustpic::simulator::Machine::from_build(&b).unwrap();
    m.run(3000).unwrap();
    // The exact source never configures Timer0 or sets GIE/T0IE.
    assert_eq!(m.latch(0x86),0);
    assert_eq!(m.latch(6),0);
    assert_eq!(m.memory(11)&0xa0,0);
    assert!(!m.interrupt_active());
}
#[test]
fn freestanding_entry_rejects_invalid_signatures(){
    for body in [
        "#[no_mangle] pub extern \"C\" fn main()->!{loop{break;}}",
        "#[no_mangle] pub extern \"C\" fn main(){}",
        "fn main(){loop{}}",
        "#[no_mangle] pub extern \"C\" fn main()->!{loop{}} #[no_mangle] pub extern \"C\" fn isr(){}",
        "#[no_mangle] pub extern \"C\" fn main()->!{loop{}} #[no_mangle] pub unsafe extern \"C\" fn isr(x:u8){}",
    ]{
        let s=format!("#![no_std] #![no_main] {body}");
        assert!(rustpic::build(&s,rustpic::TARGET,rustpic::CLOCK_HZ).is_err(),"{s}");
    }
}
#[test]
fn freestanding_rejects_unsafe_interrupt_control_writes(){
    let s=CONTROLLER.replace("intcon & !0x04","0xff");
    assert!(rustpic::build(&s,rustpic::TARGET,rustpic::CLOCK_HZ).is_err());
    let s=CONTROLLER.replace("let intcon =","let mut intcon =");
    assert!(rustpic::build(&s,rustpic::TARGET,rustpic::CLOCK_HZ).is_err());
}
#[test]
fn controller_oracle_ramp_hold_wrap(){
    let mut c=Controller{mode:Mode::Idle,last:0};
    let expected=[0,0,15,35,70,120,180,225,255,255,225,180,120,70,35,15,0,0];
    for (i,&value) in expected.iter().enumerate(){assert_eq!(c.step(i as u16*10),value);}
    let mut c=Controller{mode:Mode::Ramp(2),last:65530};
    assert_eq!(c.step(3),35);assert_eq!(c.step(4),70);
}
