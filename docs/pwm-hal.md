# CEP-05B — F887 dual PWM HAL

Experimental native compiler intrinsics at XT 4 MHz, non-interrupt firmware only. RC2 = CCP1 single-output P1A; RC1 = CCP2. Both share Timer2 and PR2, independent ten-bit duty codes. Reserve both pins, Timer2 and both CCP modules exclusively. Raw register calls can break the preconditions; the compiler has no whole-program ownership analysis. Use unloaded outputs for first tests. Input direction does not guarantee a safe external voltage or physical isolation.

| API | Contract |
|---|---|
| hal_pwm_dual_prepare(prescale, pr2, duty1, duty2) | Literals only; 1/4/16, PR2 0..255, each duty 0..min(1023, 4*(PR2+1)). Set RC1/2 inputs, disable CCP/timer, configure duty and single-output steering, disable automatic shutdown/deadband settings, clear flag and start Timer2 with postscale 1. |
| hal_pwm_dual_connect() -> u8 | After prepare, without intervening raw SFR/Timer2 changes or flag clearing: returns 0 if TMR2IF not observed (does not change directions); 1 if flag observed, sets RC1/2 outputs. Does not clear flag. Not a configuration/ownership verifier. |
| hal_pwm_dual_stop() | Set both pins to inputs before disabling CCP1/2 and stopping Timer2. Does not clear pending flag or modify unrelated TRISC bits. |

Nominal frequency at 4 MHz: 1,000,000 / ((PR2+1)*prescale) Hz. Duty ratio = code / (4*(PR2+1)). At PR2=255, code 1024 cannot be encoded; maximum code 1023. No silently saturated values. For the example, prescale 4, PR2 249, duty 250/750 yields nominal 1 kHz, 25% and 75%. Connect may occur partway into a subsequent period; no simultaneous edges or glitch-free output guarantee. Do not clear TMR2IF before connect. Polling loops can block if application violates preconditions. No runtime duty setter or arbitrary pin routing yet.

Test scope: five Rust regression definitions cover compiled example, early/late connection, TRISC preservation, stop, 48 prescale/period/duty combinations, and invalid arguments/target/ISR. Previous independent PWM model oracle remains unchanged; new tests exercise generated firmware in that model, not physical timing. Candidate CI pending.

TR: İlk aşamada RC1/RC2 giriş konumunda hazırlanır. İlk Timer2 periyodu görüldüğünde connect çıkış yönünü açar; stop önce pinleri girişe alır. Fiziksel güvenlik garantisi değildir. Timer2, CCP1/2 ve iki pin başka kodla paylaşılmamalı; derleyici bunu tüm programda denetlemez.

## CEP-05C resource checker

Beta.2.16 rejects mixing dual PWM HAL calls with Timer2 HAL or PORTC GPIO HAL in one source, including different functions, branches and unused helpers. PORTD GPIO HAL can coexist. This supersedes the earlier no-check statement for HAL-to-HAL conflicts only. Raw SFR writes, legacy intrinsics, pin loads, ownership lifetime and safe setup order remain caller responsibilities.
