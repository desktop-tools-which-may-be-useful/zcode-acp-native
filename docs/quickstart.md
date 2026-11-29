# Quickstart

## Nix

```bash
nix build .#zcode-acp-native .#zcode-server .#zcode-acp-tui
```

Run the bridge against a server from PATH:

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

With a desktop-managed server already running, no flags are needed:

```bash
zcode-acp-native
```

## Sign in to a root

```bash
zcode-acp-native login --provider zai_cn
```

Available provider ids are printed by `zcode-acp-native login`. The command opens a browser, polls the OAuth flow, and writes the resulting tokens into the root's `credentials/` directory. For a custom root, desktop-managed servers, and re-login triggers, see [Login](./login.md).

## Hybrid terminal UI

```bash
zcode-acp-tui --acp
zcode-acp-tui --resume <session-id>
zcode-acp-tui
```

The wrapper rewrites Martty's first `session/new` request to `session/resume` when resuming, so the terminal UI shares the WebMux session.
