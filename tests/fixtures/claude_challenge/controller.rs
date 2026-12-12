// TRS-CH-004 behavior-equivalent RustPIC dialect candidate.
// The original Claude C source remains unchanged in benchmarks.
// Explicit wrapping byte arithmetic and compiler-managed Timer0 ABI.
static SEG:[u8;16]=[
    0x3f,0x06,0x5b,0x4f,0x66,0x6d,0x7d,0x07,
    0x7f,0x6f,0x77,0x7c,0x39,0x5e,0x79,0x71
];
static mut SECONDS:u8=0;
static mut TICKS:u8=0;

#[interrupt(timer0)]
fn tick(){
    unsafe{
        TICKS=TICKS.wrapping_add(1);
        if TICKS==15{
            TICKS=0;
            SECONDS=SECONDS.wrapping_add(1);
            write_reg(PORTC,read_reg(PORTC)^1);
        }
    }
}
fn main(){
    write_reg(ANSEL,0);
    write_reg(ANSELH,0);
    write_reg(PORTB,0);
    write_reg(PORTC,0);
    write_reg(PORTD,0);
    write_reg(TRISB,0x80);
    write_reg(TRISD,0x80);
    write_reg(TRISC,read_reg(TRISC)&0xfe);
    atomic_write_u8(SECONDS,hal_eeprom_read(0).wrapping_add(1));
    hal_eeprom_write(0,atomic_read_u8(SECONDS));
    enable_timer0_interrupt(256);
    loop{
        let s=atomic_read_u8(SECONDS);
        write_reg(PORTD,SEG[s&0x0f]);
        write_reg(PORTB,SEG[s>>4]);
    }
}
