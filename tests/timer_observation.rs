// Observation-only adapter: hand encoded instructions, no private simulator state.
use rustpic::simulator::Machine;
#[test]
fn timer0_timer1_observations(){
    for (option,div) in (0..8u8).map(|b|(b,2u64<<b)).chain([(8,1)]){
        // Configure internal Timer0, write 254, then observe after write.
        let mut image=vec![0x1683,0x3000|option as u16,0x0081,0x1283,0x30fe,0x0081];
        let start=image.len();image.resize(start+1024,0);
        let mut m=Machine::new("pic16f887",image).unwrap();
        for _ in 0..start{m.step().unwrap();}
        for t in 0..=3*div+3{
            println!("0,{option},{t},{},{},{}",m.memory(1),m.memory(11)&4,m.cycles);
            if t<3*div+3{m.step().unwrap();}
        }
    }
    for bits in 0..4u8{
        // Timer1 is disabled until the final T1CON write. The model counts
        // the enable instruction cycle, so first observation is t=1.
        let mut image=vec![0x30fe,0x008e,0x30ff,0x008f,0x3001|((bits as u16)<<4),0x0090];
        let start=image.len();image.resize(start+64,0);
        let mut m=Machine::new("pic16f887",image).unwrap();
        for _ in 0..start{m.step().unwrap();}
        let div=1u64<<bits;
        for t in 1..=3*div+1{
            let v=u16::from_le_bytes([m.memory(0x0e),m.memory(0x0f)]);
            println!("1,{bits},{t},{v},{},{}",m.memory(0x0c)&1,m.cycles);
            if t<3*div+1{m.step().unwrap();}
        }
    }
}
