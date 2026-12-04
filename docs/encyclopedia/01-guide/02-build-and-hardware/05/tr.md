# Proteus ve fiziksel doğrulama

PIC16F887 Program File alanına yeni HEX'i yükle; işlemci frekansını 4 MHz ayarla. Önce blink ile RD0'ı doğrula. LCD için RC3=SCL, RC4=SDA; iki 4.7k pull-up. JHD ve PCF8574 farklı protokollerdir. Proteus Demo lisansı kendi VSM devreni çalıştırmayabilir. Fiziksel PIC'te besleme, GND, MCLR, kristal, 100 nF bypass ve uyumlu programlayıcı gerekir; programlama için RS Programlayıcı’yı aç.

<!-- practical-notes -->

Hata izolasyon sırası
1. Blink çalışmıyorsa PIC program dosyası, saat, reset, besleme.
2. Blink çalışıyor LCD boşsa adres ve protokol, pull-up ve SDA/SCL.
3. LCD yazıyor ama keypad yoksa RD0–3/RD4–7 sıralaması ve dirençler.
4. Butonları 20 ms'den uzun bas ve bırak; giriş bırakılınca işlenir.
5. Donanım çalışsa bile hata/sınır testlerini tamamla. Simülasyon, gerçek devreyi tüm elektriksel etkileriyle temsil etmez.
