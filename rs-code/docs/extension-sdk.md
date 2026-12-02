# RS Code extension SDK 1

Local declarative snippet packs (.rsext JSON). No executable plugins, scripts, shell hooks, or network access. Import via Extensions, enable/disable/uninstall, snippets appear in completions. Built-in pack cannot be uninstalled. Example:

```json
{"schema_version":1,"id":"my-pack","name":"My pack","version":"1.0.0","snippets":[{"name":"GPIO setup","prefix":"setup","body":"write_reg(PORTB, 0);\nwrite_reg(TRISB, 254);","description":"Configure RB0"}]}
```

The body is inserted as text and is not run. Compiler validates it on build. Packs are stored in IDE settings. Native binary or VS Code extension compatibility is not implemented.
