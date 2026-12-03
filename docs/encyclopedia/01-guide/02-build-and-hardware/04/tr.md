# Derleme, HEX ve hata ayıklama

F5 proje girişini derler ve yapılandırılmış HEX yoluna yazar. F7 aktif kaynak sekmesini bellekte derler; HEX dışa aktar ile kaydet. Her iki işlem de kaydedilmemiş editör içeriğini kullanır. Başarısız derlemede yeni artifact oluşmaz; daha önce diske yazılmış HEX silinmez, tarihini kontrol et. Konsolda hata metni, süre ve komut sözcüğü sayısı bulunur. v2 klasik profillerde hedefin flash kapasitesine kadar sayfalı kod üretebilir; sayfa seçimi ek komut gerektirir.

<!-- practical-notes -->

Sık karşılaşılan durumlar
• missing fn main(): giriş fonksiyonu yok.
• unsupported u8 expression: desteklenmeyen ifade; dil bölümüne bak.
• assignment to immutable variable: değişkeni let mut yap.
• program exceeds page zero: v1 hata metni; v2 hedef flash kapasitesini kontrol eder.
• bank-zero variable RAM exhausted: yerel değişken sayısını veya fonksiyonları azalt.
• HEX eski görünüyor: derleme başarılı mı, doğru dosya mı kontrol et. HEX önizleme salt okunur; elle değiştirmek checksum'ı bozabilir.
