# Başlangıç ve çalışma alanı

RS Code, Tunix'in RustPIC için masaüstü geliştirme ortamıdır. Rust kaynaklarını doğrudan PIC16 komutlarına ve Intel HEX'e dönüştürür. Açılış ekranından yeni proje veya kaynak aç; üst çubukta hedefi, solda dosyaları, ortada editörü, altta derleme çıktısını gör. Türkçe/English ve tema ayarları kalıcıdır. Bu sürüm tam rustc veya genel Rust IDE'si değildir.

<!-- practical-notes -->

İlk oturum
1. Yeni proje ile GPIO Blink şablonunu seç.
2. F5 ile derle; konsol BAŞARILI demeli.
3. Projenin build klasöründe HEX oluşur.
4. Proteus'ta program dosyası olarak seç. 19 numaralı RD0 pininin yaklaşık 500 ms aralıklarla değişmesini gözle.

Kavramlar: kaynak = düzenlediğin .rs, manifest = .trs, artifact = üretilmiş HEX. IDE Windows üzerinde çalışır; PIC'e Windows programı değil HEX yüklenir.
