# Changelog

## 5.0.0-beta.2.30 [candidate]

- ASP-02B: split shared Suite into SimulationSession (17 fields), ProgrammerSession (24) and IntegrationSession (9); migrated 306 field references across eight existing source files. Existing 50 field defaults retained.
- Central build invalidation delegates stale machine/UART state and authorization revocation to respective sessions. Tool preferences, optional integration drafts and active job ownership remain unchanged; lab erase confirmation still cleared by Ide. No hardware actions added.
- Added headless session defaults/invalidation regression; retained previous suite and viewport tests. Beta.2.29 all four CI green; new candidate pending. RustPIC unchanged; no manual GUI or physical acceptance.

## 5.0.0-beta.2.29 [candidate]

- ASP-02A: split suite UI into native simulator, programmer event/UI and optional integrations; explicit ordered frame coordinator preserves early-return behavior (programmer failure skips later optional windows). suite_ui.rs 45396 → 543 bytes (98.8% reduction of coordinator file). Existing Suite fields/defaults moved into session_state.rs without schema changes.
- Preserved simulator step/reset/load, programmer interlocks, Proteus and assistant ordering; new headless regression for running/paused simulation and invalidation of confirmations. Existing GUI tests retained. No new hardware actions or compiler changes.
- Baseline beta.2.28 at b3e7e42 all four CI green; new candidate pending. Manual GUI and physical acceptance remain open.

## 5.0.0-beta.2.28 [candidate]

- Compact programmer title and frame-level regression tests for eight tool windows and the project creation action at small viewport sizes.

## 5.0.0-beta.2.27 [candidate]

- Viewport-bounded tool windows, scrollable forms and navigation, an adaptive theme picker and a visible output splitter with persistent panel height.

## 5.0.0-beta.2.26 [candidate]

- Project-first start, source-first explorer, labeled build and simulation controls, a direct circuit and programmer entry point, and clickable native compiler diagnostics across project files. The assembly view marks selected terminals and offers a next-unchecked connection action. Reference builds report device-write status.

## 5.0.0-beta.2.25 [candidate]

- ASP-01: behavior-preserving desktop module extraction into workspace_ui, dialogs_ui, tools_ui, suite_ui, settings_ui and app_runtime. main.rs 150384 → 32974 bytes (78.1% smaller); exact moved bodies preserved apart from parent-visible method visibility and module wrappers. No new feature, state schema, hardware authorization or execution-order changes intended.
- Architecture stabilization and 5.x scope lock added to master/core roadmaps. Canonical handbook links verified; existing experimental integrations retained, new platform expansion deferred. RustPIC 0.2.0-beta.19 unchanged.
- Beta.2.24 compiler/AVR/Linux CI succeeded at inspection, Windows running. New candidate CI pending; no manual GUI or hardware acceptance.

## 5.0.0-beta.2.24 [candidate]

- CEP-06B5: F887 UART Terminal Studio in native Simulator Studio. Explicit single-byte HEX/ASCII RX scheduling, optional FERR, receiver-mode/overrun/pending gating, non-consuming FIFO/register view, nominal baud and TX line/status, RX/TX diagnostics. Firmware owns recovery.
- Completed TX history: newest 64 timestamped rows, last 128 escaped bytes preview, copy all retained bytes as escaped ASCII or HEX. Reset/new image/invalidation clears terminal session. No OS serial transport, automatic batch queue or hardware I/O.
- Three IDE logic regressions including binary-safe formatting, echo, error injection, FIFO overrun and reset. RustPIC 0.2.0-beta.19 unchanged. Beta.2.23 main RustPIC/AVR and development Linux CI green at inspection; other desktop runs pending. New candidate pending; no manual GUI or physical acceptance.

## 5.0.0-beta.2.23 [candidate]

- CEP-05F: F887 RX enable, bounded receive into mutable byte variable and explicit CREN recovery. Separate status 0 timeout, 1 success, 2 framing/discard, 3 overrun, 4 invalid mode. No stale destination on failure. Existing TX configuration and static PORTC claims preserved.
- CEP-06B4: independent Python audit of four BRG settings, three incoming frames per case, boundary timing, FIFO, flags, overrun, CPU pop and recovery; CI JSON evidence. Four HAL regression definitions plus observation adapter and echo example.
- RustPIC 0.2.0-beta.19. Beta.2.22 all four CI passed. New candidate pending. No physical qualification, sampled RX or GUI terminal yet.

## 5.0.0-beta.2.22 [candidate]

- CEP-06B3: F887 asynchronous continuous 8-bit receiver, explicit host-scheduled byte/framing status and ten-bit-period boundary completion, two-byte FIFO, RCIF, per-head FERR, sticky OERR and CREN/SPEN recovery. Independent of TXEN; shared baud registers.
- CPU reads of RCREG consume exactly one FIFO entry; debugger memory/peek reads do not consume. Ignore RCREG writes; normalize RX status bits and record diagnostics for rejected frames, lost overrun data, aborted frames and empty CPU reads.
- Five regression definitions: four baud configurations, FIFO/flag/overrun, recovery/reset, host peek, TX independence and generated raw-SFR polling. RustPIC 0.2.0-beta.18. Beta.2.21 all four CI green; exact candidate validation pending. No electrical bit sampling, RX HAL, terminal or hardware qualification.

## 5.0.0-beta.2.21 [candidate]

- CEP-05E: four F887 native polling TX HAL intrinsics, six checked baud rates, dynamic byte argument, bounded 1..255 poll budget, separate buffer admission and flush status, stop. UART claims PORTC and rejects PWM/PORTC GPIO HAL conflicts.
- CEP-06B2: independent Python closed-form audit of eight BRG configurations, two accepted frames, rejected third write, 8N1 waveform, TXIF/TRMT and frame timestamps; 14,240 planned observations and CI JSON.
- Five HAL regression definitions and one observation adapter, example, shared IDE catalog. RustPIC 0.2.0-beta.17. Beta.2.20 compiler/AVR CI passed; desktop CI was running. Candidate tests pending; no RX, electrical routing or physical qualification.

## 5.0.0-beta.2.20 [candidate]

- CEP-06B1: limited F887 asynchronous normal-polarity 8N1 TX model, all four BRGH/BRG16 modes, TXREG queue and shift frame, normalized read-only TXIF/TRMT at instruction boundaries. Separate virtual TX line and bounded 1024 completed-byte history with start/end cycles.
- Model diagnostics for rejected full/unsupported writes, aborted bytes on configuration changes and dropped history. Reset clears state. No hardware flag propagation delay, inter-frame gap, PORTC mux, RX or automatic UART interrupt.
- Six regression definitions including seven baud configurations, waveform/queue/overflow/abort/flags and real compiled polling firmware. RustPIC 0.2.0-beta.16. Beta.2.19 compiler/AVR CI succeeded; desktop CI running at inspection. New candidate tests pending.

## 5.0.0-beta.2.19 [candidate]

- CEP-06A2: native F887 ADC inspector in RS Simulator Studio, four explicit optional input codes, clear all, live GO/ADIF/config/register interpretation and visible stalled/invalid state. No physical I/O; reset/new image clears inputs. Added read-only simulator stimulus accessor.
- Independent Python arithmetic oracle observes raw-opcode fixtures across 128 configurations and 7,552 instruction-boundary samples, including undefined input, both clocks and alignments. CI uploads ADC evidence JSON.
- Two inspector logic regressions and one observation adapter test. RustPIC 0.2.0-beta.15. Beta.2.18 compiler/AVR CI passed at inspection; desktop CI running. New candidate pending; no manual GUI or physical acceptance.

## 5.0.0-beta.2.18 [candidate]

- CEP-05D: native F887 bounded ADC polling HAL, three intrinsics, literal AN0..3/Fosc divisor 8 or 32/poll budget 1..255. Right-aligned result, 32 NOP acquisition wait, explicit 0/1 status, clear GO/ADIF on failure; guarded low/high reads return zero when busy or invalid.
- Compiler uses one temporary bank-zero slot and relocatable polling branches, no new call-stack entry. ADC setup disables comparators and ADIE; caller must own ADC/pins and avoid conflicting raw SFR access.
- Six regression definitions including 56 conversion cases, stale-result timeout/retry, short poll budget, paged branches and scratch, invalid inputs and combined example. Shared IDE signature catalog; no GUI stimulus control yet.
- RustPIC 0.2.0-beta.14. Beta.2.17 four CI green; exact new candidate tests pending. No general u16, physical acquisition guarantee or ADC IRQ.

## 5.0.0-beta.2.17 [candidate]

- CEP-06A: limited F887 ADC model, explicit AN0–AN3 quantized 10-bit stimulus, Fosc/8 and Fosc/32 conversion durations, GO completion, sticky ADIF, left/right result packing. Unsupported configuration or missing stimulus does not complete. Reset clears stimulus and pending conversion.
- Five regression definitions including 112 conversion combinations, boundary timing, missing/invalid inputs, reset, abort/retry and external references. Generated firmware tests use existing raw SFR access.
- RustPIC 0.2.0-beta.13 candidate. Beta.2.16 compiler, AVR and Linux CI passed; Windows still running at inspection. No ADC HAL, IDE input panel, acquisition/electrical fidelity, interrupt dispatch or silicon validation. New CI pending.

## 5.0.0-beta.2.16 [candidate]

- CEP-05C: F887 whole-port GPIO configure/read/write for PORTC/PORTD; literal masks/initial values, sampled byte read, dynamic byte-expression latch write. Configure sets inputs before loading latch and final TRIS; no PORT bit read-modify-write.
- Static HAL-family resource checker rejects dual PWM with Timer2 HAL or PORTC GPIO HAL across all lowered functions, including unused helpers and mutually exclusive branches. Independent PORTD GPIO and Timer0/1 can coexist. Raw SFR and runtime lifetime enforcement excluded.
- Six regression definitions, combined GPIO/PWM example, shared IDE HAL catalog and documentation. RustPIC 0.2.0-beta.12; beta.2.15 compiler and AVR CI passed at inspection, desktop CI running. Candidate tests pending; no physical qualification.

## 5.0.0-beta.2.15 [candidate]

- CEP-05B: checked F887 dual PWM prepare/connect/stop intrinsics; shared internal Timer2, independent 10-bit duty codes, PR2-dependent literal limits, CCP1 RC2 and CCP2 RC1. Outputs disconnected during setup; connect returns 0/1 according to sticky first-period flag; stop disconnects before disabling.
- Shared IDE HAL catalog and example. Five regression definitions including 48 generated firmware/model configurations, first-period gate, pin-direction preservation, stop and invalid calls.
- RustPIC 0.2.0-beta.11. Beta.2.14 all four CI workflows succeeded. New exact candidate validation pending. Exclusive ownership is a caller precondition, not enforced across raw SFR calls. No dynamic duty updates, ISR integration, full-scale 1024 duty code, electrical or silicon qualification.

## 5.0.0-beta.2.14 [candidate]

- CEP-05A: native checked PIC16F887 polling Timer HAL, 11 intrinsics for internal-clock configuration, normalized elapsed flag, flag clear and Timer1/2 stop. Literal prescale/preload/PR2/postscale validation; rejects other targets and ISR-enabled firmware. No change to normal non-HAL lowering.
- Shared HAL signature catalog, target-filtered IDE completion and syntax coloring. Added native polling example and six regression definitions covering exact opcodes, 82 valid configurations, invalid arguments, flag behavior and expression integration.
- RustPIC 0.2.0-beta.10. Beta.2.13 main and development all four CI workflows passed; new candidate validation pending. No physical, interrupt HAL, general u16 type or electrical timing claim.

## 5.0.0-beta.2.13 [candidate]

- CEP-04D: independent closed-form Python oracle for 13 internal-clock Timer0/Timer1 configurations, using hand-encoded firmware and actual simulator observations. Checks counters, wrap, sticky flags, write inhibition, prescale and exact model cycles; CI evidence JSON.
- Reconciled the divergent main and development histories: retained main's guided 3D assembly, camera and five ICSP connection confirmations, including context validation on collapsed checklist, alongside the current firmware-only and programmer safety workflows.
- Historical alpha.23 entry records both branches. No hardware qualification, signed release or automatic publication. Beta.2.12 exact commit passed all four CI; integrated candidate validation pending.

## 5.0.0-beta.2.12 [candidate]

- CEP-04C2: F887 internal-clock Timer0, OPTION_REG prescale 1:2–1:256 or bypass, sticky T0IF, bank aliases, reset and two-cycle post-write inhibition. Four regression definitions. Instruction-boundary approximation; external clock, watchdog and Timer0 interrupt dispatch excluded.
- RustPIC 0.2.0-beta.9; beta.2.11 passed all four CI workflows; new candidate pending.

## 5.0.0-beta.2.11 [candidate]

- CEP-04C1: F887 internal-clock Timer1 instruction-cycle counter, 1/2/4/8 prescale, 16-bit wrap and sticky TMR1IF. Counter writes reset prescaler. Three regression definitions; no external clock/gate, Timer1 interrupt dispatch or silicon timing claims. Timer0 deferred to a separate increment.
- Beta.2.10 repair passed all four CI workflows. RustPIC 0.2.0-beta.8 candidate; new CI pending.

## 5.0.0-beta.2.10 [candidate]

- CI repair: the original observation fixture exceeded 8192 flash words in long configurations (up to 9216 observations). Reuse a 256-word NOP window with test-only PC repositioning, preserving cycles and peripheral state. No reduced matrix, runtime changes or relaxed image validation. Original RustPIC/Linux/Windows runs failed; repair CI pending.

- CEP-04B: independent Python closed-form Timer2/dual PWM oracle consumes actual simulator observations from hand-encoded firmware; 48 configurations, counter, sticky flag, fractional duty, pin levels and cycle checks. CI uploads JSON evidence. No runtime changes or silicon claims. Beta.2.9 exact commit passed all four workflows; new CI pending.

## 5.0.0-beta.2.9 [candidate]

- CEP-04A: F887 simulator single-output CCP1 PWM on RC2 alongside existing CCP2 on RC1; independent duty latches on shared Timer2 period, direction and basic steering guards.
- Four regression definitions cover independent outputs, buffered duty updates, reset/mode guards and 64 prescale/postscale combinations. Instruction-boundary model only; enhanced PWM, shutdown, electrical timing and physical validation excluded.
- RustPIC 0.2.0-beta.7; previous beta.2.8 exact commit passed all four CI workflows. New candidate CI pending.

## 5.0.0-beta.2.8 [candidate]

- CEP-03C: opt-in PIC16F887 native Timer2 leaf ISR via #[interrupt(timer2)] and enable_timer2_interrupt(); actual reset/interrupt vectors, context save/restore, TMR2IF clear and isolated memory layout. Page-zero-only 2048-word cap; no nested interrupts.
- Restricted ISR to byte locals, bounded expressions/branches and PORTD operations; no calls, delays, loops or other SFRs. Foreground flag writes blocked; no automatic GIE enable.
- F887 simulator dispatches Timer2 only when GIE/PEIE/TMR2IE/TMR2IF are set at an instruction boundary. No entry latency, other interrupt sources or silicon claims.
- Added example, three Rust regression definitions and independent generated HEX audit (64 planned enabled boundaries, including a user call). Existing normal vector structural tests retained; earlier isolated leaf regression migrated to PORTD and now rejects PORTC.
- RustPIC 0.2.0-beta.6. Beta.2.7 compiler and AVR CI succeeded before change; desktop CI in progress. Candidate tests and hardware acceptance pending.

## 5.0.0-beta.2.7 [candidate]

- CEP-03B: centralized static allocation policy; existing normal layout retains 80 variable bytes, 13 scratch bytes and seven user calls. Internal F887 interrupt foreground reserves context and leaf ranges, 64 variable bytes, ten scratch bytes, six user calls plus delay and interrupt stack entries.
- Isolated leaf lowering policy uses eight private scratch bytes, one private temporary and seven local bytes; rejects user calls, delays, loops, aggregate locals and indexed expressions. No linked handler or public ISR mode.
- Six Rust regression definitions cover full memory partition, capacity boundaries, recursion/stack budget, foreground code execution/reserved addresses, leaf restrictions and unchanged public vector.
- RustPIC 0.2.0-beta.5 candidate. Beta.2.6 four CI workflows succeeded; exact candidate tests pending. No hardware or automatic interrupt dispatch claim.

## 5.0.0-beta.2.6 [candidate]

- CEP-03A: experimental PIC16F887 leaf ISR context entry/exit sequences, preserving W, STATUS and PCLATH using three reserved common bytes in isolated fixtures only.
- Simulator explicit interrupt injection checks GIE, vector/return PC, halted state, non-nesting and eight-entry return stack; RETFIE clears active state and sets GIE. No automatic peripheral dispatch or entry timing.
- Five Rust test definitions and independent Python golden-word context matrix; 512 state combinations per model, plus stack/masking/reset/negative compiler cases. CI runs the independent fixture.
- RustPIC library 0.2.0-beta.4 candidate. Native compiler still uses its original scratch allocation and trap vector; ISR syntax intentionally remains rejected. No hardware qualification.
- Beta.2.5 RustPIC CI (143 independent expression executions) and AVR CI passed before change; desktop CI was in progress at inspection.

## 5.0.0-beta.2.5 [candidate]

- CEP-02: independent Python PIC16 instruction decoder and deterministic expression corpus, consuming actual compiler HEX with independently calculated byte results and ordered PORTC writes.
- 143 planned positive target/case executions (15 common cases × 9 profiles plus 8 paged cases); checks return-stack balance and terminal loops, rejects unsupported opcodes. Four oracle self-test definitions with hand-encoded golden words.
- RustPIC CI runs the oracle and uploads per-case JSON with expected/observed writes, image hash, words and stack high-water mark. No Rust simulator dependency.
- Beta.2.4 RustPIC and AVR CI passed before this change; desktop CI pending at inspection. No ISR/peripheral/silicon qualification or optimizer introduced. Compiler version unchanged.

## 5.0.0-beta.2.4 [candidate]

- RustPIC 0.2.0-beta.3 candidate: supported nested byte-expression calls spill live common scratch into statically disjoint caller slots before argument evaluation, restore after return, and preserve the W result. Existing recursion, depth and RAM guards retained.
- Five compiler/simulator regression tests cover all nine profiles, nested callee/condition, evaluation order, exhaustion/recursion and paged calls. Tests pending CI; not independent silicon validation.
- Added compiler core engineering roadmap and priority override in master roadmap after external review; corrected stale first-page and simulator documentation, refreshed evidence matrix.
- ISR, typed IR, u16, HAL and general peripheral simulation remain planned. No commercial/physical acceptance or formal RC promotion.

## 5.0.0-beta.2.3 [candidate]

- Quick fix now handles up to eight compiler-located exact SFR case corrections in a single proposal, only if the final source compiles for the selected device. Immutable-binding search bounded to 32 candidates.
- Fix proposals bind to exact active document ID, source and target; stale proposals are discarded and apply rechecks compilation.
- Preview shows changed line range, before/after text, target and removed/added line counts instead of the entire source. Four regression tests added.
- No automatic peripheral substitution, semantic correctness or manual GUI acceptance claim. Beta.2.2 RustPIC, AVR and Linux CI passed at inspection; Windows was running. Candidate validation pending.

## 5.0.0-beta.2.2 [candidate]

- Added independent offline package verification CLI: trusted expected SHA-256, exact candidate commit/version/platform and per-file manifest integrity; no execution or extraction of members.
- Bounded private archive snapshot ensures the same bytes are hashed and parsed; rejects duplicate manifest keys and common Windows filename aliases/collisions.
- Added five regression tests and wired them plus exact-package verification into Windows/Linux CI. Both changelogs and distribution documentation updated.
- No publisher signature, release approval, manual installation or hardware qualification claimed. Prior beta.2.1 desktop CI was still running at initial inspection; this independent audit does not modify IDE logic or programmer interlocks.

## 5.0.0-beta.2.1 [candidate]

- RC.1 preparation: added nine-gate exact-commit release evidence ledger, pending template and offline structural validation CLI with strict schema and optional incomplete-gate exit status.
- Added five regression tests and Linux CI execution; evidence authenticity and publication authorization are explicitly never inferred.
- Beta.2 exact commit passed four CI workflows. Manual GUI, physical, user, licensing and commercial review remain pending. Development version remains beta, no formal RC promotion.

## 5.0.0-beta.2 [candidate]

- Added bilingual Feedback & Support panel accessible from Help, Start, Control Center and command palette; six categories including usability and compiler/register problems.
- Local bounded report draft, optional device target, explicit preview and clipboard export. Edits invalidate stale previews; no automatic submission, telemetry, code, paths or logs.
- Optional self-reported first-build, guided-lab, ease-of-use and payment-interest survey. Answers are not observed analytics, purchases or commitments.
- Added manual GitHub issue link, pilot/troubleshooting protocol and two feedback validation/privacy regression tests. Includes beta.1.1 workbench changes.
- No actual user pilot, external validation, payment integration or signed installer; exact candidate CI and manual visual acceptance pending.

## 5.0.0-beta.1.1 [candidate]

- Workbench design pass: neutral graphite Tunix palette, restrained corners, compact type/spacing and flat icon controls; existing themes and accessibility settings preserved.
- Consolidated device/serial actions into toolbar menu, project settings/refresh into overflow, engineering tools into a collapsible group; source and outline navigation now use quieter rows.
- Reduced tab-close clutter, hidden success diagnostic banner, compact path/status with full hover text, more editor space, shorter console and output overflow; explorer/output toggles in View.
- Refined startup navigation and title; added Unicode path display test. No feature removal or hardware interlock changes. Candidate CI and actual visual acceptance pending; not a complete redesign of every dialog.

## 5.0.0-beta.1 [candidate]

- Added Windows/Linux portable preview package builder with deterministic archive metadata, per-file SHA-256 manifest, source commit, version, platform and outer archive checksum; CI reopens and verifies every entry.
- Bundled both changelogs and sanitized resolved Cargo dependency inventory with lockfile hash; not a complete SBOM or license clearance.
- New launcher installs require a matching EXE manifest and validate cached manifested EXEs before selection; strict digest and duplicate-entry checks. Legacy caches remain compatible and unverified; local manifests are not publisher signatures.
- Added Python archive tests and Go launcher integrity tests; IDE update checker validates complete SHA-256 format.
- No signed installer, signed release, committed lockfile, commercial publication or guaranteed reproducible executable yet. Candidate CI/manual acceptance pending.

## 5.0.0-alpha.34 [candidate]

- Added first-run Getting Started page with language/theme controls, offline in-memory blink build, shortcut guide and project/lab/doctor entry points; recovery takes precedence on launch.
- Added persistent interface text size 12–22 pt, independent editor size; existing high-contrast theme available in onboarding.
- Added Ctrl+G / Edit menu / command palette line:column navigation, input validation and explicit scroll-to-caret from alpha.33.1.
- Added searchable per-target compiler SFR reference with address, bank and unavailable state; corrected misleading physical qualification label in device catalog.
- Added navigation input regression test and bilingual documentation. Includes alpha.33.1 field-report fixes; exact candidate CI and manual GUI accessibility acceptance pending.

## 5.0.0-alpha.33.1 [candidate]

- Field report hotfix: added 15 named F88x SFRs from Microchip DS40001291H figures 2-4–2-6, including CM1CON0/CM2CON0/CM2CON1, UART, pull-up and PWM registers; legacy profiles remain gated.
- Register errors now locate the register argument. Go to line uses line/column, Unicode-aware cursor and explicit scroll-to-caret without overwriting the new caret with stale TextEdit output.
- Quick fix supports exact register case correction with full compile verification; no safe candidate now produces visible guidance rather than silence. No automatic peripheral substitution.
- Added nine-profile register/bank regression and editor navigation/fix tests. RustPIC version 0.2.0-beta.2. Alpha.33 previous exact commit passed four CI workflows.
- Compiler mapping is not peripheral simulation or full Rust support. Full reported lab source and physical tests were not available; candidate validation pending.

## 5.0.0-alpha.33 [candidate]

- Added bounded regular-file reads and same-directory staged/synced writes for source, project manifest and native PIC HEX. New files use no-clobber persistence.
- Normal source save checks last saved content before and after staging; external changes/deletion block save, leaving editor buffer intact. Save As to a different file remains available.
- Bounded and validated crash snapshots; restore stages the combined editor/recovery data before removing the original snapshot. Live sessions, invalid session paths and malformed records rejected; startup recovery errors visible.
- Recovered empty files remain marked unsaved until explicit save/discard, including subsequent autosaves.
- Added 13 regression test definitions (one Unix-specific), bilingual documentation, development version and archive entries. Alpha.32 passed all four CI workflows before this change.
- Limits: not a hostile-filesystem sandbox, no cross-process transaction guarantee, no full power-loss durability or unsaved lab/schematic recovery. Hardware interlocks unchanged; candidate CI and manual acceptance pending.

## 5.0.0-alpha.32 [candidate]

- Added offline bilingual Guided Lab Pack for PIC16F887 PDIP: GPIO blink, button, keypad, I2C LCD, fixed PWM and UART TX.
- Six lesson cards include goals, materials, pin tables, shared power/clock review, nominal results, limitations and tasks; existing learning center retained.
- Added per-lab memory drafts, in-memory RustPIC compile, source copy, self-reported checklist and JSON report; no device access or hardware qualification.
- Reused three existing examples and added three low-energy sources; root and desktop regression tests compile all six.
- Updated development version, README, bilingual archive and documentation. Alpha.30/31 RustPIC and AVR CI passed at initial review; desktop workflows pending at that time.

## 5.0.0-alpha.31 [candidate]

- Expanded PIC Bench Studio to all nine native classic PIC16 profiles, with device selector and explicit current-build target selection.
- Added per-profile isolated in-memory drafts, local record counts, flash/RAM/GPIO/configuration preview and matching-target-only capture.
- Evidence schema v2 includes selected target and compiler profile metadata; no automatic physical qualification or device access.
- Added profile matrix and target mismatch / draft isolation regression tests; updated README, support matrix, doctor and bench guide.
- Alpha.28 and alpha.29 exact commits passed all four CI workflows; alpha.30 desktop CI was still running at implementation time. Physical evidence and GUI acceptance remain pending.

## 5.0.0-alpha.30 [candidate]

- Added PIC Bench Studio for PIC16F887: capture the in-memory HEX SHA-256 and build metadata, six experiment categories, shared setup, three operator-recorded trials and independent verification/evidence checklist.
- Export or copy local JSON evidence, including explicit incomplete/fail/blocked/review-required status; never automatically qualifies hardware. No programming, device discovery, power, or network actions.
- Setup locked after trial data entry; historical build snapshots clearly distinguished from the current artifact. Explicit reset, no overwrite on file export.
- Added five bench record regression tests and direct sha2 dependency; added a bilingual guide and four UI entry points.
- Development package version advanced to alpha.30 for uniquely identifiable preview testing; candidate status is retained until acceptance. No formal GitHub release or physical qualification.
- Previous exact alpha.28 commit passed all four CI workflows. Alpha.29 passed RustPIC, AVR and Linux at the time of this entry; Windows still pending.

## 5.0.0-alpha.29 [candidate]

- Added offline searchable release archive in the start center, Help, Control Center and command palette; semantic sorting, current build indication, preview/candidate filters and clipboard exports. Existing notes retained; no missing historical versions invented.
- Added bilingual archive consistency and ordering tests.
- Added independent nine-profile HEX structural and repeatability evidence: three source scenarios per target, two builds per case, fixed configuration/vector checks, SHA-256 manifest and 11 negative compile cases.
- Added Python parser self-tests and CI evidence artifact; existing independent execution checks retained.
- Acceptance pending; this entry is not a release or a hardware qualification.

## 5.0.0-alpha.28 [candidate]

- Added read-only Product Doctor installation scan for Rust/AVR and Windows IPECMD, privacy-minimized JSON report, bilingual UI and four entry points.
- Added support matrix, dependency/rights preliminary inventory, PIC bench evidence template and six test definitions (platform-dependent).
- Published TRS-RM-001 master roadmap with 67 proposed updates; corrected README baseline version.
- Acceptance pending; no physical programming qualification claim.

## 5.0.0-alpha.27

Fix legacy Windows IPECMD launch paths: validate then remove extended path prefixes for the native command and working directory; diagnose 0xC0000005 explicitly. If native help fails, use only the matching installation's IPECMD JAR and bundled Java runtime when present; pin the successful backend for the entire session, never retry target writes on another backend. Mock regression coverage for the reported crash and missing runtime; real IPE 3.10 not yet hardware-verified.

## 5.0.0-alpha.26

PICkit 3 IPECMD compatibility: legacy MPLAB X IPE 3.10–6.19 capability-based workflow, older installation paths and version formats, slash-help fallback, documented W power semantics, read-only identity fallback (OK/GF), and explicit pre/post identity checks when legacy OV is absent. Unsupported power semantics remain blocked. Standalone PICkit 3 Programmer is not IPECMD. Legacy capabilities are mock-tested, not hardware-qualified.

## 5.0.0-alpha.25

Opt-in, single-session experimental programming on explicit invalid all-zero/all-one device ID reports. Normal identity and -OV controls remain default. Other electrical, wrong-model, and tool errors block. An independent verify is attempted only on explicit programming success; unverified identity never produces a successful session or reset release. No automatic retries.

## 5.0.0-alpha.24

Firmware-only programming no longer restricts supply selection or resets the selected supply when switching modes. PICkit 3 and external power both use the existing programmer electrical checks. Schematic-independent firmware readiness is separate from power eligibility; isolated low-current target confirmation, voltage checks, ICSP, HEX and independent verification remain required.

## 5.0.0-alpha.23

Modeled PIC16F887 projects have a 3D ICSP guide with five operator confirmations before programming. Changes to the schematic or session context reset confirmations. Assembly adds a net checklist, pin hover details, click-to-highlight nets, wheel zoom and right-drag orbit. Live pin colors use simulator data; physical wiring detection and full peripheral models remain pending.

Programmer: explicit session-local firmware-only mode, direct project build button, and independent firmware builds without schematic/ ERC validation. Existing schematic files and unsaved drafts are preserved. Firmware-only mode requires external regulated power and retains measured voltage, ICSP, HEX, device identity and independent verify protections. Switching modes invalidates the previous build and approvals. Hardware-checked workflow remains available.

## 5.0.0-alpha.22

The update center follows the same successful Windows development builds as the launcher, filtering expired packages and unrelated branches with semantic version comparison. Changing channels clears previous results. Launcher update instructions and a direct package link are available.

## 5.0.0-alpha.21

Virtual Instruments: dual-channel digital scope, rising/falling edge trigger, bounded history, time-weighted duty and ideal DC/RMS mapping, observed period and complete pulse widths, edge/direction counts, window CSV, and conservative paused-capture bounds in both signal viewers. No physical voltage, current, resistance, analog waveform, or sub-cycle timing claim.

## 5.0.0-alpha.20

Virtual circuit lab: digital net probe, explicit single-GPIO button with opposite-rail pull resistor, virtual input priority and reset, logical LED state for the Blink template and simple custom series-resistor circuits. Unsupported nets remain unknown; output contention is indicated for supported closed switches. No analog solver, real voltage/current, contact bounce, LCD/keypad model, or Proteus live connection.

## 5.0.0-alpha.19

Custom circuit editor: 14 reference component kinds, add/remove/value editing, visual two-terminal net assignment and disconnect, explicit no-merge protection, component CSV, project persistence and assembly report. Managed profiles preserved. Custom component current remains unknown and probe power is ineligible. No electrical solver or native Proteus circuit editing.

## 5.0.0-alpha.18

Interactive assembly workspace: projected reference components, editable visual placement, camera, net highlighting and terminal inspector; layout saved with the board. Simulator read-only build snapshot with virtual MCU pin colors. No implicit wiring, PCB routing or analog simulation.

## 5.0.0-alpha.17

Project-local Proteus link metadata, restored references without automatic execution, clickable window scan results, Windows extended-path normalization, worker polling while bridge is hidden, and offline measurement studio with numeric CSV/TSV import, peak-preserving envelope, statistics and timing cursors. Real Proteus export variants require local qualification.

## 5.0.0-alpha.16

Experimental Windows Proteus automation: explicit PDS.exe launch, window scan, verified foreground shortcut dispatch, UI Automation component-field inspection and value readback, backup before explicit save dispatch. Native files are not binary-patched. Proteus results and compatibility need local qualification.

## 5.0.0-alpha.15

Shared Proteus Bridge: bounded SDF/PADS import, explicit HEX handoff, saved-design net-label comparison, ERC findings and CSV report, mapping transfer to 3D. Start and project shortcuts, hardware overview and pull-up guidance. Native Proteus circuit editing and electrical co-simulation are not implemented.

## 5.0.0-alpha.14

Simulator Studio: bounded instruction-boundary GPIO capture, multi-lane digital signal viewer, CSV, speed controls and CPU/Flash inspection. Projected DIP model improved with zoom, rotation and direction colors. Offline snippet catalog expanded. No analog or full peripheral co-simulation claim.

## 5.0.0-alpha.13

Moved all 22 existing bilingual lessons and two bilingual long-form handbooks to `docs/encyclopedia`; separate Rust examples, indexed chapters, all-book search, embedded fallback, portable Markdown archive and reload. Historical handbook limitations remain flagged. No network dependency.

## 5.0.0-alpha.1

Windows launcher installations can open the previous cached package in a separate window from this page. The updated launcher also accepts the offline `--previous` option. Physical acceptance on PIC16F887 and PIC16F877A is pending.

## 4.0.0-beta.1

Local byte arrays and struct fields support mutation. The IDE reports RAM usage and can recover unsaved drafts after interruption. Linux x86_64 packaging is available in CI.

Read-only u8 lookup tables support 1–64 literal entries and checked indexing.

Helpers accept up to three immutable u8 parameters, including nested calls in argument position.

PIC16F887 Experiment 6 is now a project template. The simulator advances Timer2 on instruction cycles, latches CCP2 duty at the period boundary and drives RC1. The pin inspector shows the active pulse width, duty and period waveform. Choose hold or latched input for the RA buttons.

The start center now includes an offline release history. The window title and distribution package use the IDE version. Physical motor and programmer acceptance are pending.

## 3.0.0-rc.1

Modern startup and workspace shell, eight themes, settings and release update center, toolchain probes, Arduino Uno R3/Nano Classic Cargo projects, ELF to HEX conversion and AVRDUDE bridge. Experimental AVR validation. Subsequent preview builds added the Windows launcher, serial monitor, 3D package/netlist probes, file-based lessons and tabbed inspector.

## 2.0.0-rc.1

Instruction-level simulator/debugger, experimental multipage relocation, literal u8 constants, continue and comparisons, PICkit IPECMD bridge, offline marketplace, optional Ollama and AST declaration suggestions. Full device-family and hardware acceptance remain open.

## 1.0.0-rc.1

Nine native device profiles, target-aware source suggestions, compiler diagnostics, reviewed quick fixes, local RSEXT snippet extension management, explicit multi-source projects, decoded native instruction listing. Windows and new device validation gates apply.

## 0.2.0

Modernized Tunix visual system; default Turkish and optional English UI; two bilingual offline books (17 chapters) with search and compiler-tested examples; command palette, focus mode, drag and drop, output directory shortcut. Preserves .trs schema 1 and the native compiler.

## 0.1.0

Initial native desktop IDE and Windows packaging.
