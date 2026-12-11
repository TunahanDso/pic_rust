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
fn frozen_challenge_is_parseable_and_currently_rejected(){
    assert!(syn::parse_file(ORIGINAL).is_ok());
    // Explicit baseline: replace this negative assertion with target
    // acceptance when the required compiler features are implemented.
    assert!(rustpic::build(ORIGINAL,rustpic::TARGET,rustpic::CLOCK_HZ).is_err());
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
