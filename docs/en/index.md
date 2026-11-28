# ZCode ACP Stack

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

Continue with [Quickstart](./quickstart.md) or [Install](./install.md).
