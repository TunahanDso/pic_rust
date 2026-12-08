# CEP-05D — F887 bounded native ADC HAL

Experimental PIC16F887, XT 4 MHz, polling non-interrupt firmware only. Three compiler intrinsics, no runtime library. Reserve ADC, RA0..RA3 and comparators exclusively; raw SFR access and physical electrical constraints are not enforced. The selected AN pin is set input/analog; other ANSEL and TRISA bits preserved. Setup disables both comparators, ADC interrupt enable and any previous conversion. VDD/VSS references, right-aligned 10-bit result. 32 NOP acquisition wait (plus setup instructions) is fixed, not a physical source-impedance/settling guarantee.

| Function | Contract |
|---|---|
| hal_adc_sample(channel, clock_div, polls) -> u8 | Literals AN0..3, 8 or 32, 1..255. Configure, acquire, clear ADIF, start GO and poll at most requested iterations. Returns 1 only when GO clear and ADIF set, else 0. On failure disable ADC and clear ADIF. |
| hal_adc_result_low() -> u8 | ADRESL when GO clear and ADIF set; otherwise zero. |
| hal_adc_result_high() -> u8 | ADRESH when GO clear and ADIF set; otherwise zero. In this HAL right alignment only 0..3. |

Zero is also a valid sample byte. **Always check sample status before interpreting results.** Result reads do not clear ADIF; next sample invalidates previous status. Raw register changes can undermine the guards. Do not interpret a zero byte as proof of successful conversion. Poll limit counts loop checks, not microseconds. Each iteration executes PIC instructions; page relocation can add cycles. The code uses one temporary byte allocated in the caller frame, no new call or scratch overwrite. Compiler rejects invalid arguments, other targets and interrupt firmware. Polling can return timeout even with valid input if budget too short. A missing virtual stimulus intentionally stalls the limited model; on real silicon an undriven analog pin may still convert and yield an undefined/noisy code. Timeout is not a disconnected-sensor detector.

See examples/hal_adc_poll/main.rs. The host can call Machine::analog_input(0, Some(1023)); the example displays upper two result bits on RD1:RD0 or 128 on timeout. No GUI analog input panel yet. Six regression definitions: 56 conversion combinations, timeout with stale raw results, retry, short budget, expression scratch, page relocation and invalid arguments/example. Candidate CI pending. No ADC interrupt, generalized u16 or physical qualification.

TR: Ölçüm durumunu önce kontrol et. 1 başarı, 0 süre aşımı/başarısızlık. Alt ve üst baytlar yalnız GO=0 ve ADIF=1 iken okunur; aksi halde sıfır. Sıfır geçerli ölçüm de olabilir. Poll bütçesi mikrosaniye değildir; gerçek girişin bağlantısını doğrulamaz.

Beta.2.19 adds [ADC Studio](adc-studio.md) virtual stimulus controls. The earlier absence of GUI controls applies to beta.2.18 only. Manual GUI and physical acceptance remain pending.
