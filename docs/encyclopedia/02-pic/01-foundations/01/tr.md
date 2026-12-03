# PIC16F887 mimarisi ve RustPIC

PIC16F887: 8 bit veri, 14 bit komut sözcüğü, 8192 sözcük flash, 368 bayt RAM, dört register bankı, sekiz seviyeli donanım çağrı stack'i. 4 MHz Fosc → Fosc/4 = 1 MHz komut çevrimi; dallanmalar daha uzun sürebilir. RustPIC syn ile sınırlı Rust sözdizimini ayrıştırıp native PIC kodu üretir. Tam Rust sahiplik, borrow checker, panic veya standart kütüphane desteği yoktur. Genel Rust programlarını bu derleyici kabul etmez.

<!-- practical-notes -->

Harvard mimarisi: program ve veri bellekleri ayrıdır. W çalışma register'ı, STATUS bayraklar ve bank seçimini, TRIS yönü tutar. CALL dönüş adresini donanım stack'ine koyar; RETURN geri alır. Derleyici reset vektörü 0x0000, kesme vektörü 0x0004 ve configuration word'leri üretir. Kullanılmayan interrupt vektörü döngüye girer; kesme programlama desteklenmez.

Kontrol sorusu: 4 MHz'de 1000 tek çevrimli komut kaç ms sürer? Yanıt: 1 ms (dallanma ek çevrimleri hariç).
