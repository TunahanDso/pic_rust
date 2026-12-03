# Matris keypad ve debounce

RD0–RD3 sütun, RD4–RD7 satır; satırlarda ayrı 10k pull-down. Tararken bir sütun high çıkış, kalan sütunlar giriş (yüksek empedans). Önce TRISD=255, PORTD=mask, TRISD=!mask; satır oku. Sonra tüm pinleri giriş yap. Basma ve bırakmayı 20 ms arayla tekrar doğrula. Çoklu tuşlar ghosting yapabilir; tek tuş kullanımına göre tasarlandı. Örnekte tuş taraması var; tam decode ve debounce hesap makinesi şablonunda.

<!-- practical-notes -->

Tuş haritası
1 2 3 A
4 5 6 B
7 8 9 C
* 0 # D

Sütun maskesi 1,2,4,8; satır maskesi 16,32,64,128. Örnek: 5 → ROW2+COL2 → 32|2=34. 0→128|2=130. İlk üç sütun geçerli; A-D reddedilir. Bir sütunu yüksek sürerken başka bir sütunu düşük çıkış yapma: iki tuşla kısa devre oluşabilir. Tarama sırasında diğer sütunları giriş yap.
