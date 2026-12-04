# Build, HEX and troubleshooting

F5 compiles the project entry and writes its configured HEX. F7 compiles the active source in memory; export the result manually. Both include unsaved editor changes. A failed build creates no new artifact; previous on-disk HEX is not deleted, so check its timestamp. The console shows errors, time and instruction words. v2 uses paged flash up to the target capacity, with page selection overhead.

<!-- practical-notes -->

Common diagnostics
• missing fn main(): no entry function.
• unsupported u8 expression: consult the language chapter.
• assignment to immutable variable: use let mut.
• program exceeds page zero: v1 diagnostic; v2 checks target flash.
• bank-zero variable RAM exhausted: reduce local slots or functions.
• Stale HEX: check build success and file path. HEX preview is read-only; manual editing can break checksums.
