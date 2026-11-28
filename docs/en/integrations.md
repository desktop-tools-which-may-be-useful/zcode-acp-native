# Integrations

## WebMux

Declare `zcode-acp-native` as an external ACP agent with direct and multi-instance commands. The bridge speaks standard ACP, so WebMux only needs command bindings:

```text
match:  multi-instance zcode-acp-native 1
acp:    multi-instance zcode-acp-native 1 --acp
resume: multi-instance zcode-acp-native 1 --resume
```

State must be shared with `zcode-cli` so the CLI and bridge see the same `.zcode` tree.

## Martty / zcode-acp-tui

`zcode-acp-tui` is the terminal front end. Martty launches it with `--acp`, which execs `zcode-acp-native`. When WebMux resumes a session, the wrapper rewrites Martty's first `session/new` request to `session/resume`.

## Multi-instance

Each instance has its own root but the same lifecycle rules. The bridge never attaches to another instance's root. Instances are isolated by the launcher's bind mount, not by a lifecycle flag in the bridge.
