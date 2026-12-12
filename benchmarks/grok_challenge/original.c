/*
 * PIC16F887 — RustPIC subset'inin dışına çıkan örnek
 *
 * Neden derlenemez / yazılamaz:
 * 1. Gerçek runtime recursion (çağrı yığını büyür)
 * 2. Function pointer tablosu + dolaylı çağrı
 * 3. Birden fazla interrupt kaynağı (TMR0 + RX)
 * 4. ISR içinden non-leaf iş / paylaşılan ring buffer
 * 5. signed int + float
 * 6. self-modifying tarzı pointer arithmetic / linked walk
 * 7. union + bitfield yoğun paketleme
 */

#include <xc.h>
#include <stdint.h>
#include <stdbool.h>

#pragma config FOSC = HS
#pragma config WDTE = OFF
#pragma config LVP = OFF

/* --- 1) Function pointer tabanlı dispatch (RustPIC'te yok) --- */
typedef void (*handler_fn)(uint8_t);

static void on_idle(uint8_t v);
static void on_active(uint8_t v);
static void on_fault(uint8_t v);

static handler_fn const dispatch[3] = {
    on_idle,
    on_active,
    on_fault
};

/* --- 2) Gerçek recursion (static frame + depth guard ile çözülmez) --- */
static int16_t ackermann(int16_t m, int16_t n)
{
    if (m == 0) {
        return (int16_t)(n + 1);
    }
    if (n == 0) {
        return ackermann((int16_t)(m - 1), 1);
    }
    return ackermann((int16_t)(m - 1), ackermann(m, (int16_t)(n - 1)));
}

/* --- 3) Linked-style pointer walk + union/bitfield --- */
typedef union {
    uint16_t raw;
    struct {
        unsigned code : 4;
        unsigned pri  : 2;
        unsigned flag : 1;
        unsigned      : 9;
    } bits;
} event_t;

typedef struct node {
    event_t ev;
    struct node *next;   /* genel pointer, referans ABI değil */
} node_t;

static node_t pool[8];
static node_t *head;

static void list_push(event_t e)
{
    static uint8_t idx = 0;
    node_t *n = &pool[idx++ & 7];
    n->ev = e;
    n->next = head;
    head = n;
}

static uint16_t list_checksum(void)
{
    uint16_t sum = 0;
    for (node_t *p = head; p != 0; p = p->next) {
        sum = (uint16_t)(sum + p->ev.raw);
        if (p->ev.bits.flag) {
            sum ^= (uint16_t)(p->ev.bits.code << p->ev.bits.pri);
        }
    }
    return sum;
}

/* --- 4) Float + signed karışımı (subset'te yok) --- */
static float filter_ema(float x, float y, float alpha)
{
    return alpha * x + (1.0f - alpha) * y;
}

/* --- 5) Çok kaynaklı ISR + ring buffer (Timer2 leaf'ten çok öte) --- */
#define RX_CAP 32
static volatile uint8_t rx_ring[RX_CAP];
static volatile uint8_t rx_w, rx_r;
static volatile int16_t t0_ticks;   /* signed, ISR'da */

void __interrupt() isr(void)
{
    if (TMR0IF) {
        TMR0IF = 0;
        t0_ticks++;                 /* signed */
        /* ISR içinden dolaylı çağrı — leaf değil */
        if ((t0_ticks & 0x1F) == 0) {
            dispatch[1]((uint8_t)t0_ticks);
        }
    }

    if (RCIF) {
        uint8_t b = RCREG;
        uint8_t next = (uint8_t)((rx_w + 1) & (RX_CAP - 1));
        if (next != rx_r) {
            rx_ring[rx_w] = b;
            rx_w = next;
        }
        if (OERR) {
            CREN = 0;
            CREN = 1;
        }
    }
}

static void on_idle(uint8_t v)   { PORTD = v; }
static void on_active(uint8_t v) { PORTC = v; }
static void on_fault(uint8_t v)  { PORTB = v; }

void main(void)
{
    /* klasik setup kısaltıldı */
    ANSEL = 0;
    ANSELH = 0;
    TRISD = 0;
    TRISC = 0;
    TRISB = 0;

    /* Timer0 + UART RX interrupt birlikte */
    OPTION_REG = 0xD2;
    TMR0 = 0;
    INTCON = 0xA0;          /* GIE + T0IE */
    PIE1 = 0x20;            /* RCIE */
    RCSTA = 0x90;
    TXSTA = 0x20;
    SPBRG = 25;

    head = 0;
    float acc = 0.0f;
    int16_t a = ackermann(2, 2);   /* recursion */

    for (;;) {
        event_t e;
        e.raw = (uint16_t)(t0_ticks ^ (int16_t)rx_w);
        e.bits.flag = (rx_w != rx_r) ? 1u : 0u;
        list_push(e);

        while (rx_r != rx_w) {
            uint8_t b = rx_ring[rx_r];
            rx_r = (uint8_t)((rx_r + 1) & (RX_CAP - 1));
            acc = filter_ema((float)b, acc, 0.15f);
            dispatch[b % 3](b);     /* function pointer */
        }

        PORTA = (uint8_t)(list_checksum() ^ (uint16_t)a ^ (uint16_t)acc);
    }
}
