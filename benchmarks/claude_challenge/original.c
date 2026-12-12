#include <xc.h>
#pragma config FOSC=XT, WDTE=OFF, LVP=OFF

/* ortak katotlu 7 parçalı gösterge tablosu, 0-F */
static const unsigned char SEG[16] = {
    0x3F,0x06,0x5B,0x4F,0x66,0x6D,0x7D,0x07,
    0x7F,0x6F,0x77,0x7C,0x39,0x5E,0x79,0x71
};

static volatile unsigned char seconds;

void __interrupt() isr(void)
{
    static unsigned char ticks;

    if (T0IF) {
        T0IF = 0;
        if (++ticks == 15) {        /* 15 x 65,536 ms = 0,98 sn */
            ticks = 0;
            seconds++;
            RC0 ^= 1;               /* kalp atışı LED'i */
        }
    }
}

void main(void)
{
    ANSEL = 0;
    ANSELH = 0;
    PORTB = PORTC = PORTD = 0;
    TRISB = 0x80;                   /* RB0-RB6: onlar hanesi */
    TRISD = 0x80;                   /* RD0-RD6: birler hanesi */
    TRISC0 = 0;                     /* RC0: LED */

    /* açılış sayacı: her resette 1 artar, elektrik kesilse de kalır */
    seconds = eeprom_read(0) + 1;
    eeprom_write(0, seconds);

    OPTION_REG = 0x07;              /* Timer0, 1:256 */
    TMR0 = 0;
    INTCON = 0xA0;                  /* GIE + T0IE */

    for (;;) {
        unsigned char s = seconds;
        PORTD = SEG[s & 0x0F];
        PORTB = SEG[s >> 4];
    }
}
