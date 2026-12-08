# CEP-06B5 — Virtual UART Terminal Studio

Open RS Simulator Studio, load a native PIC16F887 build, choose UART. Other devices do not expose the tab. This is NOT a physical serial terminal: no COM/TTY, file, network or programmer I/O. Use the firmware's UART configuration and run/step to advance virtual CPU time. RustPIC compiler unchanged at 0.2.0-beta.19.

## RX
Select HEX (one or two hex digits, optional 0x prefix) or ASCII (exactly one printable ASCII byte). Use HEX for arbitrary binary, including 00, CR=0D and LF=0A. Optional FERR marks a deliberately corrupted frame. Press Schedule RX frame once. This schedules a model frame at the current cycle, not instantaneous delivery; the processor must run or step for ten bit periods. Receiver disabled, unsupported mode, halted CPU, pending frame or OERR blocks injection. Full FIFO alone is allowed so overrun can be demonstrated. Do not silently drain FIFO or toggle CREN from the inspector; firmware handles errors. The head display and register reads are non-consuming. RX accepted/overrun-lost/rejected/aborted/empty-read counters are model diagnostics, not physical counters.

## TX
View nominal TX/RX baud, TX line level, TXIF/TRMT/RCIF/FERR/OERR and retained completed TX frames. Partial or aborted frames are not displayed as completed. The most recent 128 bytes appear as escaped ASCII; nonprintables use backslash-x followed by two hex digits and literal backslash is doubled. Newest 64 timestamped rows show byte and frame start/end/bit cycles. Copy HEX and copy escaped ASCII include all retained frames (maximum 1024). History eviction and aborted/rejected counts are visible. No automatic clipboard writes. Reset/new loaded image or invalidation clears the terminal session; CPU reset clears simulator history and pending RX. No queue or file export in this stage.

## Reproducible virtual lab
Build examples/hal_uart_echo/main.rs. Load, run until RX ready, inject HEX 41, run until completed TX shows 41. Inject 00 to distinguish zero from absent data. Select FERR and inject 42; firmware discards it and sets PORTD marker 64. To test OERR, use firmware that enables RX without draining FIFO, schedule three frames one at a time and advance after each; the third completed frame is lost. Firmware must recover. No physical timing or delivery acknowledgement.

Three IDE logic regressions exercise parser and escaped binary display, successful zero echo and FERR discard, reset, busy/disabled gating, full FIFO overrun, non-consuming peek. These are headless tests, not manual GUI acceptance. CI pending at introduction.

TR: Terminal yalnız sanal PIC16F887 ile çalışır. Bir bayt HEX veya yazdırılabilir ASCII, isteğe bağlı FERR. Zamanlama teslim onayı değildir; CPU çevrimleri ilerlemelidir. RX hat kurtarması firmware'e aittir. TX geçmişi tamamlanan çerçeveleri gösterir; fiziksel seri port bağlantısı yoktur.
