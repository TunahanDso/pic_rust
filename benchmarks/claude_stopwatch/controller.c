/*
 * PIC16F887 @ 4 MHz XT  -  Kronometre + kalıcı kayıt + UART komutları
 *
 * Donanım:
 *   RD0-RD7 : segmentler a-g,dp (ortak katot)   RA0-RA3 : hane seçimi (aktif 1)
 *   RB0     : başlat/durdur (GND'ye)            RB1     : sıfırla (GND'ye)
 *   RC0     : "çalışıyor" LED'i                 RC6/RC7 : UART 9600 8N1
 *
 * UART komutları: 's' başlat/durdur, 'r' sıfırla, 'b' en iyi süre
 */
#include <xc.h>

#pragma config FOSC=XT, WDTE=OFF, PWRTE=ON, MCLRE=ON, CP=OFF, CPD=OFF
#pragma config BOREN=ON, IESO=OFF, FCMEN=OFF, LVP=OFF, BOR4V=BOR40V, WRT=OFF

#define CMD_TOG 1
#define CMD_RST 2

static const unsigned char SEG[10] = {
    0x3F,0x06,0x5B,0x4F,0x66,0x6D,0x7D,0x07,0x7F,0x6F
};

/* --- ISR'nin sahibi olduğu durum --- */
static volatile unsigned char bcd[4];      /* SS.cc  -> bcd[0]bcd[1].bcd[2]bcd[3] */
static volatile unsigned char running;
static volatile unsigned char cmd;         /* ana döngü -> ISR komut kutusu */
static volatile unsigned char done;        /* ISR -> ana döngü: tur bitti */
static volatile unsigned char lap_hi, lap_lo;  /* paketlenmiş BCD anlık görüntü */
static volatile unsigned char rx_buf[8];
static volatile unsigned char rx_head;

static unsigned char idx, sel = 1, t10, h0, h1;

/* --- ana döngünün durumu --- */
static unsigned char rx_tail, next_seq;
static unsigned int  best = 0xFFFF;

/* 1 ms'de bir hane göster: sıfır bölme, sıfır değişken kaydırma */
static void show(void)
{
    unsigned char p = SEG[bcd[idx]];
    if (idx == 1) p |= 0x80;               /* saniye hanesinden sonra nokta */
    PORTA = 0;                             /* hayalet görüntüyü önle */
    PORTD = p;
    PORTA = sel;
    sel <<= 1;
    if (++idx == 4) { idx = 0; sel = 1; }
}

/* BCD artırma: zaman hiçbir zaman ikili sayıya çevrilmez */
static void bcd_inc(void)
{
    if (++bcd[3] < 10)
        return;
    bcd[3] = 0;
    if (++bcd[2] < 10)
        return;
    bcd[2] = 0;
    if (++bcd[1] < 10)
        return;
    bcd[1] = 0;
    if (++bcd[0] < 10)
        return;
    bcd[0] = 0;
}

/* 10 ms'de bir: tuş süzgeci + komutlar + zaman ilerletme */
static void tick10(void)
{
    unsigned char c = cmd;
    cmd = 0;

    h0 = (unsigned char)((h0 << 1) | (RB0 ? 0u : 1u));
    h1 = (unsigned char)((h1 << 1) | (RB1 ? 0u : 1u));
    if (h0 == 0x07) c = CMD_TOG;           /* temiz basış kenarı, 30 ms süzülmüş */
    if (h1 == 0x07) c = CMD_RST;

    if (c == CMD_TOG) {
        if (running) {
            running = 0;
            lap_hi = (unsigned char)((bcd[0] << 4) | bcd[1]);
            lap_lo = (unsigned char)((bcd[2] << 4) | bcd[3]);
            done = 1;
        } else {
            running = 1;
        }
        RC0 = running;
    } else if (c == CMD_RST && !running) {
        bcd[0] = bcd[1] = bcd[2] = bcd[3] = 0;
    }
    if (running) bcd_inc();
}

void __interrupt() isr(void)
{
    if (TMR2IF) {                          /* 1 kHz, tam zaman tabanı */
        TMR2IF = 0;
        show();
        if (++t10 == 10) { t10 = 0; tick10(); }
    }
    if (RCIF) {                            /* UART alıcı */
        if (OERR) {
            CREN = 0; CREN = 1;            /* taşma: alıcıyı yeniden başlat */
        } else {
            unsigned char n = (unsigned char)((rx_head + 1) & 7);
            unsigned char b = RCREG;       /* okumak RCIF'i temizler */
            if (n != rx_tail) { rx_buf[rx_head] = b; rx_head = n; }
        }
    }
}

static void put(unsigned char c) { while (!TXIF) ; TXREG = c; }

static void put_time(unsigned char tag, unsigned char hi, unsigned char lo)
{
    put(tag); put(' ');
    put((unsigned char)('0' + (hi >> 4)));  put((unsigned char)('0' + (hi & 15)));
    put('.');
    put((unsigned char)('0' + (lo >> 4)));  put((unsigned char)('0' + (lo & 15)));
    put('\r'); put('\n');
}

/*
 * EEPROM halka kaydı: 8 yuva x 4 bayt {seq, hi, lo, sağlama}.
 * Yuva = seq & 7 (aşınma dağıtımı). Sağlama EN SON yazılır: yazma sırasında
 * elektrik kesilirse yarım yuva geçersiz sayılır, eski kayıtlar korunur.
 */
static void log_load(void)
{
    unsigned char s, a, sq, h, l, seq = 0, have = 0;
    unsigned int v;

    for (s = 0; s < 8; s++) {
        a  = (unsigned char)(s << 2);
        sq = eeprom_read(a);
        h  = eeprom_read(a + 1);
        l  = eeprom_read(a + 2);
        if (eeprom_read(a + 3) != (unsigned char)(sq ^ h ^ l ^ 0xA5)) continue;
        v = ((unsigned int)h << 8) | l;
        if (v < best) best = v;
        if (!have || (signed char)(sq - seq) > 0) { seq = sq; have = 1; }
    }
    next_seq = have ? (unsigned char)(seq + 1) : 0;
}

static void log_write(unsigned char h, unsigned char l)
{
    unsigned char a = (unsigned char)((next_seq & 7) << 2);
    eeprom_write(a,     next_seq);
    eeprom_write(a + 1, h);
    eeprom_write(a + 2, l);
    eeprom_write(a + 3, (unsigned char)(next_seq ^ h ^ l ^ 0xA5));
    next_seq++;
}

void main(void)
{
    ANSEL = 0;  ANSELH = 0;
    PORTA = PORTC = PORTD = 0;
    TRISA = 0xF0;  TRISD = 0x00;
    TRISB = 0xFF;  WPUB = 0x03;  OPTION_REG = 0x08;   /* RB0/RB1 zayıf pull-up */
    TRISC = 0xC0;                                     /* RC0 çıkış, RC6/7 UART */

    SPBRG = 25;  BAUDCTL = 0;                         /* 9615 baud, %0,16 hata */
    TXSTA = 0x24;  RCSTA = 0x90;                      /* TXEN+BRGH, SPEN+CREN */

    log_load();

    PR2 = 249;  T2CON = 0x05;                         /* 1 MHz / 4 / 250 = 1 kHz */
    PIR1 = 0;   PIE1 = 0x22;                          /* TMR2IE + RCIE */
    INTCON = 0xC0;                                    /* GIE + PEIE */

    for (;;) {
        if (done) {
            unsigned char h, l;
            unsigned int v;
            GIE = 0;  h = lap_hi;  l = lap_lo;  done = 0;  GIE = 1;
            put_time('T', h, l);
            v = ((unsigned int)h << 8) | l;
            if (v < best) best = v;
            log_write(h, l);                          /* ISR, yazma sırasında çalışır */
        }
        if (rx_head != rx_tail) {
            unsigned char c = rx_buf[rx_tail];
            rx_tail = (unsigned char)((rx_tail + 1) & 7);
            if (c == 's') cmd = CMD_TOG;
            else if (c == 'r') cmd = CMD_RST;
            else if (c == 'b' && best != 0xFFFF)
                put_time('B', (unsigned char)(best >> 8), (unsigned char)best);
        }
    }
}
