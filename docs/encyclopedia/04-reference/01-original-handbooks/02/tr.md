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

# Uygulama notları ve alıştırmalar

## 01

Harvard mimarisi: program ve veri bellekleri ayrıdır. W çalışma register'ı, STATUS bayraklar ve bank seçimini, TRIS yönü tutar. CALL dönüş adresini donanım stack'ine koyar; RETURN geri alır. Derleyici reset vektörü 0x0000, kesme vektörü 0x0004 ve configuration word'leri üretir. Kullanılmayan interrupt vektörü döngüye girer; kesme programlama desteklenmez.

Kontrol sorusu: 4 MHz'de 1000 tek çevrimli komut kaç ms sürer? Yanıt: 1 ms (dallanma ek çevrimleri hariç).

## 02

Kod okuma: gpio_high() ve gpio_low() tüm PORTD latch'ini sırasıyla 1 ve 0 yapar; diğer PORTD çıkışları için uygun değildir. delay_ms yalnızca 1..1000 arası literal alır. 4 MHz şarttır. Süre: T≈500+500=1000 ms; f≈1/T=1 Hz. Çevrim overhead'i nedeniyle tam 1.000000 Hz bekleme.

Deney: 100 ms high, 900 ms low yap. Beklenen frekans ~1 Hz, duty cycle %10.

## 03

Örnek hesap: 250.wrapping_add(10) → 4; 0.wrapping_sub(1) → 255. Taşma kontrolü istiyorsan işlemden önce sınır testi yap (örneğin a >= 246 iken 10 ekleme). let a:u8=256; derlenmez. let a:u8=1; a=2; değişmezlik hatasıdır. PIC'in 8 bit ALU'su için geniş sayılar yazılımda çoklu bayt gerektirir; bu sürüm bunu sağlamaz.

## 04

Bit maskesi: 0b00010000 = 16, RD4'ü seçer. 240 = 0b11110000 üst dört biti seçer. 255=0xFF tüm bitler 1; !1=254. while sayacı wrapping_sub(1) ile azaltırken n!=0 koşulu alt taşmayı engeller. Sonsuz loop içinde break yalnızca en iç döngüyü bitirir.

Soru: 0xA5 & 0xF0 kaç? Yanıt 0xA0. 0xA0 | 0x05? 0xA5.

## 05

Fonksiyon dönüşü için son ifadeyi noktalı virgülsüz yaz; explicit return henüz desteklenmez. Parametre W ile taşınır ve statik RAM'e konur. Çerçeveler farklı RAM alanlarına yerleşir. Derleyici çağrı grafiğinde döngü tespit eder. Dallanma sayfaları otomatik genişletilmediği için kod 2K sınırındadır.

Alıştırma: increment(255) değerini test et; beklenen 0.

## 06

Bağlantı tablosu: RD0=19, RD1=20, RD2=21, RD3=22, RD4=27, RD5=28, RD6=29, RD7=30. RC3=18, RC4=23. VDD=11,32; VSS=12,31; MCLR=1; OSC1=13, OSC2=14. 254=11111110b, yalnızca RD0 çıkış. PORT yazarken tüm latch'in değişebileceğini unutma. Fiziksel girişte pull-up/down kullan; açık giriş kararsız olabilir.

## 07

Tuş haritası
1 2 3 A
4 5 6 B
7 8 9 C
* 0 # D

Sütun maskesi 1,2,4,8; satır maskesi 16,32,64,128. Örnek: 5 → ROW2+COL2 → 32|2=34. 0→128|2=130. İlk üç sütun geçerli; A-D reddedilir. Bir sütunu yüksek sürerken başka bir sütunu düşük çıkış yapma: iki tuşla kısa devre oluşabilir. Tarama sırasında diğer sütunları giriş yap.

## 08

İşlem örneği: START → 0x7C → ACK → 0x80 → ACK → 0x01 → ACK → STOP, JHD temizleme komutu. Her bayt MSB önce aktarılır. 7 bit adresi sola kaydır, en düşük bit yazma/okuma yönüdür. Pull-up bağlıyken hatlar boşta HIGH. Bir cihaz LOW'a çekiyorsa HIGH sürme; pini giriş olarak bırak. SCL bekleme timeout'unda hata yönetimi gerekir. Teşhis kodunda RD0 bus stuck, RD1 NACK, RD3 tamamlandı.

## 09

JHD init örneği: command(56), command(8), command(1), command(6), command(12), command(128). Sonra character(82) → R. ASCII 48..57 rakamlar, 42 *, 35 #. PCF8574 kontrol pinleri P0 RS, P1 RW, P2 E, P3 backlight varsayımına göre sürülür; gerçek backpack farklı olabilir. PCF adres aralığı ve A varyantı birbirinden farklıdır. Model özelliklerini kontrol et.

## 10

Durum makinesi: phase=0 ilk sayı, phase=1 ikinci sayı. Rakam: eski değer×10+yeni rakam; iki basamak sayaçla sınırlı. * yalnızca ilk sayı girilmişse geçerli. # yalnızca ikinci sayı girilmişse geçerli. Sonucu hundreds/tens/remainder ile ASCII'ye çevir. Test protokolünü ayrıca 5*7#→12, 12**→INVALID INPUT, 12*345→MAX 2 DIGITS ile genişlet. Sonuçtan sonra ekran ve değişkenlerin sıfırlandığını gözle.

## 11

Sık hata: PIC 8K flash olsa da mevcut compiler 2K sayfaya sınırlı. Bir Rust kütüphanesinin masaüstünde derlenebilmesi PIC hedefinde çalışacağı anlamına gelmez. Bu projede RustPIC intrinsics, C veya std yerine özel backend aracılığıyla çevrilir. Test katmanları: AST/encoder birim testleri → HEX yürütme modeli → Proteus → fiziksel PIC. Kararlı bir sürüm için tüm katmanlarda doğrulama gerekir.
