# RustPIC

Experimental Rust-subset compiler targeting PIC16F887. Direct native PIC16 machine instructions and Intel HEX, no C compiler. Not full Rust or a rustc backend.

## Compiler

`cargo test`

`cargo run -- examples/calculator/main.rs calculator.hex`

Examples: blink, arithmetic, keypad_scan, lcd, calculator. Explicit u8 locals, mutability, wrapping arithmetic, conditions, loops, nonrecursive native subroutines, selected SFR intrinsics, XT 4 MHz, paged program memory. Calculator follows the Experiment 4 addition protocol. GPIO blink and JHD software-I2C probe have been observed working in Proteus; full calculator and silicon validation remain separate. See docs/calculator.md, docs/functions.md, docs/language.md. Cargo examples are disabled because these inputs use compiler intrinsics.

## Tunix RS Code desktop IDE (5.0.0-beta.2.30 candidate)

The IDE embeds RustPIC as a Rust library, while the original CLI remains available. Open/new .trs projects, edit source tabs, select the supported PIC target, build and export HEX. Windows-first native UI, no separate web runtime.

`cargo run --release --manifest-path rs-code/Cargo.toml`

See [RS Code documentation](rs-code/README.md), [example project](rs-code/demo/blink_demo/blink_demo.trs), and the RS Code Windows workflow for build artifacts.

Native target profiles: PIC16F882/883/884/886/887 and PIC16F873A/874A/876A/877A (experimental except observed F887 probe). See docs/device-profiles.md. Other PIC16 architectures are not supported yet.

See [v2 suite](rs-code/docs/suite-v2.md) for current features and limitations.

RS Code includes an experimental AVR Cargo adapter for Uno R3 and classic Nano; see rs-code/docs/workspace-v3.md.

## TRS product and engineering roadmap

[TRS Master Roadmap — TRS-RM-001](docs/TRS-MASTER-ROADMAP.md) defines the current alpha.27 baseline, commercial acceptance gates, architecture diagrams, and 67 proposed updates through Foundation, Lab, Professional IDE, Twin, Worlds (Unity/Unreal/Godot), Studio and Frontier. The first implementation package is **5.0.0-alpha.28 — Baseline & Product Doctor**. Roadmap items are not implemented functionality; supported features and actual hardware verification remain explicitly distinguished.

### Current development preview

Beta.2.30 retains Beta.2.28 viewport-aware windows and a draggable output panel. The workspace opens on recent projects and gives Build, Simulate, Circuit and Program device permanent toolbar commands. RustPIC build diagnostics link to their source files. It is a uniquely versioned development candidate, not a qualified release. [PIC Bench Studio](rs-code/docs/pic-bench-studio.md) records operator-entered observations and captured HEX digests for all nine native PIC profiles without interacting with devices. [Release archive](rs-code/docs/release-archive.md) keeps both languages and candidate labels. CI and physical acceptance remain separate.

[Guided Lab Pack](docs/guided-labs/README.md): six offline F887 lessons with pin tables, source, in-memory build, self-reported checklist and JSON report. Physical acceptance remains pending.

[Safety & Recovery](rs-code/docs/safety-recovery.md): bounded reads, staged source/manifest/PIC HEX writes, external source-change protection, validated recovery handoff. See limitations; no physical acceptance implied.

[First Run & Accessibility](rs-code/docs/first-run.md) adds an offline starter page, interface text sizing, Ctrl+G navigation and a target-specific register reference. [Compiler hotfix](docs/compiler-diagnostics-hotfix.md) is included. Candidate CI and GUI acceptance remain pending.

[Distribution & Trust](rs-code/docs/distribution-trust.md): preview portable packages, per-file SHA-256 manifest, archive checksum, resolved dependency inventory, launcher EXE checks. No signing or formal release yet.

[Workbench design](rs-code/docs/workbench-design.md): quieter default palette, compact navigation and fewer persistent buttons. Native egui retained; individual tool dialogs still need visual acceptance.

[Customer pilot](docs/customer-pilot.md): local feedback drafts, reviewed JSON export, optional early-user survey and pilot protocol. No telemetry or payment processing.

[Release readiness](docs/release-readiness.md): RC preparation, exact-commit evidence ledger and offline structural checker. No RC or stable publication authorized.

[Offline package audit](rs-code/docs/distribution-trust.md#independent-package-audit): verify a downloaded inner archive against an independently obtained SHA-256, exact commit, version and platform before opening it. No signature or release approval implied.

[Compiler core engineering program](docs/compiler-core-roadmap.md): external review triage, staged compiler/interrupt/peripheral/simulator roadmap and first caller scratch-spill candidate. Full Rust, interrupts and hardware qualification are not claimed.

CEP-02: [independent expression oracle](docs/firmware-evidence.md#cep-02-expression-semantics) executes compiled HEX on a limited Python instruction model, not the Rust simulator. Exact candidate CI pending.

CEP-03A: [experimental F887 interrupt context foundation](docs/interrupt-abi.md) tests leaf context sequences and manual simulator injection. Native RustPIC compiler still rejects ISR syntax; do not flash the context fixture.

CEP-03B: internal F887 foreground/leaf memory budgets and stack reservations; ordinary compiler output remains unchanged. [Interrupt ABI](docs/interrupt-abi.md).

CEP-03C: experimental PIC16F887 Timer2 leaf ISR source compilation, context vectors and limited simulated dispatch. See [native interrupt example](examples/timer2_interrupt/main.rs) and [ABI constraints](docs/interrupt-abi.md#cep-03c-native-timer2-candidate). Candidate only; no silicon validation.

CEP-04D: independent Timer0/Timer1 observation oracle and integration of main's 3D ICSP guide with current programmer. Beta.2.13 candidate, no hardware qualification or signed release.

CEP-05A: [checked F887 polling Timer HAL](docs/timer-hal.md) with native code generation, 11 intrinsics, IDE completion and example. Interrupt-mode mixing and other targets are intentionally rejected. No physical qualification.

CEP-05B: [checked dual PWM HAL](docs/pwm-hal.md) for F887 RC2/RC1, shared Timer2, literal duty bounds, staged output connection and explicit stop. No resource ownership, dynamic duty or physical qualification claimed.

CEP-05C: [whole-port GPIO HAL and static HAL resource conflict checks](docs/gpio-hal.md) for F887 PORTC/PORTD. GPIO byte expressions and PWM/Timer2 exclusivity. Raw register access remains outside this checker.

CEP-06A: [limited F887 ADC instruction-boundary model](docs/adc-model.md), explicit AN0–AN3 10-bit stimuli and GO/ADIF/result packing. ADC HAL and IDE analog input controls are not yet implemented.

CEP-05D: [bounded native F887 ADC HAL](docs/adc-hal.md), explicit success status and guarded result bytes, 32-cycle acquisition delay and 1..255 poll limit. No physical acquisition guarantee or GUI input panel.

CEP-06A2: [ADC Studio and independent observation oracle](docs/adc-studio.md), virtual AN0–AN3 controls in the native simulator and per-boundary ADC checks in CI. No physical measurement claim.

CEP-06B1: [F887 asynchronous UART TX model](docs/uart-tx-model.md), 8N1, four BRG modes, separate TXREG/TSR state and bounded completed-byte history. No RX, UART HAL, serial port I/O or physical timing claim.

CEP-05E/06B2: [bounded UART TX HAL](docs/uart-hal.md), six baud rates, separate buffer admission/flush status and independent waveform audit. F887 only, no RX or hardware qualification.

CEP-06B3: [F887 UART RX FIFO and error model](docs/uart-rx-model.md), explicit timed incoming frames, CPU-only RCREG consumption, RCIF/FERR/OERR and CREN recovery. No RX HAL or GUI terminal yet.

CEP-05F/06B4: [bounded native UART RX HAL](docs/uart-rx-hal.md) with separate mutable byte destination/status, explicit recovery, echo example and independent FIFO observations. No real serial transport or hardware qualification.

CEP-06B5: [UART Terminal Studio](docs/uart-studio.md), virtual one-byte ASCII/HEX RX scheduling, optional FERR, non-consuming FIFO/register inspection and bounded TX history. Desktop-only update; RustPIC 0.2.0-beta.19 unchanged.

Architecture stabilization: [5.x scope and modularization program](docs/architecture-stabilization.md). The desktop UI is split into six responsibility-based modules without changing behavior. New platform expansion is deferred until core and release gates; existing adapters remain available within documented limits.

ASP-02A: simulator, programmer and optional UI modules now use an explicit ordered suite coordinator, with shared session state extracted. No hardware policy or compiler changes intended; see [architecture stabilization](docs/architecture-stabilization.md).

ASP-02B: separate SimulationSession, ProgrammerSession and IntegrationSession ownership, with build invalidation delegated to the first two. All 50 existing field defaults retained; no hardware policy or compiler change intended. See [architecture stabilization](docs/architecture-stabilization.md).
