# ISP ile çip silme

USBasp ve ISP bağlantısıyla çip silme, uygulama ve bootloader alanlarını temizler. EEPROM korunması EESAVE ayarına bağlıdır.

<!-- practical-notes -->

Çip silme sonrası seri yükleme için önce bootloader geri yüklenmelidir. Hedefi ayırmadan önce avrdude sonucunu kontrol et.
