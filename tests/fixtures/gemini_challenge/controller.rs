#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};

// PIC16F887 Register adresleri
const STATUS: *mut u8 = 0x03 as *mut u8;
const PORTB:  *mut u8 = 0x06 as *mut u8;
const TRISB:  *mut u8 = 0x86 as *mut u8; // Bank 1!
const INTCON: *mut u8 = 0x0B as *mut u8;

// 1. Flash (Program Belleği) içinde durması gereken sabit tablo (RAM harcamamalı)
static DUTY_LUT: [u8; 8] = [0, 15, 35, 70, 120, 180, 225, 255];

// 2. Kesme ile main arasında paylaşılan değişken
static mut TICK_COUNT: u16 = 0;

#[derive(Copy, Clone)]
enum Mode {
    Idle,
    RampUp(u8),
    Hold(u8),
}

struct Controller {
    mode: Mode,
    last_tick: u16,
}

impl Controller {
    fn step(&mut self, now: u16) -> u8 {
        if now.wrapping_sub(self.last_tick) < 10 {
            return match self.mode {
                Mode::Idle => 0,
                Mode::RampUp(i) | Mode::Hold(i) => DUTY_LUT[(i & 7) as usize],
            };
        }
        self.last_tick = now;

        self.mode = match self.mode {
            Mode::Idle => Mode::RampUp(0),
            Mode::RampUp(i) if i < 7 => Mode::RampUp(i + 1),
            Mode::RampUp(_) => Mode::Hold(7),
            Mode::Hold(i) if i > 0 => Mode::Hold(i - 1),
            Mode::Hold(_) => Mode::Idle,
        };

        match self.mode {
            Mode::Idle => 0,
            Mode::RampUp(i) | Mode::Hold(i) => DUTY_LUT[(i & 7) as usize],
        }
    }
}

// 3. Kesme Rutini (0x0004 vektörü, W/STATUS/PCLATH kaydedip geri yüklemeli)
#[no_mangle]
pub unsafe extern "C" fn isr() {
    let intcon = read_volatile(INTCON);
    if (intcon & 0x04) != 0 { // T0IF kontrolü
        TICK_COUNT = TICK_COUNT.wrapping_add(1);
        write_volatile(INTCON, intcon & !0x04);
    }
}

#[no_mangle]
pub extern "C" fn main() -> ! {
    unsafe {
        // Bank 1'deki TRISB'ye yazma
        write_volatile(TRISB, 0x00);
        write_volatile(PORTB, 0x00);
    }

    let mut ctrl = Controller {
        mode: Mode::Idle,
        last_tick: 0,
    };

    loop {
        // 16-bit atomic olmayan okuma (gerçekte GIE kapatıp okumak gerekir)
        let now = unsafe { read_volatile(&TICK_COUNT as *const u16) };
        let out = ctrl.step(now);
        unsafe { write_volatile(PORTB, out); }
    }
}
