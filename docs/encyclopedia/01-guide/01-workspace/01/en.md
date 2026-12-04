# Getting started and workspace

RS Code is Tunix's desktop environment for RustPIC. It translates the supported source subset directly to PIC16 instructions and Intel HEX. Start with a project or source file; use the target toolbar, explorer, editor and build output. Language and theme preferences persist. This is not rustc or a general-purpose Rust IDE.

<!-- practical-notes -->

First session
1. Create a GPIO Blink project.
2. F5 builds; console should show SUCCESS.
3. Find HEX in build.
4. Load it in Proteus and watch RD0 pin 19 change roughly every 500 ms.

Source is .rs, manifest is .trs, artifact is HEX. The Windows IDE itself is not PIC firmware.
