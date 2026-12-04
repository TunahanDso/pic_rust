# u8, değişkenler ve aritmetik

u8 aralığı 0–255. let a:u8=12; değişmez, let mut a:u8=12; yeniden atanabilir. wrapping_add/sub taşmayı modulo 256 olarak tanımlar: 255+1→0. + ve - operatörleri mevcut sürümde desteklenmez. İki basamaklı toplama 0–198 aralığına sığar. Alıştırma: sonucu 68 yerine 0 yapan iki değer seç ve taşmayı gözlemle.

<!-- practical-notes -->

Örnek hesap: 250.wrapping_add(10) → 4; 0.wrapping_sub(1) → 255. Taşma kontrolü istiyorsan işlemden önce sınır testi yap (örneğin a >= 246 iken 10 ekleme). let a:u8=256; derlenmez. let a:u8=1; a=2; değişmezlik hatasıdır. PIC'in 8 bit ALU'su için geniş sayılar yazılımda çoklu bayt gerektirir; bu sürüm bunu sağlamaz.
