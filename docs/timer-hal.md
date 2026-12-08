# CEP-05A — PIC16F887 Timer HAL

Experimental compiler intrinsics for polling firmware at XT 4 MHz. These calls expand into native bank-select and PIC16 instructions; no external runtime or libraries. Only PIC16F887, no interrupt-enabled firmware or ISR body. They do not enable interrupt sources, GIE or PEIE. Configure peripherals with interrupts disabled, and own the timer exclusively; raw SFR operations can override configuration, and no global ownership analysis exists. Do not mix with other drivers, live PWM or watchdog-dependent configurations without reviewing register effects.

| Intrinsic | Literal arguments / result |
|---|---|
| hal_timer0_configure(prescale, preload) | 1,2,4,8,16,32,64,128,256; 0..255. 1 bypasses prescaler (assigned to WDT); current config disables WDT. OPTION_REG upper two bits preserved. Internal clock, reload, clear T0IF. |
| hal_timer1_configure(prescale, preload) | 1,2,4,8; 0..65535. Stop, set high/low bytes, clear TMR1IF, start internal clock. |
| hal_timer2_configure(prescale, postscale, pr2) | 1,4,16; 1..16; 0..255. Stop, zero TMR2, set PR2, clear TMR2IF, start. Changes shared PWM time base. |
| hal_timer0_elapsed() / hal_timer1_elapsed() / hal_timer2_elapsed() | u8 0 or 1, sticky flag, no clear on read. |
| hal_timer0_clear() / hal_timer1_clear() / hal_timer2_clear() | Clear only selected flag with BCF. |
| hal_timer1_stop() / hal_timer2_stop() | Clear enable bit; preserve remaining config and pending flag. Timer2 stop also stops PWM time base. |

Timer0 has no stop intrinsic: internal counter runs continuously. Timer0/1 flag signals overflow; Timer2 flag signals postscaled period match. Flags coalesce multiple events, not counts. Polling requires service before subsequent events if each event matters. Polling loops are application-controlled and can block; no timeout API in this stage. Timer1 literal preload can exceed 255; this does NOT implement the u16 variable type. Unsupported arity, dynamic configuration, out-of-range values and target produce compile errors. Raw register APIs remain available. At 4 MHz nominal Timer2 match period is (PR2+1)*prescale*postscale microseconds, not a measured latency. Setup and flag handling consume instruction cycles; timing of simulator is instruction-boundary only. Example: examples/hal_timer_poll/main.rs, unloaded RD0 output toggles on nominal 10 ms events.

Regression scope: exact encoded register plans, 82 accepted configurations, invalid values and modes, real generated firmware polling and flags, expression use, legacy vector. CI pending at introduction. No verified physical timing, ADC/UART/MSSP or commercial qualification.

TR: Timer HAL, register ayrıntılarını derleyicinin içine alır. Sadece F887 ve polling; parametreler literal ve sınırlar denetlenir. Kesme kullanan firmware, diğer aygıtlar ve dinamik ayarlar reddedilir. Timer1 için büyük literal preload, genel u16 desteği değildir. Fiziksel test ayrı yapılmalıdır.

## Shared Timer2 ownership

The dual PWM HAL introduced in beta.2.15 uses both CCP channels and Timer2, with postscale 1. Do not mix timer2 configure/clear/stop with the PWM sequence while active. These are documented exclusive-use preconditions, not a static ownership checker. See [PWM HAL](pwm-hal.md).

Beta.2.16 now rejects mixing Timer2 HAL and dual PWM HAL anywhere in the source. Raw SFR access remains outside this static check. See [GPIO HAL and resource checks](gpio-hal.md).
