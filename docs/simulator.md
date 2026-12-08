# RS Simulator / Debugger

Classic PIC16 native instructions, W, STATUS, banked RAM, GPIO latch/TRIS/virtual inputs, instruction-cycle counts, return stack, execution trace and address breakpoints. Executes the generated instruction words rather than a Rust-source interpreter. Deterministic bounded batches; stops at unmodeled instructions or invalid image/stack. Not a circuit simulator: A limited PIC16F887 Timer2/CCP2 RC1 PWM model exists and has an Experiment 6 regression; it is not general timer/PWM coverage. ADC, Timer0/Timer1 behavior, UART, MSSP/I2C, interrupts, watchdog, electrical behavior, device-specific mirrored SFRs and hardware debug are not generally modeled. Large programs use PCLATH relocation; small programs keep previous binary layout. Timing of paged programs includes extra selection overhead. Validate on Proteus/silicon separately.

CEP-03A adds explicit PIC16F887 test injection at instruction boundaries, with GIE masking, stack guard, non-nesting, vector/return PC checks and RETFIE state. No automatic flag dispatch, timing or native ISR compiler support. Only isolated golden fixtures reserve context RAM; ordinary builds still trap at vector 4. See [interrupt ABI](interrupt-abi.md).

CEP-03C supersedes the earlier injection-only restriction for the experimental F887 Timer2 path: GIE/PEIE/TMR2IE/TMR2IF trigger at instruction boundaries. No other automatic interrupt sources, entry latency, sleep wake or precise peripheral timing. See interrupt-abi.md.

## CEP-04A: dual PWM subset

F887 RC2 CCP1 single-output mode (CCP1CON mode 12, P1M=0, PSTRCON low five bits=1, TRISC2 output) uses independent CCPR1L/DC1B duty buffering at Timer2 period boundaries, alongside existing RC1 CCP2. PSTRCON reset modeled as 1. Both channels share PR2 and prescaler; postscaler affects interrupt flag only. `ccp1_pwm()` returns period in instruction cycles, high duration in cycles and sampled level. Enhanced steering, shutdown, bridge modes and electrical/sub-instruction edge timing are not modeled; unsupported configurations return None where guarded. Four regression definitions including 64 prescale/postscale combinations; CI pending. No silicon validation.

CEP-04B: `python3 tests/verify_pwm_timing.py firmware/pwm-evidence.json` compares observed Timer2/CCP1/CCP2 values with independent closed-form arithmetic across 48 configurations. Requires existing output directory and Cargo. NOP instruction boundaries only; not an electrical or silicon oracle.

CEP-04B fixture repair: the observation adapter repositions only its test PC to reuse a 256-word NOP window, retaining cycle/peripheral state and the full matrix without oversized firmware. This is not a control-flow or physical timing test.

## CEP-04C1 — beta.2.11 candidate

F887 internal-clock Timer1 advances by executed instruction cycles, with 1/2/4/8 prescaler, 16-bit wrap and sticky PIR1.TMR1IF. Counter writes clear prescaler; instruction effects precede cycle accounting as in existing Timer2 model. External clock and gate modes freeze this limited model; oscillator, exact write timing, automatic Timer1 interrupt dispatch and physical validation excluded. Three regression definitions cover overflow/prescale, reset/unsupported modes and instruction/write behavior. Timer0 is deferred to CEP-04C2. Beta.2.10 repair all four CI green; new CI pending.


## CEP-04C2 — Timer0 (beta.2.12 candidate)

PIC16F887 internal instruction-clock Timer0 only: OPTION_REG reset 0xff, bank 0/2 TMR0 and bank 1/3 OPTION_REG aliases, prescale 2–256 or bypass, sticky T0IF, two cycles inhibited after counter write (plus write cycle in boundary model). OPTION_REG writes reset modeled prescaler phase. External T0CKI, WDT, interrupt dispatch and silicon timing excluded. Four regression definitions; exact candidate CI pending. Beta.2.11 all four CI passed.

## CEP-04D — independent Timer0/Timer1 observation

Run `python3 tests/verify_timer_timing.py firmware/timer-evidence.json` after creating the firmware directory. Hand-encoded setup and bounded NOP streams produce public simulator observations; independent closed-form arithmetic checks each cycle, rollover and sticky overflow flag across nine Timer0 and four Timer1 configurations. Write-cycle semantics reflect the documented boundary model, not silicon timing. CI pending for the integrated beta.2.13 candidate.

## CEP-06A — limited ADC model

Beta.2.17 adds explicit quantized AN0–AN3 inputs, Fosc/8 and Fosc/32 conversion completion, ADIF and result packing on F887 only. The earlier blanket ADC exclusion is superseded only for this scope. No analog electrical behavior, acquisition timing, ADC interrupt dispatch or IDE stimulus controls. See [ADC model](adc-model.md).

## CEP-06B1 — limited UART TX model

Beta.2.20 adds F887 asynchronous 8N1 TX at instruction boundaries only; separate virtual line and completed frame events, no physical serial or PORTC mux. See [UART TX model](uart-tx-model.md). RX, UART HAL, interrupt dispatch and exact silicon timing remain excluded.

## CEP-06B3 — limited UART RX model

Beta.2.22 adds host-scheduled explicit RX frames, two-entry FIFO, RCIF/FERR/OERR and CPU RCREG read side effects on F887 only. Memory inspector reads are non-consuming. See [UART RX model](uart-rx-model.md). No sampled RX waveform, real serial transport, RX HAL or automatic UART interrupts.
