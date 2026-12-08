# TRS support and evidence matrix — beta.2.4 candidate

Baseline alpha.27: d8bedc14988efc916cc37100e7c6a9b520c6d3d5. This matrix distinguishes **I** implementation, **C** CI exercised, **S** documented manual simulation, **H** named physical hardware qualification, **U** unsupported, **?** no sufficient evidence. CI success is not H. Alpha.28 and alpha.29 exact commits passed all four CI workflows ([alpha.28](https://github.com/TunahanDso/pic_rust/commit/57ef739970e0f316d5854e80e10c3faa009a88a2), [alpha.29](https://github.com/TunahanDso/pic_rust/commit/f33555fbbd67e5f1db9109f848e91a0edcbd56f1)). Beta.2.2 exact commit passed all four CI workflows; beta.2.3 had three successful workflows and Windows running at inspection. Beta.2.4 candidate validation pending; no H claims.

| Capability | Evidence | Scope / caveat |
|---|---|---|
| Windows x64 desktop | I,C | [baseline Windows](https://github.com/TunahanDso/pic_rust/actions/runs/47655153629); GUI acceptance not established |
| Linux x64 desktop | I,C | [baseline Linux](https://github.com/TunahanDso/pic_rust/actions/runs/47655153625); GUI acceptance not established |
| PIC16F887 native Rust subset | I,C,S | [compiler](../../src/compiler.rs), [verification](../../docs/verification.md); blink/JHD probe reported in Proteus; physical H pending |
| PIC16F882/883/884/886 | I,C | [profiles](../../docs/device-profiles.md); experimental; individual bench evidence absent |
| PIC16F873A/874A/876A/877A | I,C | classic profiles; experimental; F877A physical H pending |
| Other PIC cores / full Rust | U | not a full rustc backend; do not imply compatibility |
| Uno R3 / Nano Classic | I,C | [AVR workflow](../../.github/workflows/arduino-avr.yml); real Rust no_std adapter, upload H pending |
| AVR nightly / rust-src / libc | external | doctor checks file presence only, not toolchain readiness |
| PIC simulator | I,C | restricted digital instruction model, limited F887 Timer2/CCP2 RC1 PWM; no general peripheral/interrupt/electrical model |
| Live expression calls | I | caller-frame scratch spill candidate; new regressions pending, no recursion/reentrancy |
| Interrupt ABI, u16, typed IR, reusable HAL | U | planned compiler core program; see [roadmap](../../docs/compiler-core-roadmap.md) |
| Virtual circuit / instruments | I | basic digital topology and ideal digital measures; no current/analog model |
| Interactive assembly | I | projected reference geometry, not verified PCB dimensions |
| UART monitor | I | physical device compatibility unqualified |
| PICkit/IPECMD | I,C | mocked adapter regressions; supported physical configurations TBD |
| Proteus | I,? | experimental manual/UIA integration, not native co-simulation |
| Product Doctor | I,C | metadata-only candidate scan; local GUI evidence pending |
| Firmware profile evidence | I,C | alpha.29 structural/repeatability CI; no semantic/peripheral or silicon qualification |
| PIC Bench Studio | I | nine profile-specific operator evidence drafts; alpha.31 CI passed; no H |
| ARM/ESP/RP/Unity/Unreal/SPICE | U | roadmap only |

Physical evidence must use the bench template and a real named target. Do not promote to H based on a mock, GUI screenshot or simulator. Do not claim supported commercial workflows until release gates in [TRS-RM-001](../../docs/TRS-MASTER-ROADMAP.md) pass.
