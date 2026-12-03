# Uçtan uca hesap makinesi

Deney protokolü: a*b#; * toplama, # çalıştırma. En fazla iki basamak; 99+99=198. Durum makinesi ilk sayı, ikinci sayı, hata ve sonuç aşamalarını yönetir. Tuş bırakıldıktan sonra karakter yazılır. Hata yaklaşık 1 s, sonuç 3 s gösterilir. JHD örneğinde yazılımsal I²C kullanılır. Test: 12*56#→68; 99*99#→198; 0*0#→0; 123→MAX 2 DIGITS; *→INVALID INPUT. Entegre hesap makinesi ve fiziksel devre doğrulaması ayrıca yapılmalı.

<!-- practical-notes -->

Durum makinesi: phase=0 ilk sayı, phase=1 ikinci sayı. Rakam: eski değer×10+yeni rakam; iki basamak sayaçla sınırlı. * yalnızca ilk sayı girilmişse geçerli. # yalnızca ikinci sayı girilmişse geçerli. Sonucu hundreds/tens/remainder ile ASCII'ye çevir. Test protokolünü ayrıca 5*7#→12, 12**→INVALID INPUT, 12*345→MAX 2 DIGITS ile genişlet. Sonuçtan sonra ekran ve değişkenlerin sıfırlandığını gözle.
