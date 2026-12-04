# İlk program: GPIO blink

fn main() giriş noktasıdır. loop sonsuz tekrar sağlar. gpio_high/low, RD0'a özel yerleşik komutlardır; tüm PORTD latch'ini yazarlar. 500 ms açık + 500 ms kapalı ≈ 1 Hz. Proteus'ta RD0 pin 19 renk değiştirmeli. Fiziksel LED'e seri 330Ω direnç ekle. Alıştırma: her iki gecikmeyi 250 yap, beklenen frekans 2 Hz.

<!-- practical-notes -->

Kod okuma: gpio_high() ve gpio_low() tüm PORTD latch'ini sırasıyla 1 ve 0 yapar; diğer PORTD çıkışları için uygun değildir. delay_ms yalnızca 1..1000 arası literal alır. 4 MHz şarttır. Süre: T≈500+500=1000 ms; f≈1/T=1 Hz. Çevrim overhead'i nedeniyle tam 1.000000 Hz bekleme.

Deney: 100 ms high, 900 ms low yap. Beklenen frekans ~1 Hz, duty cycle %10.
