# Design and verified protocol notes

This file records why the bridge is shaped this way and which zcode-server
behaviors were verified against 4.0.0. It is deliberately independent of the
Node fork.

## Architecture

```mermaid
flowchart TD
    client["ACP client<br/>WebMux · Zed · JetBrains · Martty"]

    subgraph workspace["Rust workspace"]
        adapter["zcode-acp-native<br/>ACP session state · dispatch · events"]
        rpc["zcode-server-client<br/>VQL · WebSocket RPC · lifecycle"]
    end

    server["zcode-server"]
    agent["zcode CLI agent"]

    client -->|"ACP · NDJSON JSON-RPC over stdio"| adapter
    adapter --> rpc
    rpc -->|"WS /ws + Bearer ingress-token"| server
    server -->|"stdio"| agent
```

The Rust workspace has two crates:

- `zcode-server-client` — VQL, WebSocket RPC, server lifecycle, platform adapters
- `zcode-acp-native` — ACP session state, method dispatch, event translation

`zcode-server-client` answers "how do we talk to zcode-server"; `zcode-acp-native`
answers "how do we expose that as ACP".

## Root semantics

`zcode-server` resolves a layout from `--server-root`:

- `run/` — `status.json`, `ingress-token`, `server.lock`, `control.sock`
- `credentials/` — per-root credential store
- `releases/` — only used by the vendor self-updater

`inferDataBaseDir(root)` returns `<base>/.zcode` **only** when the root is
`<base>/.zcode/server`; otherwise the root itself is the data base. That means:

- default `~/.zcode/server` shares credentials and the CLI session DB with the
  desktop/TUI
- a different root is a different account/state tree and needs
  `--prepare-credentials` or a matching `ZCODE_CREDENTIAL_SECRET_FILE`

Verified: starting the store binary with `--server-root /tmp/zs-clean`
looked for credentials at `/tmp/zs-clean/.zcode/v2`.

The executable is never taken from `<root>/bin/zcode`; that is the vendor's
self-installed shim. The bridge uses `--zcode-server` / `ZCODE_SERVER_BIN` /
PATH.

## Ownership

A root is **service-owned** when any of these is true:

- `run/status.json` has `serviceRegistered: true`
- `service/*.service`, `*.plist`, or `*.json` exists
- the lock holder's cmdline contains `--service-entry`

A service-owned root is attach-only. If it is not running the bridge fails
fast with the unit path, rather than stealing the root from the desktop. This
also avoids:

- desktop service start failing on `run/server.lock`
- update/restart handoff fighting a foreign supervisor
- stopping a server the desktop still uses

`--take-over` is the explicit escape hatch and marks the new server as
on-demand so it can be stopped later.

## On-demand refcounting

Coordination files are under `<root>/run/`:

```text
acp-clients.lock   shared by every bridge for its whole life
acp-start.lock     exclusive during start/stop
acp-owner.json     {"mode":"ondemand","supervisorPid":…}
```

Startup:

1. `LOCK_SH acp-clients.lock`
2. `LOCK_EX acp-start.lock`
3. health check (`status.state == ready`, pid alive, `/api/server-info`
   protocolVersion 1)
4. if absent: spawn `zcode-server serve --supervisor --server-root <root>`,
   wait for readiness, write owner
5. release `acp-start.lock`

Exit:

1. release the shared lock
2. `LOCK_EX|LOCK_NB acp-clients.lock`
3. if it fails, another bridge is alive: do nothing
4. if it succeeds: check owner + `runningTaskCount`; run
   `zcode-server stop --server-root <root>`

The locking sequence is crash-safe for counting: the kernel releases a dead
process's lock, and a newcomer either blocks the last bridge's upgrade or
restarts the server after shutdown.

## Reaper

A shared lock cannot run cleanup after `SIGKILL`. When an on-demand server is
started, the bridge spawns `zcode-acp-native reaper --server-root <root>` in a
new session. It polls the exclusive acquire every second; once it succeeds,
there are no bridges left, so it stops an on-demand server and exits.

The reaper never holds the shared lock and is safe to duplicate.

If the server still has `runningTaskCount > 0`, the reaper waits instead of
interrupting automation/background work.

## Private roots

A root without a desktop service descriptor is private: the bridge starts an
on-demand server for that root instead of attaching to a desktop-managed one.

- the server is a child in its own session/process group
- several bridges (chat + terminal) on the same root share one server; the
  detached reaper cleans up after the last one exits or is SIGKILLed
- the shared lock and reaper live on this root; the bridge never attaches to
  another root's server

Different roots can still see a server listening on `127.0.0.1`. The bridge
never scans ports; it reads only the selected root's `run/status.json`.

On exit: graceful `zcode-server stop`, then group `SIGTERM`/`SIGKILL`.

## Desktop coexistence

When the desktop server is healthy the bridge attaches and never stops it.
ACP sessions are visible in the desktop remote project view because both use
the same server-side project/session store.

If the desktop server is installed but stopped, the bridge refuses to take the
root by default. Starting an on-demand server there would make the desktop
service fail on the lock and would fight its update/restart flow.

## Protocol facts used by the bridge

- Request body: `[100, id, channel, method]` + VQL **array** of positional
  args (`handler.apply(handler, args)`).
- Subscribe: `[102, id, channel, event]` + one object (not an array); no
  acknowledgement. `[204]`/`[205]` carry data/error; `[103]` unsubscribes.
- Subscribe arg needs `deliveryKind: "desktop-continuous"`; without it the
  server silently drops the subscription.
- Service methods are unprefixed: `createSession`, `sendPrompt`,
  `listSessions`, `readSession`, `readSessionMessages`, `resumeSession`,
  `closeSession`, `setModel`, `setThoughtLevel`, `setMode`,
  `getSessionLifecycle`, `ensureSessionReady`, `stopSessionRuntime`.
- `session/create` requires a `projectId`; the bridge registers the cwd with
  `project.saveProject` when missing.
- Permission/user-input requests arrive as `permission.request` /
  `userInput.request` session events, not JSON-RPC. Answers go through
  `zcode-task.respondPermission` / `respondElicitation`.
- Tool events: `kind=scheduled` → `tool_call`; `kind=started` →
  `in_progress`; `kind=result` → completed/failed with `result.content`.
- `status.pid` is the core; `run/server.lock` holds the supervisor pid.
