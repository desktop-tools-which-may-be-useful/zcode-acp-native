# Integrations

## WebMux

Declare `zcode-acp-native` as an external ACP agent. The bridge speaks standard
ACP, so WebMux only needs command bindings:

```text
match:  zcode-acp-native
acp:    zcode-acp-native
resume: zcode-acp-tui --resume
```

`acp` runs the stdio bridge. `resume` opens the terminal UI at an existing
session id. If you run the server under a non-default root, add the same flag to
both commands:

```text
acp:    zcode-acp-native --server-root ~/.zcode-acp/2/server
resume: zcode-acp-tui --server-root ~/.zcode-acp/2/server --resume
```

Chat and terminal share sessions when every binding points at the same
`--server-root`.

## Martty / zcode-acp-tui

`zcode-acp-tui` is the terminal front end. Martty launches it with `--acp`,
which execs `zcode-acp-native`. When a session is resumed, the wrapper rewrites
Martty's first `session/new` request to `session/resume`.

## Multiple roots

Each root has its own credentials, server process and session store. Isolation
comes from `--server-root`, not from a bridge flag. The bridge never scans
ports; it reads only the selected root's `run/status.json`.

See [Multiple accounts](./accounts.md) for provisioning a second root.
