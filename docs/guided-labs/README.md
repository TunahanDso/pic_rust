# TRS Guided Lab Pack — GL01–GL06

Alpha.32 candidate. Start → Guided Lab Pack, Help, Control Center or command palette. Distinct offline workflow; encyclopedia and Bench Studio retained. Six lessons use PIC16F887 40-pin PDIP and XT 4 MHz. Pin tables are educational reference; verify exact datasheet and package before powering.

| ID | Experiment | Source | Evidence scope |
|---|---|---|---|
| GL01 | GPIO blink / GPIO LED | [source](../../examples/blink/main.rs) | Independent limited F887 instruction model; no physical timing qualification. |
| GL02 | Button input / Buton girişi | [source](../../examples/guided_button/main.rs) | Build fixture; electrical bounce and bench behavior unverified. |
| GL03 | Matrix keypad / Matris tuş takımı | [source](../../examples/keypad_scan/main.rs) | Limited scan-model test exists; no full electrical or ghosting model. |
| GL04 | I2C character LCD / I2C karakter LCD | [source](../../examples/lcd/main.rs) | Existing limited LCD model; not full electrical I2C/MSSP simulation. |
| GL05 | Timer2 PWM / Timer2 PWM | [source](../../examples/guided_pwm/main.rs) | Build/register fixture only; waveform not simulator-verified. |
| GL06 | UART transmit / UART gönderim | [source](../../examples/guided_uart/main.rs) | Build fixture only; UART waveform not simulator-verified. |

[Canonical bilingual catalog](catalog.json). Three existing sources and three new sources. Build button compiles reference source in memory; no project change, HEX export, device access or programming. Copy source to experiment in a separate project. Checklist and observations remain independent per lesson in memory; no persistence/import/automatic grading. Copy JSON to save a report. Nominal expectations and self-reported observations are separate from compiler results; hardware_qualified is always false.

TR: Başlangıç → Rehberli deney paketi. Altı çift dilli deney; kod bellekte derlenir. Kontrol listeleri kullanıcı beyanıdır. Fiziksel işlem yapılmaz. JSON raporu kopyala; taslaklar kapanınca kaybolur. PIC Bench Studio fiziksel kanıt için ayrı kullanılır.

Acceptance: root and desktop cargo test, six cards in both languages, compare pin tables against datasheet, compile and copy sources, switch lessons and inspect JSON. Verify no project or device mutation. Two external learners and actual measurements remain pending.
