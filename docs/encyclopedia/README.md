# Tunix RS Code Encyclopedia / Ansiklopedi

Canonical learning source for RS Code. Markdown is the editorial format; JSON is only the catalog, Rust examples are independent files. The entire directory is embedded at build time and copied into distributions as `docs/encyclopedia` for offline edits and reload. No Internet required.

## Structure
- 01-guide: workspace, build/hardware, tools (7 pages)
- 02-pic: foundations, peripherals, applications (11 pages)
- 03-arduino: AVR workflow (4 pages)
- 04-reference: original long-form handbooks (2 bilingual archival pages)

Each indexed directory contains `tr.md`, `en.md`, and optionally `example.rs`. Use an H1 title as the first line. The optional literal separator `<!-- practical-notes -->` divides body from notes. The reference handbooks preserve original Markdown; some older implementation claims are historical, not current guarantees. The current source code and release notes supersede them. The native reader supports a simple Markdown subset, not arbitrary HTML or LaTeX rendering. Keep equations as readable Markdown/math source; a future PDF pipeline can use Pandoc/LaTeX without duplicating the articles.

## Add a page
1. Create the next numbered page directory in a suitable chapter.
2. Write both languages with matching scope. Include references and verification status where relevant.
3. Put compilable RustPIC examples in `example.rs` and set `example: true` in index.json. Do not duplicate executable examples in metadata.
4. Add the unique book/number and relative directory to index.json. Run `cargo test --manifest-path rs-code/Cargo.toml`.
5. Rebuild the portable package or replace the complete external archive and choose Reload pages in Learning Center. Invalid external archives fall back to the embedded copy with an error; no partial mixing.

Migration: original lesson JSON content from the pre-migration commit is retained in Git history. Full handbooks are archived verbatim, including older limitations; current guide notes explicitly correct the old entry-only compilation statement. No newly invented full encyclopedia volumes are claimed.
