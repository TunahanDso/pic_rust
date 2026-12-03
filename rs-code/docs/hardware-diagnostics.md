# RS Hardware Diagnostics — v5.0.0-alpha.2

## Safety boundary
This is a conservative IPECMD orchestration layer, not a new USB/ICSP driver. PICkit 3 requires MPLAB X/IPE v6.20 or an earlier compatible version. Microchip may update programmer firmware on connection. Keep other IDE/IPE instances closed, use a single externally regulated 5 V supply, common ground, and verify wiring before access. 4.75–5.25 V is the lab policy, not the full datasheet operating range. Software does not measure VDD independently. The operator must enter a multimeter reading.

## Workflow
1. Choose official ipecmd.exe or Find installations. PK3 is default. Discovery calls installed help then lists USB tools; one matching serial must be unambiguously identified. No target memory write requested.
2. Enter measured voltage and confirm wiring/power. Diagnose reads the physical ID via -I, compares masked device ID with datasheet profile, and refuses ambiguous or wrong IDs.
3. F5 builds a native HEX. The panel checks exact file equality with the current artifact, record lengths/checksums, bounds, word width, EOF and exact expected config words. Only compiler-generated flash/config records are accepted, not arbitrary imported HEX, EEPROM, calibration or ID records.
4. Confirm program (may erase existing firmware/data). Every operation repeats preflight; exact programmer serial is bound with -TS, no target-power option is passed, and a private copy of the fresh firmware is used. Program then runs a separate verify. Positive output markers plus successful exit are required; known errors override positive markers. Unknown/localized output fails closed. The installed help must advertise required flags.
5. Optional -OL requests reset release during verification; leave unchecked with unsafe loads. Verify is not physical behavior validation. Use LED on RD0 (PIC16F887 DIP pin 19 through 330 ohm) and separately record manual observation.
6. Save session report. Erase is separate, destructive, explicitly authorized; no automatic erase or retry. No automatic firmware recovery.

Process timeouts terminate the launched process best-effort; descendant Java/tool state may be uncertain. Do not unplug mid-write; if timeout, inspect tool status, close remaining clients, then safely reconnect. Cross-instance lock is cooperative only, not a lock on MPLAB GUI. If crash leaves stale lock, remove it only after confirming no IPECMD process is active. No automatic recovery.

Output parser is conservative and currently targets English IPECMD text. Actual v6.20 help/discovery/ID/program/verify transcript must be collected and accepted before hardware sign-off. Unknown device ID format blocks writes. Device ID check is not proof of all electrical connections.

## References
- https://www.microchip.com/en-us/tools-resources/develop/MPLAB-X-ide
- https://support.microchip.com/s/article/PICkit3-troubleshooting
- https://www.microchip.com/en-us/tools-resources/production/mplab-integrated-programming-environment
- DS41287D Table 4-1: https://ww1.microchip.com/downloads/en/DeviceDoc/41287D.pdf
- DS39589B device ID table: https://ww1.microchip.com/downloads/en/DeviceDoc/39589b.pdf
- Exact flags must be confirmed using installed IPECMD help; historical command reference https://github.com/darkspr1te/J2534-pic/blob/master/picchip-cmd-line-flash.txt

## Acceptance matrix
Automated: all nine generated HEX profiles; corrupted HEX; missing EOF; mismatched target configuration; USB serial ambiguity; invalid/expected/multiple IDs; explicit verify success and failure precedence; CLI option detection. Hardware: PK3 enumeration, correct device ID, wrong target blocked, measured 5 V, Blink program/verify, runtime LED, calculator LCD compatibility and keypad. No physical pass is claimed by CI.

The workspace and window close are blocked during an active session. Mock transcript tests assert that wrong physical ID, unsafe voltage, missing authorization, incompatible IPE version and ambiguous serial cannot reach a write; successful programming without positive independent verification is not marked complete. A timeout or output-limit uncertainty retains the cooperative lock until manual inspection.

## Physical discovery regression — alpha.3
A real Windows IPECMD v6.20 session returned exit 50 for -? and -T, with `Available Tool List` / `1 PICkit3 S.No : DEFAULT_PK3`. Accept exit 50 ONLY for recognizable discovery output with an unambiguous matching programmer and no failure evidence. A default identity is allowed only when exactly one tool is listed; use model selection instead of treating the default value as a unique serial. Duplicate identical rows are rejected, not deduplicated. For programming, require CLI-advertised -OV (verify physical ID before program), in addition to the independent ID preflight. All write/verify exit-code checks remain strict. Real target ID and flash validation are pending.

## Alpha.4 — power management and voltage fault evidence
External regulated 5 V remains the default. PICkit 3 power is opt-in for an isolated target with a known load <=20 mA (conservative policy below Microchip's 30 mA limit), no other source or LCD/backlight/motor, and confirmed wiring. The adapter requires IPECMD v6.20 and advertised W option; sends -W4.75 (adjustable 4.75–5.00) for target operations only. Voltage suffix usage follows established IPECMD integrations (Flowcode documentation); physical v6.20 confirmation pending. Discovery never powers the target. Read-only diagnosis can start without manual VDD; memory operations require a real measurement of 4.75–5.25 V within 0.25 V of requested setpoint. Probe power may not remain on after CLI exit. Do not claim a setpoint is a measured voltage. No automatic retry, voltage adjustment, supply switching or bypass. A requested/measured mismatch or target power warning takes precedence over connection/verify success. The real GUI transcript from the user (5.000000 requested, 4.625000 measured, comma decimals) is a regression fixture; delta 0.375 V, 7.5%. Offline external log analysis does not access the hardware. Current is not measured by software; this is an operator attestation. For the full calculator, use external supply. Source: https://www.microchip.com/content/dam/mchp/documents/OTH/ProductDocuments/UserGuides/51795B.pdf ; https://flowcode.co.uk/wiki/index.php?title=Supporting_Third_Party_Programming_Tools .

## alpha.6 — structured voltage and failure evidence
Live target-session and pasted external logs share a diagnostic panel that distinguishes explicit measured VDD from requested voltage, lists power, connection and verification failures, and reports unavailable evidence. Explicit measured VDD outside 4.75–5.25 V blocks success even with a positive tool marker. An earlier unsafe measurement cannot be canceled by a later normal value. This is transcript analysis, not independent ADC/current measurement or live telemetry. No automatic voltage adjustment, retry or fault bypass. Regression fixtures include the real 5.000/4.625 V failure, contradictory success, unknown voltage and multiple fault categories.

## alpha.7 — real PIC16F887 identity transcript
Physical IPECMD 6.20 -I completed with exit 0 after PICkit firmware upgrade 01.39.15 to 01.56.09. Output: `Target device PIC16F887 found.` / `Device Revision ID = 2` (twice) / `Operation Succeeded`. No raw ID word was emitted. Accept exact recognized target model, valid consistent revision, explicit operation success, clean exit and no failure evidence in this read-only preflight. Repeated consistent records are allowed. Contradictions, invalid raw IDs, missing evidence, and wrong targets block subsequent operations. Raw ID evidence remains separately checked when supplied; never synthesize a raw measured ID from model and revision. Program still requires -OV, explicit authorization, valid measured supply, and independent verify. `VDD = 4.750000 volts` power-enabled line is setpoint evidence only. No hardware programming acceptance yet.
