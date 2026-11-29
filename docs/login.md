# Login

The bridge does not authenticate by itself. It drives a `zcode-server` root, and
that root needs OAuth credentials before it can create sessions.

## Choose a root

- Default: `~/.zcode/server`
- Explicit: pass `--server-root <dir>` to every command that uses the root

A root can be desktop-managed or standalone. The login method differs.

## Desktop-managed root

If the ZCode desktop app owns the root, sign in there. The desktop server writes
the credentials, and the bridge attaches without a separate login.

If the desktop service is installed but stopped, the bridge refuses to take the
root unless you pass `--take-over`.

## Headless login

```bash
zcode-acp-native login --provider zai
```

Omit `--provider` to list the available provider ids (`zai`, `zai_cn`,
`bigmodel`). The command:

1. starts `zcode-server` for the selected root,
2. prints an OAuth URL,
3. waits for the browser callback,
4. writes the tokens into the root.

For a custom root:

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.zcode-acp/2/server
```

The command is interactive by design: it needs a browser and a live server. Run
it once per root, not from an unattended unit.

## Open the terminal UI

`zcode-acp-native` itself is the stdio bridge. Running it directly in a terminal
waits for ACP input and looks stuck. Use the wrapper for the interactive Martty
UI:

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/2/server" zcode-acp-tui
```

Without `ZCODE_ACP_SERVER_ROOT`, the TUI uses the default `~/.zcode/server`.

## Duplicate an existing root

If another root is already logged in, copy its file-backed credential pair
instead of running OAuth again:

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.zcode-acp/2 \
  --provider bigmodel
```

This is a snapshot copy, not a new login. See [Multiple accounts](./accounts.md)
for its limits.

## Credentials on disk

```text
<server-root>/credentials/credentials.json
<server-root>/credentials/credential-secret
```

`credential-secret` is a 32–4096 byte file (mode `0600`) used to encrypt the
credentials for headless runs. Never commit it, paste it into logs, or place it
in shared storage.

## Verify

```bash
python3 scripts/acp-smoke.py ~/.zcode-acp/2
```

A successful `session/new` plus `session/prompt` means the root is logged in and
the model route works.

## When to log in again

- `no credentials for <root>`
- `reauthentication-required` or `login required`
- you switched the account in the desktop app

Current builds store access tokens, not refresh tokens. There is no automatic
renewal: an expired or revoked token needs a new OAuth login.
