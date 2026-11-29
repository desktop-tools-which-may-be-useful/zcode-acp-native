---
layout: home

hero:
  name: ZCode ACP Stack
  text: One bridge for every ACP client
  tagline: Attach WebMux, Zed, JetBrains or Martty to a local zcode-server — no desktop client required.
  actions:
    - theme: brand
      text: Install
      link: /install
    - theme: alt
      text: Usage
      link: /usage
    - theme: alt
      text: Architecture
      link: /overview

features:
  - title: Standard ACP
    details: Speaks NDJSON JSON-RPC over stdio. Works with any ACP client, including WebMux, Zed, JetBrains and Martty.
    link: /protocol
    linkText: Protocol reference
  - title: Two clean layers
    details: zcode-server-client owns vendor VQL and WebSocket calls; zcode-acp-native owns session state, method dispatch and event translation.
    link: /overview
    linkText: See the layout
  - title: Refcounted lifecycle
    details: Attaches to a desktop-managed server, or starts one on demand with flock-based refcounting and a detached reaper.
    link: /lifecycle
    linkText: How lifecycle works
  - title: Per-root login
    details: Independent OAuth per server root, with file-backed credential secrets shared with the server.
    link: /login
    linkText: Log in
  - title: Packaged everywhere
    details: Nix flake, overlay and NixOS module, generic Linux installer, Windows assets and a Scoop bucket.
    link: /install
    linkText: Pick an install path
  - title: Bilingual docs
    details: English and Chinese, published to GitHub Pages. Switch languages from the navbar.
---
