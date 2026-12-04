# RS Code User Guide

## 01 · Getting started and workspace

RS Code is Tunix's desktop environment for RustPIC. It translates the supported source subset directly to PIC16 instructions and Intel HEX. Start with a project or source file; use the target toolbar, explorer, editor and build output. Language and theme preferences persist. This is not rustc or a general-purpose Rust IDE.

## 02 · Projects and .trs format

Choose Project → New project, name and template, then a parent folder. RS Code creates a project directory, .trs JSON and src/main.rs. Project settings control version, entry and output. Paths are relative to the root without traversal. Schema 1 is independent of IDE and project versions. Multiple files can be edited; only the entry file is compiled, without module linking.

## 03 · Editor and file operations

Ctrl+N creates, Ctrl+O opens, Ctrl+S saves. Switch tabs; * marks unsaved changes. Save As creates another .rs. Ctrl+F searches and replaces all literal matches; Ctrl+Z/Y undo/redo. Refresh the explorer or drop .rs/.trs files on the window. Ctrl+Shift+P opens the command palette; F11 toggles focus mode. Open lesson examples in separate tabs.

## 04 · Build, HEX and troubleshooting

F5 compiles the project entry and writes its configured HEX. F7 compiles the active source in memory; export the result manually. Both include unsaved editor changes. A failed build creates no new artifact; previous on-disk HEX is not deleted, so check its timestamp. The console shows errors, time and instruction words. The current backend limit is 2048 words; hardware has 8192.

## 05 · Proteus and hardware validation

Load the new HEX into PIC16F887 Program File and set 4 MHz. Verify RD0 with blink first. LCD uses RC3=SCL, RC4=SDA and two 4.7k pull-ups. JHD and PCF8574 protocols differ. Proteus Demo may not authorize custom VSM designs. Real hardware needs power, ground, MCLR, oscillator, 100 nF bypass and a compatible programmer; the IDE cannot flash hardware yet.

## 06 · Versions, themes and shortcuts

View controls Tunix, Dark and Light themes, font size, syntax colors, HEX preview, language and focus mode. Ctrl+Shift+P searches commands. IDE version, RustPIC version, .trs schema and project version are separate. Existing schema-1 projects remain compatible. Inspect versions in About. Distinguish UI failures from firmware/compiler errors.

# Practical notes and exercises

## 01

First session
1. Create a GPIO Blink project.
2. F5 builds; console should show SUCCESS.
3. Find HEX in build.
4. Load it in Proteus and watch RD0 pin 19 change roughly every 500 ms.

Source is .rs, manifest is .trs, artifact is HEX. The Windows IDE itself is not PIC firmware.

## 02

Example tree
calculator/
  calculator.trs
  src/main.rs
  build/calculator.hex

Manifest keys: schema_version=1, name, version, target=pic16f887, clock_hz=4000000, entry=src/main.rs, output=build/calculator.hex. Version 1.2.3 means major, minor, patch. Missing entry files prevent reopening. Creation does not overwrite an existing directory.

## 03

Tip: edit multiple .rs files, but F5 builds only the manifest entry. Opening a lesson creates a new unsaved tab, without changing your existing project. Use Save As for a new filename. Closing dirty tabs asks save/discard/cancel. Sources must be UTF-8.

## 04

Common diagnostics
• missing fn main(): no entry function.
• unsupported u8 expression: consult the language chapter.
• assignment to immutable variable: use let mut.
• program exceeds page zero: over 2048 words.
• bank-zero variable RAM exhausted: reduce local slots or functions.
• Stale HEX: check build success and file path. HEX preview is read-only; manual editing can break checksums.

## 05

Isolation sequence
1. If blink fails, check program file, clock, reset, power.
2. If blink works but LCD is blank, check address, protocol, pull-ups and SDA/SCL.
3. If LCD works but keypad does not, check RD0–3/RD4–7 order and resistors.
4. Hold and release keys for more than 20 ms; input is processed on release.
5. Complete boundary/error tests. Simulation is not a complete electrical model.

## 06

Shortcut reference
Ctrl+N new; Ctrl+O open; Ctrl+S save; Ctrl+F find/replace; Ctrl+Shift+P commands; F5 project; F7 file; F11 focus; Ctrl+Z/Y undo/redo. Home and Help open learning. Compile example opens a new tab and runs the F7 equivalent; export HEX to write the file.
