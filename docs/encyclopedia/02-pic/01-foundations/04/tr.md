# Koşullar, döngüler ve bit işlemleri

if/else, while, loop, break ve continue desteklenir. Karşılaştırmalar == != < > <= >= desteklenir. & maskeleme, | bit kurma, ^ XOR, ! tüm bitleri tersleme için. Mantıksal &&/|| ve genel bool değişkenleri desteklenmez. Örnekte 3 kez yanıp söner, sonra durur. Alıştırma: sayacı 5 yap.

<!-- practical-notes -->

Bit maskesi: 0b00010000 = 16, RD4'ü seçer. 240 = 0b11110000 üst dört biti seçer. 255=0xFF tüm bitler 1; !1=254. while sayacı wrapping_sub(1) ile azaltırken n!=0 koşulu alt taşmayı engeller. Sonsuz loop içinde break yalnızca en iç döngüyü bitirir.

Soru: 0xA5 & 0xF0 kaç? Yanıt 0xA0. 0xA0 | 0x05? 0xA5.
