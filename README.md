# zcode-acp-native

A native (Rust) ACP stdio bridge for a **running** [zcode-server]. It is
independent of the desktop app and of the Node `zcode-acp` fork: the bridge
only speaks ACP on stdin/stdout and the server's local WebSocket RPC.

```mermaid
flowchart TD
    client["WebMux / Zed / JetBrains / Martty"]
    bridge["zcode-acp-native"]
    server["zcode-server"]
    agent["zcode CLI agent<br/>(one per workspace)"]

    client -->|"ACP · NDJSON JSON-RPC over stdio"| bridge
    bridge -->|"WS /ws + Bearer ingress-token<br/>13-byte frames + VQL"| server
    server -->|"stdio"| agent
```

## Why a separate process

The server already owns the CLI agent, credentials, project index and session
store. The bridge is a protocol translator; it does not spawn `zcode` and does
not need a desktop client. That keeps one session store for WebMux, the TUI and
the desktop remote view.

## Server lifetime

Three modes, chosen automatically:

| Situation | Behavior |
|---|---|
| `zcode-server` is managed by the desktop (`service/` descriptor or `serviceRegistered`) and healthy | **attach only**, never stop |
| the same, but not running | refuse to start (unless `--take-over`) |
| no service descriptor, no server | start an **on-demand shared** server and stop it when the last bridge exits |
| custom root without a service descriptor | same refcounted lifecycle; the root is never treated as desktop-managed |

On-demand sharing is refcounted with `flock` on `run/acp-clients.lock`:

1. every bridge holds a shared lock for its whole life
2. the last one to exit upgrades to an exclusive lock and runs
   `zcode-server stop --server-root <root>`
3. a detached `reaper` (started with the server) performs the same cleanup if
   the last bridge was SIGKILLed
4. servers with `runningTaskCount > 0` are left alone

Coordination files live in `<root>/run/` (`acp-clients.lock`,
`acp-start.lock`, `acp-owner.json`). The vendor's `run/server.lock` and
`status.pid` are never used as process handles: `status.pid` is the core, not
the supervisor.

## Data root

`--server-root` is a **data** directory, never an executable location:

| Path | Purpose |
|---|---|
| `~/.zcode/server/` | default root; maps the data base back to `~/.zcode` |
| `run/` | `status.json`, `ingress-token`, locks |
| `credentials/` | per-root credentials |
| `releases/` | unused when the binary comes from the store |
| `install.json` | ownership marker |

Only `.../.zcode/server` makes zcode-server share `~/.zcode`'s credentials and
session store. Any other root is a separate account/state tree. The binary is
resolved from `--zcode-server`, `ZCODE_SERVER_BIN`, or `zcode-server` on PATH.

## Repository layout

The Rust code is a two-crate Cargo workspace:

```text
crates/zcode-server-client/   vendor RPC (VQL + WebSocket), lifecycle, platform adapters
crates/zcode-acp-native/      ACP adapter: session state, method dispatch, event translation
```

`zcode-server-client` owns everything about *how to talk to zcode-server*;
`zcode-acp-native` owns everything about *what ACP means*. This keeps the ACP
state machine independent of the vendor wire format.

## Build and run

```bash
cargo build --release
target/release/zcode-acp-native --zcode-server /path/to/zcode-server
```

With a desktop-managed server already running, no flags are needed:

```bash
zcode-acp-native
```

Separate accounts use separate roots:

```bash
zcode-acp-native --server-root ~/.zcode-acp/2/server
```

Log in once per root with `zcode-acp-native login --provider <id> --server-root <root>`.
See [docs/accounts.md](docs/accounts.md) for provisioning and copy limits.

## Nix

This repository is the canonical flake for the whole stack:

```bash
nix build .#zcode-acp-native .#zcode-server .#zcode-acp-tui
```

It exposes `zcode-acp-native`, `zcode-acp-tui`, `zcode-tui`, `zcode-server`,
`zcode-cli` and `zcode`, plus `overlays.default` and
`nixosModules.default`.

For NixOS, the module only installs the binaries and pins the server
path/root. It does **not** create a systemd unit; the on-demand lifecycle
belongs to the bridge.

```nix
modules.zcode-acp-native = {
  enable = true;
};
```

Full documentation is published at
<https://desktop-tools-which-may-be-useful.github.io/zcode-acp-native/> and
lives in [`docs/`](docs/); it is built with VitePress
(English default, Chinese under `/zh/`).

## ACP surface

Implemented: `initialize`, `session/new`, `session/load`, `session/resume`,
`session/list`, `session/close`, `session/prompt`, `session/cancel`,
`session/set_config_option` (model / thought / mode), and agent→client
`session/request_permission`, `elicitation/create`.

Not implemented: `session/fork`, image attachments, TUI. `AskUserQuestion`
maps to a single form question; complex multi-question forms are declined
rather than left hanging.

## Development

```bash
cargo test          # VQL/frame codec
cargo clippy
```

See [docs/design.md](docs/design.md) for the lifecycle rules and the verified
server protocol facts.

[zcode-server]: https://zcode.z.ai/
