# Server lifecycle

The bridge and the server have distinct lifetimes. The server owns credentials, projects and sessions; the bridge is a short-lived protocol client.

## Modes

| Situation | Behavior |
|---|---|
| Desktop-managed server is healthy | attach only, never stop it |
| Desktop-managed server is down | refuse unless `--take-over` |
| No service descriptor and no server | start an on-demand server |
| Instance-local root | same refcounted lifecycle; no service descriptor is present |

## Refcounting

Every bridge holds a shared lock on `run/acp-clients.lock`. When the last bridge exits it upgrades to an exclusive lock and runs `zcode-server stop --server-root <root>`. A detached `reaper` performs the same cleanup if the last bridge is killed.

The bridge never uses the vendor `run/server.lock` as a process handle: `status.json`'s `pid` is the core process, not the supervisor.

## Coordination files

```text
<root>/run/status.json
<root>/run/ingress-token
<root>/run/acp-clients.lock
<root>/run/acp-start.lock
<root>/run/acp-owner.json
```

See [Protocol](./protocol.md) for the ACP methods implemented by the bridge.
