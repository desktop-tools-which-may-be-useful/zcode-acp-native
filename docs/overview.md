# Overview

ZCode ACP Stack lets ACP clients drive ZCode agents through a local
[zcode-server](https://zcode.z.ai/), with or without the desktop app.

## Why use it

- Use WebMux, Zed, JetBrains or Martty without changing your workflow.
- Run it on a server or headless machine; no desktop client is required.
- Keep several accounts side by side, each with its own root and sessions.
- Let the server start on demand and stop after the last client leaves.
- Continue the same conversation in chat and in the terminal.

## How it works

```mermaid
flowchart TD
    client["ACP client<br/>WebMux · Zed · JetBrains · Martty"]
    bridge["zcode-acp-native"]
    server["zcode-server"]
    agent["zcode CLI agent"]

    client -->|"ACP · NDJSON JSON-RPC over stdio"| bridge
    bridge -->|"WS /ws + Bearer ingress-token"| server
    server -->|"stdio"| agent
```

The bridge translates ACP to the server's local WebSocket RPC. The server owns
credentials, projects and sessions; the bridge owns ACP session state.

## Packages

- `zcode-acp-native` — Rust ACP stdio bridge
- `zcode-acp-tui` — Martty-based terminal front end
- `zcode-server` — headless vendor server
- `zcode-tui` — rebuilt `@zcode/tui` bundle
- `zcode-cli` / `zcode` — upstream assets used for the provider table

## Get started

- [Install](./install.md)
- [Login](./login.md)
- [Usage](./usage.md)

Technical details live in [Design notes](./design.md), [Lifecycle](./lifecycle.md)
and [Protocol](./protocol.md).
