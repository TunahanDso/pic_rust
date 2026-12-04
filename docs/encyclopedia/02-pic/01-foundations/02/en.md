# First program: GPIO blink

fn main() is the entry point; loop repeats forever. gpio_high/low are RD0 intrinsics that write the PORTD latch. 500 ms on + 500 ms off ≈ 1 Hz. RD0 pin 19 should toggle in Proteus. Use a 330-ohm series resistor on a real LED. Exercise: change both delays to 250; expect 2 Hz.

<!-- practical-notes -->

Code reading: gpio_high/low write the full PORTD latch as 1 and 0, unsuitable for independent outputs. delay_ms accepts only literals 1..1000. Requires 4 MHz. T≈1000 ms; f≈1 Hz, with overhead.

Experiment: 100 ms high, 900 ms low. Expect ~1 Hz and 10% duty cycle.
