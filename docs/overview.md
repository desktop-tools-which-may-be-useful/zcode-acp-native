# Overview

This repository packages the native ACP bridge for ZCode and everything needed to run it with a local [zcode-server](https://zcode.z.ai/).

The stack has three active layers:

```text
WebMux / Zed / JetBrains / Martty
        │ ACP (NDJSON JSON-RPC over stdio)
        ▼
zcode-acp-native
        │ WS /ws + Bearer ingress-token
        ▼
zcode-server  ──stdio──▶  zcode CLI agent
```

The bridge is a protocol translator. It does not spawn the vendor CLI itself and does not need a desktop client. It attaches to a running server, or starts a refcounted on-demand server when the root is not desktop-managed.

## What is in this repo

- `zcode-acp-native` — Rust ACP stdio bridge
- `zcode-acp-tui` — Martty-based terminal front end
- `zcode-tui` — rebuilt `@zcode/tui` bundle
- `zcode-server` — headless vendor server derivation
- `zcode-cli` / `zcode` — upstream assets used for the provider table
- Nix flake packages, overlay and NixOS module
- Generic Linux installer and Windows packaging helpers

## Repository layout

The Rust implementation is split into two crates:

```text
crates/zcode-server-client/   vendor RPC (VQL + WebSocket), lifecycle, platform adapters
crates/zcode-acp-native/      ACP adapter: session state, method dispatch, event translation
```

The first crate answers "how do we talk to zcode-server"; the second answers
"how do we expose that as ACP".

Continue with [Install](./install.md), [Login](./login.md) or
[Usage](./usage.md).
