# Register erişimi ve GPIO

TRISD bit 1=giriş, 0=çıkış. PORTD yazma latch, okuma pin seviyesidir. read_reg/write_reg yalnızca derleyicinin izin verdiği SFR isimleriyle kullanılır (PORTC/D, TRISC/D, SSPBUF, SSPCON, SSPCON2, SSPADD, SSPSTAT, PIR1). Bank seçimi derleyici tarafından üretilir. Örnekte RD0 çıkış, RD4 harici pull-down ile giriş. RD4 high ise RD0 high. Pin sürmeden önce latch'i ayarla.

<!-- practical-notes -->

Bağlantı tablosu: RD0=19, RD1=20, RD2=21, RD3=22, RD4=27, RD5=28, RD6=29, RD7=30. RC3=18, RC4=23. VDD=11,32; VSS=12,31; MCLR=1; OSC1=13, OSC2=14. 254=11111110b, yalnızca RD0 çıkış. PORT yazarken tüm latch'in değişebileceğini unutma. Fiziksel girişte pull-up/down kullan; açık giriş kararsız olabilir.
