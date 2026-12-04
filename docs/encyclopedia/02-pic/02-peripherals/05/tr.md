# Fonksiyonlar ve donanım stack'i

Yardımcı fonksiyon 0–3 değişmez u8 parametre alabilir; dönüş yok veya u8 son ifade. CALL/RETURN ve W register kullanılır. Recursive/reentrant fonksiyonlar desteklenmez, en fazla yedi kullanıcı çağrı seviyesi (delay için bir seviye ayrılır). Canlı ikili ifade içinde çağrı yerine önce yerel değişkene al. Alıştırma: iki farklı girişle increment fonksiyonunu çağır.

<!-- practical-notes -->

Fonksiyon dönüşü için son ifadeyi noktalı virgülsüz yaz; explicit return henüz desteklenmez. Tek parametre W ile taşınır ve statik RAM'e konur. Çerçeveler farklı RAM alanlarına yerleşir. Derleyici çağrı grafiğinde döngü tespit eder. v2 büyük programlarda sayfa seçimi üretir.

Alıştırma: increment(255) değerini test et; beklenen 0.
