# LCD sürücüleri: JHD ve PCF8574

JHD native I²C: adres 0x7C, komut kontrol baytı 0x80, karakter kontrol baytı 0x40. PCF8574 backpack: register expander üzerinden RS/E/D4–D7 sürülür; iki nibble gerekir. Sürücüler birbirinin yerine kullanılamaz. JHD yazılımsal sürücüyle RUSTPIC yazısı Proteus'ta görüldü. PCF örneği MSSP kullanır ve farklı adresle çalışır. Fiziksel modül mapping/adres ve ACK kontrolünü yap. LCD komut 1 temizle, 128 ilk satır, 192 ikinci satır.

<!-- practical-notes -->

JHD init örneği: command(56), command(8), command(1), command(6), command(12), command(128). Sonra character(82) → R. ASCII 48..57 rakamlar, 42 *, 35 #. PCF8574 kontrol pinleri P0 RS, P1 RW, P2 E, P3 backlight varsayımına göre sürülür; gerçek backpack farklı olabilir. PCF adres aralığı ve A varyantı birbirinden farklıdır. Model özelliklerini kontrol et.
