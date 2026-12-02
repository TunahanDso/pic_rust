# RustPIC ile PIC Programlama

## 01 · PIC16F887 mimarisi ve RustPIC

PIC16F887: 8 bit veri, 14 bit komut sözcüğü, 8192 sözcük flash, 368 bayt RAM, dört register bankı, sekiz seviyeli donanım çağrı stack'i. 4 MHz Fosc → Fosc/4 = 1 MHz komut çevrimi; dallanmalar daha uzun sürebilir. RustPIC syn ile sınırlı Rust sözdizimini ayrıştırıp native PIC kodu üretir. Tam Rust sahiplik, borrow checker, panic veya standart kütüphane desteği yoktur. Genel Rust programlarını bu derleyici kabul etmez.

## 02 · İlk program: GPIO blink

fn main() giriş noktasıdır. loop sonsuz tekrar sağlar. gpio_high/low, RD0'a özel yerleşik komutlardır; tüm PORTD latch'ini yazarlar. 500 ms açık + 500 ms kapalı ≈ 1 Hz. Proteus'ta RD0 pin 19 renk değiştirmeli. Fiziksel LED'e seri 330Ω direnç ekle. Alıştırma: her iki gecikmeyi 250 yap, beklenen frekans 2 Hz.

## 03 · u8, değişkenler ve aritmetik

u8 aralığı 0–255. let a:u8=12; değişmez, let mut a:u8=12; yeniden atanabilir. wrapping_add/sub taşmayı modulo 256 olarak tanımlar: 255+1→0. + ve - operatörleri mevcut sürümde desteklenmez. İki basamaklı toplama 0–198 aralığına sığar. Alıştırma: sonucu 68 yerine 0 yapan iki değer seç ve taşmayı gözlemle.

## 04 · Koşullar, döngüler ve bit işlemleri

if/else, while, loop ve break desteklenir. Karşılaştırmalar == != < >=; > ve <= yerine operandları ters çevir. & maskeleme, | bit kurma, ^ XOR, ! tüm bitleri tersleme için. Mantıksal &&/|| ve genel bool değişkenleri desteklenmez. Örnekte 3 kez yanıp söner, sonra durur. Alıştırma: sayacı 5 yap.

## 05 · Fonksiyonlar ve donanım stack'i

Yardımcı fonksiyon 0 veya 1 değişmez u8 parametre alabilir; dönüş yok veya u8 son ifade. CALL/RETURN ve W register kullanılır. Recursive/reentrant fonksiyonlar desteklenmez, en fazla yedi kullanıcı çağrı seviyesi (delay için bir seviye ayrılır). Canlı ikili ifade içinde çağrı yerine önce yerel değişkene al. Alıştırma: iki farklı girişle increment fonksiyonunu çağır.

## 06 · Register erişimi ve GPIO

TRISD bit 1=giriş, 0=çıkış. PORTD yazma latch, okuma pin seviyesidir. read_reg/write_reg yalnızca derleyicinin izin verdiği SFR isimleriyle kullanılır (PORTC/D, TRISC/D, SSPBUF, SSPCON, SSPCON2, SSPADD, SSPSTAT, PIR1). Bank seçimi derleyici tarafından üretilir. Örnekte RD0 çıkış, RD4 harici pull-down ile giriş. RD4 high ise RD0 high. Pin sürmeden önce latch'i ayarla.

## 07 · Matris keypad ve debounce

RD0–RD3 sütun, RD4–RD7 satır; satırlarda ayrı 10k pull-down. Tararken bir sütun high çıkış, kalan sütunlar giriş (yüksek empedans). Önce TRISD=255, PORTD=mask, TRISD=!mask; satır oku. Sonra tüm pinleri giriş yap. Basma ve bırakmayı 20 ms arayla tekrar doğrula. Çoklu tuşlar ghosting yapabilir; tek tuş kullanımına göre tasarlandı. Örnekte tuş taraması var; tam decode ve debounce hesap makinesi şablonunda.

## 08 · I²C: açık drenç, adres ve ACK

RC3 pin 18 SCL, RC4 pin 23 SDA. Her hatta 4.7k pull-up. Yazılımsal I²C'de PORTC latch sıfır; TRISC biti 0 hattı LOW sürer, 1 hattı serbest bırakır. START: SCL high iken SDA düşer. STOP: SCL high iken SDA yükselir. 8 bit ardından dokuzuncu clock'ta ACK low beklenir. JHD 7-bit 0x3E → yazma 0x7C. PCF8574A için mevcut model 0x38 → 0x70. Adres donanıma göre değişebilir. Örnek JHD teşhis firmware'i; keypad tuşlarına basma.

## 09 · LCD sürücüleri: JHD ve PCF8574

JHD native I²C: adres 0x7C, komut kontrol baytı 0x80, karakter kontrol baytı 0x40. PCF8574 backpack: register expander üzerinden RS/E/D4–D7 sürülür; iki nibble gerekir. Sürücüler birbirinin yerine kullanılamaz. JHD yazılımsal sürücüyle RUSTPIC yazısı Proteus'ta görüldü. PCF örneği MSSP kullanır ve farklı adresle çalışır. Fiziksel modül mapping/adres ve ACK kontrolünü yap. LCD komut 1 temizle, 128 ilk satır, 192 ikinci satır.

## 10 · Uçtan uca hesap makinesi

Deney protokolü: a*b#; * toplama, # çalıştırma. En fazla iki basamak; 99+99=198. Durum makinesi ilk sayı, ikinci sayı, hata ve sonuç aşamalarını yönetir. Tuş bırakıldıktan sonra karakter yazılır. Hata yaklaşık 1 s, sonuç 3 s gösterilir. JHD örneğinde yazılımsal I²C kullanılır. Test: 12*56#→68; 99*99#→198; 0*0#→0; 123→MAX 2 DIGITS; *→INVALID INPUT. Entegre hesap makinesi ve fiziksel devre doğrulaması ayrıca yapılmalı.

## 11 · Bellek sınırları ve güvenlik

Backend ilk 2048 program sözcüğüyle sınırlı; bank 0'da 80 değişken slotu ve ortak RAM'de geçici alan kullanır. Derleyici değişmez atamayı, bazı geçersiz ifadeleri ve recursion'ı reddeder. Rust'ın tam bellek güvenliği garantisi yoktur. Donanım register'larına yazmak elektriksel risk yaratabilir; giriş/çıkış yönü ve pin bağlantısını kontrol et. Henüz arrays, references, modules, interrupts, genel u16/u32, ownership, debugger yok. Derleyicinin test başarısı donanımın doğru çalışmasını tek başına kanıtlamaz.
