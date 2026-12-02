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
