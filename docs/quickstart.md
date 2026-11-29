# Quickstart

## Nix

```bash
nix build .#zcode-acp-native .#zcode-server .#zcode-acp-tui
```

`zcode-acp-native` is a stdio ACP process, not an interactive app. Run directly
in a terminal, it waits for JSON-RPC on stdin; an ACP client (WebMux, Zed,
JetBrains, ...) normally spawns it. Against a server from PATH:

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

With a desktop-managed server already running, no flags are needed:

```bash
zcode-acp-native
```

For a custom root, point the process at its server directory:

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
```

## Sign in to a root

```bash
zcode-acp-native login --provider zai_cn
```

Available provider ids are printed by `zcode-acp-native login`. The command opens a browser, polls the OAuth flow, and writes the resulting tokens into the root's `credentials/` directory. For a custom root, desktop-managed servers, and re-login triggers, see [Login](./login.md).

## Terminal UI

`zcode-acp-tui` is the interactive Martty front end. For the default root:

```bash
zcode-acp-tui
```

For a custom root, set `ZCODE_ACP_SERVER_ROOT` so the spawned agent uses it:

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/1/server" zcode-acp-tui
```

The same wrapper also provides the agent and resume forms:

```bash
zcode-acp-tui --acp                    # stdio agent for an ACP client
zcode-acp-tui --resume <session-id>    # reopen a session in Martty
```

When resuming, the wrapper rewrites Martty's first `session/new` request to
`session/resume`, so the terminal UI shares the WebMux session.
