use rustpic::{build,simulator::Machine,TARGET,CLOCK_HZ};

fn machine(s:&str)->Machine{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    Machine::from_build(&b).unwrap()
}

#[test]
fn uart_isr_publishes_byte_and_foreground_consumes_it(){
    let mut m=machine(r#"
static mut BUFFER:[u8;8]=[0;8];
static mut HEAD:u8=0;
static mut READY:u8=0;
#[interrupt(timer2)]fn tick(){}
#[interrupt(uart_rx)]fn rx(){
    let n=atomic_read_u8(HEAD);
    shared_write_if_valid(BUFFER,n,read_reg(RCREG));
    atomic_write_u8(HEAD,n.wrapping_add(1)&7);
    atomic_write_u8(READY,1);
}
fn main(){
    write_reg(TRISD,0);
    write_reg(TRISC,0xc0);
    write_reg(SPBRG,25);
    write_reg(BAUDCTL,0);
    write_reg(TXSTA,0x24);
    write_reg(RCSTA,0x90);
    enable_uart_rx_interrupt();
    loop{
        if atomic_exchange_u8(READY,0)==1{
            let n=atomic_read_u8(HEAD).wrapping_sub(1)&7;
            write_reg(PORTD,shared_read_or_zero(BUFFER,n));
        }
    }
}
"#);
    m.run(300).unwrap();
    for i in 0..12u8{
        m.uart_receive(0x40+i,false).unwrap();
        m.run(2000).unwrap();
        assert_eq!(m.latch(8),0x40+i);
        assert_eq!(m.uart_rx_len(),0);
        assert_eq!(m.memory(11)&0x80,0x80);
    }
}

#[test]
fn bounds_reject_all_invalid_byte_indices_and_preserve_neighbors(){
    let mut m=machine(r#"
static mut GUARD:u8=0xa5;
static mut BUFFER:[u8;3]=[11,22,33];
static mut END:u8=0x5a;
#[interrupt(timer2)]fn tick(){}
fn main(){
    write_reg(TRISB,255);
    write_reg(TRISD,0);
    write_reg(TRISC,0);
    loop{
        let n=read_reg(PORTB);
        shared_write_if_valid(BUFFER,n,77);
        write_reg(PORTD,shared_read_or_zero(BUFFER,n));
        write_reg(PORTC,atomic_read_u8(GUARD)^atomic_read_u8(END));
    }
}
"#);
    for i in 0..=255u8{
        m.set_input(6,i).unwrap();
        m.run(150).unwrap();
        assert_eq!(m.latch(8),if i<3{77}else{0},"index {i}");
        assert_eq!(m.latch(7),255,"index {i}");
    }
}

#[test]
fn exchange_restores_initial_disabled_or_enabled_gie(){
    for enabled in [false,true]{
        let enable=if enabled{"enable_timer2_interrupt();"}else{""};
        let s=format!("static mut VALUE:u8=23;#[interrupt(timer2)]fn tick(){{}}fn main(){{write_reg(TRISD,0);{enable}let old=atomic_exchange_u8(VALUE,91);write_reg(PORTD,old);loop{{}}}}");
        let mut m=machine(&s);
        m.run(200).unwrap();
        assert_eq!(m.latch(8),23);
        assert_eq!(m.memory(0x20),91);
        assert_eq!(m.memory(11)&0x80,if enabled{128}else{0});
    }
}

#[test]
fn raw_access_and_wrong_shared_types_are_rejected(){
    for s in [
        "static mut A:u8=0;#[interrupt(timer2)]fn tick(){}fn main(){unsafe{A=1;}}",
        "static mut A:u8=0;#[interrupt(timer2)]fn tick(){unsafe{A=1;}}fn main(){}",
        "static mut A:[u8;2]=[0;2];#[interrupt(timer2)]fn tick(){}fn main(){unsafe{A[0]=1;}}",
        "static mut A:[u8;9]=[0;9];#[interrupt(timer2)]fn tick(){}fn main(){}",
        "static mut A:u16=0;#[interrupt(timer2)]fn tick(){}fn main(){}",
        "static mut A:u8=0;#[interrupt(timer2)]fn tick(){let x=atomic_exchange_u8(A,1);}fn main(){}",
        "static mut A:[u8;2]=[0;2];#[interrupt(timer2)]fn tick(){}fn main(){let x=atomic_read_u8(A);}",
        "fn main(){let mut a:[u8;2]=[0;2];shared_write_if_valid(a,0,1);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
