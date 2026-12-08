# TRS Architecture Stabilization Program — ASP-001

Baseline beta.2.24, 71feb444727077969f1dbed84dc9faf96c4cb62e. External review used directory/file metadata, not source bodies. Source inspection confirmed dense desktop coordination and oversized methods. The four short handbook entrypoints are deliberate canonical links, not missing books. File size is a maintenance signal, not direct proof of a bug, compile-time cost or quality.

## Verified baseline
- 245 tracked files, 1,217,996 bytes (not ZIP size; directories excluded).
- Desktop Rust source: 571,392 bytes; compiler/simulator src: 118,332 bytes; test sources: 82,789 bytes.
- main.rs: 150384 bytes; programmer.rs: 65,486; compiler.rs: 42,489; hardware.rs: 37,550.
- Canonical TR/EN guides: docs/encyclopedia/04-reference/01-original-handbooks/01 and /02. Existing short entrypoints retained for compatibility; verify navigation and technical currency separately.

## ASP-01 — first mechanical extraction
main.rs 150384 → 32974 bytes, 78.1% reduction in this file, not total code reduction. New modules:

| Module | Bytes | Responsibility |
|---|---:|---|
| workspace_ui.rs | 24633 | Editor workspace, menu, explorer, console and central rendering. |
| dialogs_ui.rs | 18962 | Document/project dialogs, learning view and command palette. |
| tools_ui.rs | 10208 | Editor tooling windows and hardware editor integration. |
| suite_ui.rs | 45417 | Simulator, programmer and optional integrations; preserve frame ordering and early returns. |
| settings_ui.rs | 15381 | Settings center, AVR requests, tool polling and AVR windows. |
| app_runtime.rs | 3984 | eframe lifecycle and ordered event dispatch |

All moved method bodies are byte-identical after reversing visibility change; eframe App impl unchanged. Existing shared state and coordination methods remain in main.rs, with parent imports reused. Not dependency inversion or a completed architecture migration. suite_ui still large and needs further extraction. Existing tests remain; CI pending. Manual GUI and hardware regression checks not performed.

## 5.x scope lock
Current master roadmap remains long-term vision, not an obligation to implement every feature before stable release. 5.x prioritizes native PIC16 subset correctness, bounded peripheral/HAL behavior, build/editor reliability, source-level diagnostics/debugging, program/verify safety, current guided labs, reproducible packages, bilingual guides, independent evidence and actual pilot/bench acceptance. Existing AVR, Proteus, virtual circuit/assembly and instrument features remain documented experimental options and should not regress. No new MCU families, full analog solver, advanced 3D engines, digital twin/world integration, commercial plugin marketplace or broad unrelated features before core/release gates. Critical fixes may proceed. Scope decisions are revisable, not permanent removal.

## Ordered refactor phases
| Phase | Work | Acceptance |
|---|---|---|
| ASP-01 | Extract UI responsibilities and lifecycle | Exact moved bodies, existing CI, manual workflow checklist |
| ASP-02 | Split suite_ui simulator, programmer, optional integrations; separate session state | Preserve ordering, early return semantics, reset/build invalidation, breakpoints, no hidden hardware action |
| ASP-03 | programmer.rs transport, transcript parser, capability/voltage policy and job state; hardware.rs schema/validation/editor | Existing mock and negative tests, no weakening voltage/identity/erase/write interlocks, physical bench separately |
| ASP-04 | compiler.rs frontend/semantic checks, call graph, lowering and relocation seams | Existing HEX/diagnostic and independent oracle corpus; compare deterministic outputs. syn already supplies lexer/parser; do not reimplement unnecessarily |
| ASP-05 | Typed HIR/MIR (CEP-07), types/allocator/optimizations (CEP-08/09) | Typed spans and explicit wrapping/volatile semantics, golden and differential tests; no unsupported feature claims |
| ASP-06 | Documentation navigation, style and release governance | Canonical links, current supported examples, headless/manual GUI and bench/pilot gates |

Prefer small commits and one responsibility boundary at a time. Keep existing state schema and behavior in mechanical passes; separate semantic changes. Track file bytes and responsibility count as indicators, not hard quality guarantees. Do not mechanically split a coherent module merely to meet an arbitrary line count. Preserve explicit hardware confirmation and no automatic writes. Main promotion requires exact CI status review; candidate/stable and physical qualification remain distinct.

TR: Büyük dosya eleştirisi doğrulandı. İlk ayrım davranış değiştirmeyen taşıma; main.rs küçülür, toplam kodun azaldığı iddia edilmez. UI state ve suite/programlayıcı ayrıştırması, tipli IR ile birlikte kontrollü aşamalarda ilerler. 5.x PIC16 çekirdek ve gerçek kabul kapıları; mevcut deneysel araçlar korunur, genişleme sonraki faza ertelenir.

## ASP-02A — beta.2.29 candidate

Baseline beta.2.28 at b3e7e429bf8384f33e990078bbd4ec19460b190a; all four CI successful. Preserve concurrent workbench and launcher fixes. Explicit coordinator calls Proteus, programmer polling, assistant polling, simulator, programmer window, extension library, assistant in the prior order. The outer programmer guard becomes a false return to coordinator; the inner egui closure return is unchanged. Moved blocks checked against baseline during extraction; no hardware policy or simulator semantic change intended. State fields/defaults preserved in session_state.rs, parent-only visibility; not yet fully isolated sub-sessions.

| File | Bytes |
|---|---:|
| suite_ui.rs | 543 |
| simulator_ui.rs | 11045 |
| programmer_ui.rs | 29443 |
| optional_ui.rs | 5833 |
| session_state.rs | 3117 |

suite_ui.rs 45396 → 543 (98.8% smaller coordinator); main.rs 35560 → 33285. This is redistribution, not total LOC reduction. Added headless regression for run/pause and invalidation of simulation and program/erase confirmations. Existing tests retained. New CI pending; no manual GUI or physical acceptance. Next ASP-02B: explicit simulation/programmer/optional state boundaries and common invalidation policy, then ASP-03 programmer core seams.

## ASP-02B — beta.2.30 candidate

Baseline beta.2.29 (179a5f6f439e54b5ce3105bfb14f2cf15db89e0e) passed all four CI workflows. Suite now owns separate SimulationSession (17 fields), ProgrammerSession (24 fields) and IntegrationSession (9 fields). All 50 declarations/default values mapped without omission; 306 existing field references in eight source files rewritten to explicit owner paths. Suite::invalidate_build delegates to simulation and programming sessions. Simulation drops stale machine and UART view and stops running; programmer revokes wiring confirmations, runtime observation, prior report, programming and experimental-ID confirmation. Ide still revokes lab erase confirmation, AVR artifact and other build state. Existing active jobs, tool settings, simulation preferences and integration drafts are retained. No new hardware operation or policy change intended.

This is state ownership separation, not complete encapsulation: fields remain accessible within the crate and cross-session orchestration is explicit. Existing GUI/frame tests remain, with an added headless defaults/invalidation regression. No manual GUI or physical validation. New candidate CI pending. Next ASP-03A: programmer transcript/parser and transport seams, preserving public Request/Report contracts and all interlocks; then hardware schema/validation and compiler frontend/lowering separation.
