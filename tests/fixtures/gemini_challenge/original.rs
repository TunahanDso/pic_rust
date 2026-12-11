#![no_std]
#![no_main]

use core::fmt::Write;

// 1. Dinamik Dispatch (vtable ve fonksiyon işaretçisi)
trait Filter {
    fn apply(&mut self, input: u16) -> u16;
}

struct MovingAvg {
    buf: [u16; 8],
    idx: usize,
}

impl Filter for MovingAvg {
    fn apply(&mut self, input: u16) -> u16 {
        self.buf[self.idx] = input;
        self.idx = (self.idx + 1) % self.buf.len();
        let sum: u32 = self.buf.iter().map(|&x| x as u32).sum();
        (sum / 8) as u16
    }
}

struct DummyUart;
impl Write for DummyUart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            // TXREG'e yazma simülasyonu
            unsafe { core::ptr::write_volatile(0x19 as *mut u8, b); }
        }
        Ok(())
    }
}

// 2. Çalışma zamanına bağlı özyineleme (8 seviyeli stack katili)
#[inline(never)]
fn recursive_checksum(data: &[u16], depth: u8) -> u32 {
    if depth == 0 || data.is_empty() {
        return 0;
    }
    let head = data[0] as u32;
    head.wrapping_add(recursive_checksum(&data[1..], depth - 1))
}

// 3. Trait Object (&mut dyn Filter) ve yüksek seviye formatlama
#[inline(never)]
fn process(filter: &mut dyn Filter, uart: &mut DummyUart, raw: u16, depth: u8) {
    let filtered = filter.apply(raw);
    let data = [filtered; 12];
    let chk = recursive_checksum(&data, depth);

    // 4. core::fmt makinesi (Flash katili)
    let _ = writeln!(uart, "Val: {}, Chk: {:#010X}", filtered, chk);
}

#[no_mangle]
pub extern "C" fn main() -> ! {
    let mut filter = MovingAvg { buf: [0; 8], idx: 0 };
    let mut uart = DummyUart;

    loop {
        // Çalışma zamanında donanımdan (ör. PORTA/ADC) okunan değer
        let raw = unsafe { core::ptr::read_volatile(0x1E as *const u8) } as u16;
        let depth = (raw & 0x0F) as u8; // 0..15 arası derinlik
        process(&mut filter, &mut uart, raw, depth);
    }
}
