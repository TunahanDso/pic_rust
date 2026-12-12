/*
 * TRS-CH-003 reference — PIC16F887 / XC8 4.00
 * Build example:
 *   xc8-cc -mcpu=PIC16F887 -O2 -o ch003.hex ch003.c
 *
 * Flash/RAM: modest; hardware stack: max ~4 user frames + 1 ISR.
 */

#include <xc.h>
#include <stdint.h>
#include <stdbool.h>

/* Internal OSC 8 MHz, no CLKOUT; protect as you prefer in real boards */
#pragma config FOSC = INTRC_NOCLKOUT
#pragma config WDTE = OFF
#pragma config PWRTE = ON
#pragma config MCLRE = ON
#pragma config CP = OFF
#pragma config CPD = OFF
#pragma config BOREN = ON
#pragma config IESO = OFF
#pragma config FCMEN = OFF
#pragma config LVP = OFF
#pragma config BOR4V = BOR21V

#define _XTAL_FREQ 8000000UL
#define RX_CAP     16u
#define NODE_CAP   8u

/* ---------- function-pointer dispatch (runtime index) ---------- */
typedef void (*handler_fn)(uint8_t);

static void on_idle(uint8_t v);
static void on_active(uint8_t v);
static void on_fault(uint8_t v);

static handler_fn handlers[3] = {
    on_idle,
    on_active,
    on_fault
};

/* ---------- shallow recursion: tree-ish fold, depth bounded ---------- */
/* fib_rec(n) for n<=8 → max depth 8, but we only call n<=6 from main
   and never from ISR. Worst user depth here is 6. */
static uint16_t fib_rec(uint8_t n)
{
    if (n < 2u) {
        return (uint16_t)n;
    }
    return (uint16_t)(fib_rec((uint8_t)(n - 1u)) + fib_rec((uint8_t)(n - 2u)));
}

/* ---------- free-list linked nodes (no cycle on reuse) ---------- */
typedef struct node {
    uint16_t payload;
    struct node *next;
} node_t;

static node_t  nodes[NODE_CAP];
static node_t *free_list;
static node_t *live_list;

static void list_init(void)
{
    uint8_t i;
    live_list = 0;
    free_list = &nodes[0];
    for (i = 0u; i < (uint8_t)(NODE_CAP - 1u); i++) {
        nodes[i].next = &nodes[i + 1u];
        nodes[i].payload = 0u;
    }
    nodes[NODE_CAP - 1u].next = 0;
    nodes[NODE_CAP - 1u].payload = 0u;
}

static bool list_push(uint16_t value)
{
    node_t *n = free_list;
    if (n == 0) {
        return false; /* full — no overwrite, no cycle */
    }
    free_list = n->next;
    n->payload = value;
    n->next = live_list;
    live_list = n;
    return true;
}

static uint16_t list_sum_and_recycle(void)
{
    uint16_t sum = 0u;
    while (live_list != 0) {
        node_t *n = live_list;
        live_list = n->next;
        sum = (uint16_t)(sum + n->payload);
        n->next = free_list;
        free_list = n;
    }
    return sum;
}

/* ---------- float EMA (XC8 soft-float) ---------- */
static float ema_update(float prev, uint8_t sample)
{
    const float a = 0.125f; /* 1/8 */
    return (a * (float)sample) + ((1.0f - a) * prev);
}

/* ---------- IRQ state ---------- */
static volatile uint8_t  rx_ring[RX_CAP];
static volatile uint8_t  rx_w;
static volatile uint8_t  rx_r;
static volatile uint8_t  rx_overrun;
static volatile int16_t  t0_ticks;     /* wraps: -32768..32767 */
static volatile uint8_t  t0_edge;      /* set in ISR, consumed in main */

void __interrupt() isr(void)
{
    if (TMR0IE && TMR0IF) {
        TMR0IF = 0;
        t0_ticks++;
        t0_edge = 1u;
        /* ISR stays leaf: no calls, no float, no list */
    }

    if (RCIE && RCIF) {
        uint8_t b;
        if (OERR) {
            CREN = 0;
            CREN = 1;
            rx_overrun = 1u;
        }
        b = RCREG;
        {
            uint8_t next = (uint8_t)((rx_w + 1u) % RX_CAP);
            if (next != rx_r) {
                rx_ring[rx_w] = b;
                rx_w = next;
            } else {
                rx_overrun = 1u;
            }
        }
    }
}

static void on_idle(uint8_t v)   { PORTD = v; }
static void on_active(uint8_t v) { PORTC = v; }
static void on_fault(uint8_t v)  { PORTB = (uint8_t)(PORTB ^ v); }

static void clock_init(void)
{
    OSCCONbits.IRCF = 0x7; /* 8 MHz internal */
    while (!OSCCONbits.HTS) {
        /* wait stable */
    }
}

static void gpio_init(void)
{
    ANSEL  = 0x00;
    ANSELH = 0x00;
    TRISA  = 0x00;
    TRISB  = 0x00;
    TRISC  = 0x80; /* RC7 = RX input */
    TRISD  = 0x00;
    PORTA  = 0x00;
    PORTB  = 0x00;
    PORTC  = 0x00;
    PORTD  = 0x00;
}

static void timer0_init(void)
{
    OPTION_REGbits.T0CS = 0; /* internal */
    OPTION_REGbits.PSA  = 0;
    OPTION_REGbits.PS   = 0x7; /* 1:256 */
    TMR0 = 0;
    TMR0IF = 0;
    TMR0IE = 1;
}

static void uart_rx_init(void)
{
    /* ~9600 baud @ 8 MHz: SPBRG=12, BRGH=1 → approx 9615 */
    TXSTAbits.BRGH = 1;
    BAUDCTLbits.BRG16 = 0;
    SPBRG = 12;
    RCSTAbits.SPEN = 1;
    RCSTAbits.CREN = 1;
    TXSTAbits.SYNC = 0;
    RCIE = 1;
}

void main(void)
{
    uint16_t seed;
    uint16_t fibv;
    float    acc;
    uint8_t  mode;

    clock_init();
    gpio_init();
    list_init();
    timer0_init();
    uart_rx_init();

    /* PEIE + GIE: peripheral IRQ (UART) + Timer0 */
    PEIE = 1;
    GIE  = 1;

    acc  = 0.0f;
    mode = 0u;
    seed = 1u;

    /* one-time shallow recursion from main only */
    fibv = fib_rec(6u); /* depth-safe on 8-level stack */

    for (;;) {
        /* consume Timer0 edge in foreground */
        if (t0_edge) {
            t0_edge = 0u;
            seed = (uint16_t)(seed + (uint16_t)t0_ticks + fibv);
            (void)list_push(seed);
        }

        /* drain UART RX ring in foreground */
        while (rx_r != rx_w) {
            uint8_t b = rx_ring[rx_r];
            rx_r = (uint8_t)((rx_r + 1u) % RX_CAP);

            acc = ema_update(acc, b);

            /* runtime index — not a constant 1 */
            mode = (uint8_t)((b ^ (uint8_t)t0_ticks) % 3u);
            handlers[mode](b);
        }

        if (rx_overrun) {
            rx_overrun = 0u;
            handlers[2](0xA5u);
        }

        /* periodic recycle so free_list never starves forever */
        if ((uint8_t)t0_ticks == 0u) {
            uint16_t s = list_sum_and_recycle();
            PORTA = (uint8_t)(s ^ (uint16_t)acc ^ fibv);
        }
    }
}
