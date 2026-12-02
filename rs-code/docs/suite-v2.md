# RS Code 2.0.0-rc.1 / Tunix Embedded Suite

## Testable functionality
- Native compiler: nine classic mid-range profiles, same small binary layout; large builds relocate CALL/GOTO across 2K boundaries with PCLATH and skip-preserving selection. Capacity includes overhead; timing is approximate. Literal module-level u8 constants, continue, all six comparisons. No full Rust, ownership, arrays, broad type system, interrupt compiler or all PIC16 support.
- Debugger: instruction-address breakpoints, bounded run, pause, step, reset, W/PC/STATUS/RAM/stack and instruction trace. Load a successful build. Simulator is instruction-level, supports virtual GPIO inputs and GPIO events. Not a circuit simulator or hardware debugger; no MSSP/LCD/ADC/timer/interrupt behavior. RAM is simplified.
- Programmer: external installed MPLAB IPE IPECMD, PICkit 3/4/5 selections subject to vendor support packs; detect, CLI help, program and verify, verify-only. Only the latest exported build is accepted; compare file contents before dispatch. External power only, user confirms potential erase. Inspect output; process exit code alone not proof. Hardware untested. Never auto-program.
- Marketplace: bundled offline GPIO, timer, I2C/LCD and keypad snippet/example packs, theme selection and existing .rsext manager. No remote registry, signatures, automatic updates, binary plugins or package linker.
- Intelligence: AST function/constant signatures, lexical completion for incomplete files, compiler diagnostics and reviewed fixes. Optional Ollama CLI, external installation required; explicitly send prompt, source only if checked, no automatic edits. Ollama may download a model or use configured remote services. No full semantic type system or LSP.
- Existing .trs schema 1 projects remain compatible.

## Native families
Classic mid-range: nine profiles currently implemented. Baseline 12-bit, enhanced baseline and enhanced mid-range require separate ISA, RAM and config backends. They are shown as unsupported in the device catalog. There is no silent fallback.

## Hardware acceptance
Test page-crossing code in independent Proteus and on silicon, test each target configuration, confirm timings, then validate IPECMD commands and programmer combinations using installed version help. UI acceptance: build blink, debugger load, breakpoint, step, run, reset; install package, confirm completion; optional Ollama ask; programmer detect before any write. Do not use release candidate firmware in production without verification.

References: Microchip MPLAB IPE https://www.microchip.com/en-us/tools-resources/production/mplab-integrated-programming-environment ; IPECMD example https://www.ikalogic.com/kb/at1000-api/pickit5/ ; PIC16 midrange program paging DS39582C.
