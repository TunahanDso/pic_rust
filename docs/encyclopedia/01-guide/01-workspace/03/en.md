# Editor and file operations

Ctrl+N creates, Ctrl+O opens, Ctrl+S saves. Switch tabs; * marks unsaved changes. Save As creates another .rs. Ctrl+F searches and replaces all literal matches; Ctrl+Z/Y undo/redo. Refresh the explorer or drop .rs/.trs files on the window. Ctrl+Shift+P opens the command palette; F11 toggles focus mode. Open lesson examples in separate tabs.

<!-- practical-notes -->

Tip: edit multiple .rs files, but F5 builds only the manifest entry. Opening a lesson creates a new unsaved tab, without changing your existing project. Use Save As for a new filename. Closing dirty tabs asks save/discard/cancel. Sources must be UTF-8.

> Current version note: The entry-only limitation above is historical. TRS `sources` adds extra source files to F5 builds. New projects also scaffold build, docs, hardware, README and .gitignore.
