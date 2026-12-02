# Native target profiles

Nine classic mid-range devices: PIC16F882/883/884/886/887 and PIC16F873A/874A/876A/877A. XT 4 MHz, bank-zero variables and page zero (2048 words), not full flash capacity. Datasheets DS40001291H and DS39582C, register maps and configuration word tables. 28-pin devices use RB0 for gpio_high/low; 40-pin devices use RD0. PORTD/TRISD rejected on 28-pin parts. F87xA uses ADCON1/CMCON digital initialization and single configuration word, unlike F88x. Explicit SFR access is low-level and does not constitute a validated peripheral driver. Only the original F887 blink/JHD probe has observed Proteus validation; other profiles are experimental until hardware/simulator checks. Baseline, enhanced baseline and enhanced mid-range (PIC16F1xxx) require separate backends; not supported. Never silently substitute a target.

CLI: cargo run --release -- examples/blink/main.rs blink.hex --target pic16f877a

References:
https://ww1.microchip.com/downloads/aemDocuments/documents/OTH/ProductDocuments/DataSheets/40001291H.pdf
https://www.microchip.com/content/dam/mchp/documents/MCU08/ProductDocuments/DataSheets/39582C.pdf
