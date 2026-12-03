# TUNIX | RS Code

Native desktop IDE for the experimental RustPIC compiler. Written in Rust with eframe/egui; the compiler is linked as a library. No Node.js, C compiler for firmware, external rustpic executable or web server required at runtime.

## Windows
From the repository root:

```cmd
cargo run --release --manifest-path rs-code/Cargo.toml
```

To create a portable Windows executable:
```cmd
cargo build --release --manifest-path rs-code/Cargo.toml
```
Run `rs-code/target/release/rs-code.exe`. The Windows GitHub Actions workflow also packages an EXE and README in a ZIP, when successful. No signed installer or automatic file association yet. Rust and the MSVC build tools are needed to compile from source; the packaged app does not need Cargo.

## Workflow
1. Create a project or open a .trs file; choose a template.
2. Edit any .rs file in tabs; save with Ctrl+S. Open external sources with Ctrl+O.
3. F5 builds the project entry (including unsaved editor contents), writing its configured HEX output. F7 builds the active file in memory. Export HEX writes a successful build to a chosen location.
4. Load the HEX in Proteus or a compatible programmer. RS Code does not flash hardware or simulate PICs yet.

### .trs schema v1
UTF-8 JSON manifest, relative paths, project version MAJOR.MINOR.PATCH. Example:

```json
{
  "schema_version": 1,
  "name": "calculator",
  "version": "0.1.0",
  "target": "pic16f887",
  "clock_hz": 4000000,
  "entry": "src/main.rs",
  "output": "build/calculator.hex"
}
```

### Features
Native file dialogs, project explorer, multiple editor tabs, basic Rust syntax coloring, line numbers, built-in undo/redo and clipboard, literal find/replace-all, unsaved-close protection, three themes (Tunix, Dark, Light), adjustable font, persisted recent projects/settings, compiler console, HEX preview and usage meter, project and compiler version display. Templates: empty, blink, arithmetic, JHD calculator, PCF8574 calculator.

### Limits
Only PIC16F887 at 4 MHz XT and page zero (2048 words) supported. Other PICs are shown as planned, not selectable. RustPIC is a limited Rust subset compiler, not a full Rust implementation. Project explorer can open multiple files but compilation is single-entry-source; module imports/multi-file linking are not supported. No debugger, language server, live completion, hardware flashing, installer or Windows association in 0.2.0. Basic lexical highlighting is not a complete Rust lexer. CI proves compilation/tests, not GUI interaction or hardware behavior.

Versioning: IDE 0.2.0, RustPIC library version independently shown in About, .trs schema 1, user project version separately editable. See CHANGELOG.md.

## 0.2 learning workspace

Türkçe is the default; View / Görünüm switches English. Offline bilingual user guide and PIC course, searchable chapters, editable and compilable examples. Ctrl+Shift+P command palette, F11 focus mode, .rs/.trs drag and drop. See docs/ for the four language/book combinations. Raw compiler diagnostics and OS messages may still be English. .trs schema 1 unchanged.

## v1.0.0-rc.1

Nine classic native PIC profiles, device catalog, target-aware completions, live compiler checks, reviewed quick fixes, local declarative snippet extensions. Other PIC16 cores unsupported. No hardware certification or full Rust/VS Code compatibility. Existing TRS schema remains 1. Full stable release needs acceptance tests.

### Multi-source and native listing

TRS schema 1 accepts optional `sources` array of up to 64 relative .rs paths; F5 builds entry plus those files in order in a flat function namespace, including open unsaved buffers. No Rust modules, use imports, separate object files or source-level linker. F7 checks only active file; live diagnostics may report unresolved helpers in multi-source projects. View → Instruction listing shows decoded emitted native words; not a source-level debugger. Previous .trs projects remain compatible.

## v2.0.0-rc.1

See [Suite architecture and acceptance tests](docs/suite-v2.md). The v2 debugger/simulator, programmer bridge, offline marketplace and optional Ollama assistant are in Tools. Native large-program paging and language additions are experimental. Historical v0.1/0.2 and v1 limits above describe older versions, not current classic flash support.

## v3.0.0-rc.1

See [multi-target workspace and Arduino guide](docs/workspace-v3.md). Eight themes, persistent start center, settings/update/toolchain center; Arduino Uno R3 and Nano Classic experimental Cargo/AVR backend. PIC projects remain compatible. Windows and hardware validation separate.

## Device lab and encyclopedia

In Tools → Device lab, open a serial port at the baud rate used by the firmware. The monitor reads live UART output on either platform. For PIC use a compatible USB–UART bridge. Stop the monitor to release the port. The PIC debugger shows the simulated CPU and GPIO. For an Uno R3 or classic Nano, build with F5 and launch the current image in simavr (install on PATH). A GPIO-only blink does not print serial messages.

RS Programmer supports PICkit with MPLAB IPECMD for programming, verification and explicit device erase. Arduino USB bootloader upload uses avrdude. Full ATmega328P chip erase requires a USBasp ISP programmer and also removes the bootloader. Restore the bootloader before subsequent serial uploads.

The learning center discovers UTF-8 JSON pages from the **lessons** directory beside RSCode.exe whenever a book is opened or **Reload pages** is clicked. Copy any shipped page, give it a new chapter number, and edit its Turkish and English text. Book values are Guide, Pic and Arduino. Book and chapter number together identify the page. Local copies override the bundled offline edition. A malformed page is reported in the reader.

RS Code opens in a persistent project center. Open or create a project as a guest, filter recent workspaces, or visit the account screen. The planned portal email/password fields are disabled until authentication is integrated.

### Windows launcher and PIC package view

TunixLauncher checks successful Windows push builds on main and feature/device-lab-encyclopedia. It compares downloaded archives to the digest from GitHub and starts the newest installed IDE under %LOCALAPPDATA%/Tunix/RSCode. Previously installed versions remain usable offline. To build the network-only launcher, run go build -o TunixLauncher.exe ../launcher/main.go from rs-code on Windows.

In the PIC simulator load a successful build, expand **3D PIC**, run or step, then click a package lead. Green denotes a simulated high level. Import a Proteus ISIS SDF or PADS ASCII netlist and enter the schematic reference (e.g. U1) to see the connected net and endpoints for a DIP pin. The firmware comes from the active build. Imported connections label probes; external components and Proteus VSM models are not simulated.

## Hardware diagnostics (5.0.0-alpha.2)

See [safe PIC programming](docs/hardware-diagnostics.md). The new panel supersedes the original raw programmer bridge. PICkit hardware validation remains pending.

## Hardware Designer (v5.0.0-alpha.5)

Project-local PIC16F887 design model, ERC, source generation, logical pin diagram, current budget, isolated virtual keypad tests, BOM and assembly report, open JSON/CSV exchange and opaque Proteus attachments. See [Hardware Designer](docs/hardware-designer.md). Physical validation remains pending.

## v5.0.0-alpha.11 — complete new-project scaffold
New Project asks for a parent folder and displays the resulting path and files before creation. It creates `<name>/<name>.trs`, `src/main.rs`, `build/`, `docs/README.md`, `hardware/README.md`, `README.md` and `.gitignore`; Arduino also gets `Cargo.toml` and `.cargo/config.toml`. PIC RustPIC does not require Cargo. The created manifest is reopened and the source editor is attached automatically. F5 produces the configured HEX, never a placeholder. No empty schematic is generated because an unconfigured circuit must not be treated as a validated design. Existing directories are never overwritten; incomplete I/O failures preserve files and report the path. Older projects remain compatible. The explorer lists existing scaffold files and actual output. Tests cover PIC and AVR layouts, reopen/build and no-overwrite.

## v5.0.0-alpha.13 — canonical encyclopedia
All learning content now lives in [docs/encyclopedia](../docs/encyclopedia/README.md). The 22 existing lessons and two original bilingual handbooks are indexed there. The IDE embeds this directory and portable packages copy it beside the EXE under docs/encyclopedia. Reload reads a complete valid external catalog; an invalid one reports an error and falls back to the embedded archive. Legacy lessons JSON is retired. Markdown is the authoring source, not a claim of a full LaTeX renderer.
