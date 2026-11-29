# Usage

[Install](./install.md) and [Login](./login.md) first.

## Run the bridge

`zcode-acp-native` is a stdio ACP process, not an interactive app. Run directly
in a terminal, it waits for JSON-RPC on stdin; an ACP client (WebMux, Zed,
JetBrains, ...) normally spawns it.

Default root:

```bash
zcode-acp-native
```

Custom root:

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
```

Explicit server binary:

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

## Terminal UI

`zcode-acp-tui` is the interactive Martty front end.

```bash
zcode-acp-tui
```

Custom root:

```bash
zcode-acp-tui --server-root ~/.zcode-acp/1/server
```

The wrapper accepts the same `--server-root` and `--zcode-server` flags as
`zcode-acp-native`. The equivalent environment variables
(`ZCODE_ACP_SERVER_ROOT`, `ZCODE_SERVER_BIN`) also work; a command-line value
takes precedence.

Resume a session:

```bash
zcode-acp-tui --server-root ~/.zcode-acp/1/server --resume <session-id>
```

The agent form for an ACP client:

```bash
zcode-acp-tui --acp
```

When resuming, the wrapper rewrites Martty's first `session/new` request to
`session/resume`, so the terminal UI shares the client session.

## ACP clients

WebMux binding:

```text
match:  zcode-acp-native
acp:    zcode-acp-native
resume: zcode-acp-tui --resume
```

With a non-default root:

```text
acp:    zcode-acp-native --server-root ~/.zcode-acp/1/server
```

See [Integrations](./integrations.md) for details.

## Multiple roots

One bridge process talks to one root. To run several accounts, start one bridge
per root and point the terminal UI at the same root. See
[Multiple accounts](./accounts.md).
