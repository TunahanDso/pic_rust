# Bellek sınırları ve güvenlik

Backend klasik profillerde sayfalı flash kullanır; bank 0'da 80 değişken slotu ve ortak RAM'de geçici alan kullanır. Derleyici değişmez atamayı, bazı geçersiz ifadeleri ve recursion'ı reddeder. Rust'ın tam bellek güvenliği garantisi yoktur. Donanım register'larına yazmak elektriksel risk yaratabilir; giriş/çıkış yönü ve pin bağlantısını kontrol et. Sabit boyutlu u8 dizileri ve u8 alanlı yapılar desteklenir. Henüz references, modules, interrupts, genel u16/u32, ownership, debugger yok. Derleyicinin test başarısı donanımın doğru çalışmasını tek başına kanıtlamaz.

<!-- practical-notes -->

Sık hata: v2 hedefin flash kapasitesini kullanabilir; sayfa seçimi overhead'i vardır. Bir Rust kütüphanesinin masaüstünde derlenebilmesi PIC hedefinde çalışacağı anlamına gelmez. Bu projede RustPIC intrinsics, C veya std yerine özel backend aracılığıyla çevrilir. Test katmanları: AST/encoder birim testleri → HEX yürütme modeli → Proteus → fiziksel PIC. Kararlı bir sürüm için tüm katmanlarda doğrulama gerekir.
