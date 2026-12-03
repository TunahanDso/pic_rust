#![no_std]
#![no_main]

use core::{panic::PanicInfo, ptr::{read_volatile, write_volatile}};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! { loop {} }

// ATmega328P: Arduino Uno R3 / classic Nano, 16 MHz.
// D13 is PB5. Timer0 overflow at 16 MHz / 64 / 256 = 976.56 Hz.
#[no_mangle]
pub extern "C" fn main() -> ! {
    unsafe {
        let ddrb = 0x24 as *mut u8;
        let portb = 0x25 as *mut u8;
        let tifr0 = 0x35 as *mut u8;
        write_volatile(ddrb, read_volatile(ddrb) | 0x20);
        write_volatile(0x44 as *mut u8, 0);
        write_volatile(0x45 as *mut u8, 3);
        loop {
            write_volatile(portb, read_volatile(portb) ^ 0x20);
            for _ in 0..488u16 {
                write_volatile(tifr0, 1);
                while read_volatile(tifr0) & 1 == 0 {}
            }
        }
    }
}
