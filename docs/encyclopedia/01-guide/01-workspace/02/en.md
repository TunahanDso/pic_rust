# Projects and .trs format

Choose Project → New project, name and template, then a parent folder. RS Code creates a project directory, .trs JSON and src/main.rs. Project settings control version, entry and output. Paths are relative to the root without traversal. Schema 1 is independent of IDE and project versions. Multiple files can be edited; only the entry file is compiled, without module linking.

<!-- practical-notes -->

Example tree
calculator/
  calculator.trs
  src/main.rs
  build/calculator.hex

Manifest keys: schema_version=1, name, version, target=pic16f887, clock_hz=4000000, entry=src/main.rs, output=build/calculator.hex. Version 1.2.3 means major, minor, patch. Missing entry files prevent reopening. Creation does not overwrite an existing directory.

> Current version note: The entry-only limitation above is historical. TRS `sources` adds extra source files to F5 builds. New projects also scaffold build, docs, hardware, README and .gitignore.
