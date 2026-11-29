# Multi-instance setup

Each ACP account gets its own root. Desktop instances and ACP instances use
different state keys, so a desktop login is not visible to the ACP bridge by
itself:

| Instance kind | State directory | Example |
| --- | --- | --- |
| Desktop app | `<stateRoot>/zcode/<N>/.zcode` | `multi-instance zcode 2` |
| ACP bridge | `<stateRoot>/zcode-cli/<N>/.zcode` | `multi-instance zcode-acp-native 2` |

`stateRoot` defaults to `~/.local/state/multi-instance`.

## Credential model

- Desktop credentials are `enc:v2:os:` — encrypted with the OS keyring.
- Server roots use `enc:v2:env:` — encrypted with a file-backed
  `credential-secret` so the server can run headless.

You cannot copy `enc:v2:os:` values into an ACP root. Instead, the desktop
server prepares a reusable file-backed pair under `~/.zcode/server/credentials/`.
The provisioning script copies that pair.

## Prerequisites

1. Log in once with the desktop instance you want to reuse:
   ```bash
   multi-instance zcode 2
   ```
2. Confirm the shared server prepared credentials:
   ```bash
   ls ~/.zcode/server/credentials/
   # credential-secret  credentials.json
   ```

## Provision an instance

The script is fully explicit: it does not infer state directories, instance
names, or provider settings.

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/2/.zcode \
  --provider bigmodel
```

- `--from` is a server root containing
  `credentials/{credentials.json,credential-secret}`.
- `--to` is the ACP data root (the `.zcode` directory).
- `--provider` selects the provider family (`bigmodel`, `zai`, ...). It is
  required because a credential file can contain several accounts; the token
  file itself does not say which one to use.

The script writes:

```text
<to>/server/credentials/credentials.json
<to>/server/credentials/credential-secret
<to>/v2/setting.json
```

`setting.json` only carries the provider selection. The vendor server fills in
its own defaults and uses its built-in provider table.

Options:

```bash
--provider-kind <kind>    default: individual-coding-plan
--provider-config <file>  optional provider_config.json to copy
--force                   replace an existing destination root
--dry-run                 print the plan without writing
```

## Verify

For a real multi-instance root, always drive it through `multi-instance` so the
server sees the same path the sandbox uses:

```bash
ZCODE_ACP_CMD='multi-instance zcode-acp-native 2 --acp' \
  python3 scripts/acp-smoke.py ~/.local/state/multi-instance/zcode-cli/2/.zcode
```

A healthy run looks like:

```text
initialize: ok ...
session/new: ok sessionId= sess_...
session/new: config options = ['mode', 'model', 'thought', 'plan']
session/new: model current = account:bigmodel-start-plan\GLM-5.3-Flash
session/prompt: ok {"stopReason": "end_turn"}
```

The same root is what WebMux uses:

```bash
multi-instance zcode-acp-native 2 --acp
```

Direct `python3 scripts/acp-smoke.py <root>` is only for scratch roots. A direct
launch against a `zcode-cli/*` root writes a host-path `install.json` and later
sandboxed launches fail with `ownership root mismatch`.

## Instances 3 and 4

Log in the matching desktop instance first, then run the same explicit command:

```bash
multi-instance zcode 3
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/3/.zcode \
  --provider bigmodel

multi-instance zcode 4
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/4/.zcode \
  --provider bigmodel
```

## Re-authenticate or refresh

The copied credential pair is a snapshot. After changing the account in the
desktop instance, re-run with `--force`:

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/2/.zcode \
  --provider bigmodel \
  --force
```

To sign the ACP root in directly instead of copying:

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.local/state/multi-instance/zcode-cli/2/.zcode/server
```

## Limits of copying

The copied pair is a snapshot of the source root's **active** tokens. A
credential file can also hold project-key entries for older accounts, but only
one access token per provider is active. If the source root later logs in a
different account of the same provider, re-running with `--force` switches the
instance to that newer account.

For a stable one-account-per-instance setup, sign each ACP root in directly:

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.local/state/multi-instance/zcode-cli/3/.zcode/server
```

Copying is best for duplicating the same account, not for pinning different
accounts.

## Notes

- Each instance owns its own `zcode-server` process and session store.
- The script never modifies the desktop instance or the global server root.
- If a root was started once with a host path (a direct `--server-root` test),
  delete `server/install.json` and `server/run/` before using it through
  `multi-instance`.
- Run the script from a normal user terminal. Inside a sandbox that mounts a
  tmpfs over `~/.local/state/multi-instance`, the real instance directories are
  hidden.
