#include <xc.h>
#include <stdint.h>

// 4 MHz XT, WDT off vb. (HEX'teki 0x23E1 / 0x3FFF ile eşleşecek şekilde)
#pragma config FOSC = XT, WDTE = OFF, PWRTE = OFF, MCLRE = ON
#pragma config CP = OFF, CPD = OFF, BOREN = OFF, IESO = OFF, FCMEN = OFF, LVP = OFF
#pragma config BOR4V = BOR40V, WRT = OFF

// 1. Flash (Program Belleği) içinde sabit tablo
static const uint8_t DUTY_LUT[8] = {0, 15, 35, 70, 120, 180, 225, 255};

// 2. Kesme ile main arasında paylaşılan değişken
static volatile uint16_t TICK_COUNT = 0;

typedef enum {
    MODE_IDLE = 0,
    MODE_RAMP_UP = 1,
    MODE_HOLD = 2
} ModeTag;

typedef struct {
    ModeTag tag;
    uint8_t val;
} Mode;

typedef struct {
    Mode mode;
    uint16_t last_tick;
} Controller;

static uint8_t controller_step(Controller *self, uint16_t now) {
    if ((uint16_t)(now - self->last_tick) < 10u) {
        if (self->mode.tag == MODE_IDLE) {
            return 0;
        }
        return DUTY_LUT[self->mode.val & 7u];
    }
    self->last_tick = now;

    switch (self->mode.tag) {
        case MODE_IDLE:
            self->mode.tag = MODE_RAMP_UP;
            self->mode.val = 0;
            break;
        case MODE_RAMP_UP:
            if (self->mode.val < 7u) {
                self->mode.val = (uint8_t)(self->mode.val + 1u);
            } else {
                self->mode.tag = MODE_HOLD;
                self->mode.val = 7;
            }
            break;
        case MODE_HOLD:
            if (self->mode.val > 0u) {
                self->mode.val = (uint8_t)(self->mode.val - 1u);
            } else {
                self->mode.tag = MODE_IDLE;
                self->mode.val = 0;
            }
            break;
    }

    if (self->mode.tag == MODE_IDLE) {
        return 0;
    }
    return DUTY_LUT[self->mode.val & 7u];
}

// 3. Kesme Rutini (0x0004 vektörü)
void __interrupt() isr(void) {
    uint8_t intcon = INTCON;
    if ((intcon & 0x04u) != 0u) {
        TICK_COUNT = (uint16_t)(TICK_COUNT + 1u);
        INTCON = (uint8_t)(intcon & (uint8_t)~0x04u);
    }
}

void main(void) {
    TRISB = 0x00;
    PORTB = 0x00;

    Controller ctrl = {
        .mode = { .tag = MODE_IDLE, .val = 0 },
        .last_tick = 0
    };

    for (;;) {
        uint16_t now = TICK_COUNT;
        uint8_t out = controller_step(&ctrl, now);
        PORTB = out;
    }
}
