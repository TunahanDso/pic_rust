# I²C: açık drenç, adres ve ACK

RC3 pin 18 SCL, RC4 pin 23 SDA. Her hatta 4.7k pull-up. Yazılımsal I²C'de PORTC latch sıfır; TRISC biti 0 hattı LOW sürer, 1 hattı serbest bırakır. START: SCL high iken SDA düşer. STOP: SCL high iken SDA yükselir. 8 bit ardından dokuzuncu clock'ta ACK low beklenir. JHD 7-bit 0x3E → yazma 0x7C. PCF8574A için mevcut model 0x38 → 0x70. Adres donanıma göre değişebilir. Örnek JHD teşhis firmware'i; keypad tuşlarına basma.

<!-- practical-notes -->

İşlem örneği: START → 0x7C → ACK → 0x80 → ACK → 0x01 → ACK → STOP, JHD temizleme komutu. Her bayt MSB önce aktarılır. 7 bit adresi sola kaydır, en düşük bit yazma/okuma yönüdür. Pull-up bağlıyken hatlar boşta HIGH. Bir cihaz LOW'a çekiyorsa HIGH sürme; pini giriş olarak bırak. SCL bekleme timeout'unda hata yönetimi gerekir. Teşhis kodunda RD0 bus stuck, RD1 NACK, RD3 tamamlandı.
