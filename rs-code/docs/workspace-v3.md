# RS Code 3.0.0-rc.1 — multi-target workspace

## Start and appearance
A compact Tunix splash is followed by a start hub with recent projects, creation/open actions and learning links. Workspace panels can be hidden in Settings or via F11 focus. Eight persistent themes: Tunix Midnight, Dark, Light, Graphite, Ocean, Forest, Paper, High Contrast. Ctrl+, opens settings. Updates and toolchains have dedicated panels. The egui desktop shell remains native, not Visual Studio or VS Code.

## Updates
On explicit check, fetch public GitHub releases with tags rs-code-vSEMVER, filter preview channel, compare semantic versions. No update installed or executed automatically. If repository is private or has no RS Code tags, check can fail or show no release. No authentication token is stored. Portable ZIP distribution is via Actions or an independently published release.

## Arduino
Uno R3 and classic Nano (ATmega328P, 16 MHz) only. Not Uno R4, Nano Every, ESP32 or ARM. Create a new .trs project with Arduino / AVR platform. The project scaffolds Cargo.toml, .cargo/config.toml, src/main.rs and .gitignore. Existing PIC schema-1 projects remain unchanged. AVR source uses real Rust no_std, not RustPIC. The blink example writes AVR registers through volatile access and polls Timer0 for ~500ms. It does not use Arduino C++ libraries.

Install Rust nightly with rust-src, avr-gcc, avr-libc, binutils-avr (avr-objcopy), optionally avrdude, all accessible via PATH. Toolchain panel probes command availability. F5 prompts explicit trust (Cargo can run build scripts), saves documents, starts Cargo asynchronously and converts ELF to HEX. F7 is PIC-only. Build failures do not count as fresh firmware; old HEX on disk may remain. AVRDUDE upload requires explicit verified board and serial port, classic Nano old bootloader option. Hardware upload is untested; use a compatible board and correct port. Verify tool output.

PIC debugger, PIC completion and PIC AI prompt are not enabled for AVR. AVR semantic analysis via rust-analyzer, serial monitor, actual board detection and other families are future work.

Reference: https://doc.rust-lang.org/rustc/platform-support/avr-none.html ; https://github.com/Rahix/avr-hal
