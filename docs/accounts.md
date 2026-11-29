# Multiple accounts

One bridge process talks to one server root. To use several ZCode accounts at
the same time, give each account its own root and start one bridge per root:

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
zcode-acp-native --server-root ~/.zcode-acp/2/server
```

Each root has its own server directory, credentials, run state and session
store.

For the interactive terminal UI, point the wrapper at the root:

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/2/server" zcode-acp-tui
```

## Create a root

The direct way is one OAuth login per root:

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.zcode-acp/2/server
```

See [Login](./login.md) for providers and the desktop-managed case.

## Duplicate an existing root

`scripts/zcode-acp-instance.sh` copies a file-backed credential pair from a
server root that has already logged in:

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.zcode-acp/2 \
  --provider bigmodel
```

- `--from` is a server root containing
  `credentials/{credentials.json,credential-secret}`.
- `--to` is the new data root; the script writes `<to>/server/credentials/` and
  `<to>/v2/setting.json`.
- `--provider` selects the provider family (`bigmodel`, `zai`, ...).

Options:

```bash
--provider-kind <kind>    default: individual-coding-plan
--provider-config <file>  optional provider_config.json to copy
--force                   replace an existing destination root
--dry-run                 print the plan without writing
```

## Limits of copying

The copied pair is a snapshot of the source root's **active** tokens. A
credential file can also hold project-key entries for older accounts, but only
one access token per provider is active. If the source root later logs in a
different account of the same provider, re-running with `--force` switches the
new root to that newer account.

Copying is best for duplicating the same account. To pin distinct accounts, log
in each root directly:

```bash
zcode-acp-native login --provider bigmodel --server-root ~/.zcode-acp/1/server
zcode-acp-native login --provider zai     --server-root ~/.zcode-acp/2/server
```

## Verify

```bash
python3 scripts/acp-smoke.py ~/.zcode-acp/2
```

A healthy run looks like:

```text
initialize: ok ...
session/new: ok sessionId= sess_...
session/new: config options = ['mode', 'model', 'thought', 'plan']
session/new: model current = account:bigmodel-start-plan\GLM-5.3-Flash
session/prompt: ok {"stopReason": "end_turn"}
```

## Path consistency

A server root records its canonical path in `install.json`. Start a root through
the same path every time. If you move the root, or launch it through a tool that
maps the path differently, delete `install.json` and `run/` once so the server
can recreate them for the new path.

## Notes

- Each root owns its own `zcode-server` process and session store.
- The provisioning script never modifies the source root.
- Keep `credentials/credential-secret` private; do not copy it into shared
  storage or commit it.
