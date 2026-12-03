# RS Code Kullanım Kılavuzu

## 01 · Başlangıç ve çalışma alanı

RS Code, Tunix'in RustPIC için masaüstü geliştirme ortamıdır. Rust kaynaklarını doğrudan PIC16 komutlarına ve Intel HEX'e dönüştürür. Açılış ekranından yeni proje veya kaynak aç; üst çubukta hedefi, solda dosyaları, ortada editörü, altta derleme çıktısını gör. Türkçe/English ve tema ayarları kalıcıdır. Bu sürüm tam rustc veya genel Rust IDE'si değildir.

## 02 · Yeni proje ve .trs formatı

Proje → Yeni proje seç; isim ve şablon belirle, üst klasörü seç. RS Code proje klasörü, .trs JSON tanımı ve src/main.rs oluşturur. Proje ayarlarından sürüm, giriş dosyası ve HEX yolu düzenlenir. Yollar proje köküne göre göreli olmalı; .. kullanılamaz. Schema 1, IDE ve kullanıcı proje sürümünden bağımsızdır. Proje gezgini birden fazla .rs açabilir; derleyici yalnızca giriş dosyasını işler, modül birleştirme yapmaz.

## 03 · Editör ve dosya işlemleri

Ctrl+N yeni kaynak, Ctrl+O dosya aç, Ctrl+S kaydet. Sekmeler arasında geç; * kaydedilmemiş değişiklik gösterir. Farklı kaydet ile yeni .rs dosyası oluştur. Ctrl+F metin arar ve tüm eşleşmeleri değiştirebilir. Ctrl+Z/Y geri al/ileri al. Dosya gezginini yenile, .rs veya .trs dosyalarını pencereye bırak. Ctrl+Shift+P komut paleti; F11 odak modu. Öğrenme bölümündeki kod örneklerini ayrı bir sekmede açabilirsin.

## 04 · Derleme, HEX ve hata ayıklama

F5 proje girişini derler ve yapılandırılmış HEX yoluna yazar. F7 aktif kaynak sekmesini bellekte derler; HEX dışa aktar ile kaydet. Her iki işlem de kaydedilmemiş editör içeriğini kullanır. Başarısız derlemede yeni artifact oluşmaz; daha önce diske yazılmış HEX silinmez, tarihini kontrol et. Konsolda hata metni, süre ve komut sözcüğü sayısı bulunur. 2048 sözcük sınırı mevcut backend'e aittir; PIC'in fiziksel flash kapasitesi 8192 sözcüktür.

## 05 · Proteus ve fiziksel doğrulama

PIC16F887 Program File alanına yeni HEX'i yükle; işlemci frekansını 4 MHz ayarla. Önce blink ile RD0'ı doğrula. LCD için RC3=SCL, RC4=SDA; iki 4.7k pull-up. JHD ve PCF8574 farklı protokollerdir. Proteus Demo lisansı kendi VSM devreni çalıştırmayabilir. Fiziksel PIC'te besleme, GND, MCLR, kristal, 100 nF bypass ve uyumlu programlayıcı gerekir; IDE henüz donanıma flash atmaz.

## 06 · Sürümler, temalar ve kısayollar

Görünüm menüsü: Tunix, Dark, Light temaları, yazı boyutu, syntax renkleri, HEX görünümü, dil ve odak modu. Ctrl+Shift+P ile komutları ara. Uygulama sürümü, RustPIC sürümü, .trs schema ve proje sürümü farklıdır. Eski .trs v1 dosyaları korunur. Hakkında penceresinden sürümleri incele. IDE ve derleyici hatalarını ayır: bir arayüz hatası firmware hatası değildir.

# Uygulama notları ve alıştırmalar

## 01

İlk oturum
1. Yeni proje ile GPIO Blink şablonunu seç.
2. F5 ile derle; konsol BAŞARILI demeli.
3. Projenin build klasöründe HEX oluşur.
4. Proteus'ta program dosyası olarak seç. 19 numaralı RD0 pininin yaklaşık 500 ms aralıklarla değişmesini gözle.

Kavramlar: kaynak = düzenlediğin .rs, manifest = .trs, artifact = üretilmiş HEX. IDE Windows üzerinde çalışır; PIC'e Windows programı değil HEX yüklenir.

## 02

Örnek proje ağacı
calculator/
  calculator.trs
  src/main.rs
  build/calculator.hex

Manifest anahtarları: schema_version=1, name, version, target=pic16f887, clock_hz=4000000, entry=src/main.rs, output=build/calculator.hex. Versiyon 1.2.3: ana, küçük, yama. Bir kaynak dosyası yanlışlıkla silinirse proje açılamayabilir. Yeni proje mevcut klasörün üzerine yazmaz.

## 03

İpucu: proje oluşturduktan sonra farklı .rs dosyaları düzenleyebilirsin, ancak F5 yalnızca manifest girişini derler. Eğitim kodunu editörde açmak yeni kaydedilmemiş bir sekme oluşturur; açık projeyi değiştirmez. İsim değiştirirken Farklı kaydet kullan. Sekme kapatırken kaydet/at/iptal sorulur. Kaynak kodu UTF-8 olmalıdır.

## 04

Sık karşılaşılan durumlar
• missing fn main(): giriş fonksiyonu yok.
• unsupported u8 expression: desteklenmeyen ifade; dil bölümüne bak.
• assignment to immutable variable: değişkeni let mut yap.
• program exceeds page zero: 2048 sözcük sınırını aştın.
• bank-zero variable RAM exhausted: yerel değişken sayısını veya fonksiyonları azalt.
• HEX eski görünüyor: derleme başarılı mı, doğru dosya mı kontrol et. HEX önizleme salt okunur; elle değiştirmek checksum'ı bozabilir.

## 05

Hata izolasyon sırası
1. Blink çalışmıyorsa PIC program dosyası, saat, reset, besleme.
2. Blink çalışıyor LCD boşsa adres ve protokol, pull-up ve SDA/SCL.
3. LCD yazıyor ama keypad yoksa RD0–3/RD4–7 sıralaması ve dirençler.
4. Butonları 20 ms'den uzun bas ve bırak; giriş bırakılınca işlenir.
5. Donanım çalışsa bile hata/sınır testlerini tamamla. Simülasyon, gerçek devreyi tüm elektriksel etkileriyle temsil etmez.

## 06

Kısayol özeti
Ctrl+N yeni; Ctrl+O aç; Ctrl+S kaydet; Ctrl+F bul/değiştir; Ctrl+Shift+P komut paleti; F5 proje; F7 aktif dosya; F11 odak; Ctrl+Z/Y geri/ileri. Açılış ekranı ve Yardım menüsü eğitim kütüphanesine erişir. Ders kodunu derle butonu yeni sekmeye açıp F7 eşdeğerini çalıştırır; HEX dışa aktar ile dosyaya yazabilirsin.
