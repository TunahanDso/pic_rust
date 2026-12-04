# Yeni proje ve .trs formatı

Proje → Yeni proje seç; isim ve şablon belirle, üst klasörü seç. RS Code proje klasörü, .trs JSON tanımı ve src/main.rs oluşturur. Proje ayarlarından sürüm, giriş dosyası ve HEX yolu düzenlenir. Yollar proje köküne göre göreli olmalı; .. kullanılamaz. Schema 1, IDE ve kullanıcı proje sürümünden bağımsızdır. Proje gezgini birden fazla .rs açabilir; derleyici yalnızca giriş dosyasını işler, modül birleştirme yapmaz.

<!-- practical-notes -->

Örnek proje ağacı
calculator/
  calculator.trs
  src/main.rs
  build/calculator.hex

Manifest anahtarları: schema_version=1, name, version, target=pic16f887, clock_hz=4000000, entry=src/main.rs, output=build/calculator.hex. Versiyon 1.2.3: ana, küçük, yama. Bir kaynak dosyası yanlışlıkla silinirse proje açılamayabilir. Yeni proje mevcut klasörün üzerine yazmaz.

> Güncel sürüm notu: Yukarıdaki eski giriş-dosyası sınırı tarihsel bilgidir. TRS manifestosundaki `sources` listesi ile ek kaynaklar da F5 derlemesine katılır. Yeni proje artık build, docs, hardware, README ve .gitignore dosyalarını/klasörlerini de oluşturur.
