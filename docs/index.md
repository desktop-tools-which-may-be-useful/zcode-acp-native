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
      text: Technical
      link: /protocol

features:
  - title: Use your existing client
    details: Works with WebMux, Zed, JetBrains and Martty over standard ACP — no new editor or chat UI to learn.
    link: /integrations
    linkText: See integrations
  - title: No desktop app required
    details: Run the bridge on a server or headless machine; it attaches to a local zcode-server or starts one on demand.
    link: /usage
    linkText: Run it headless
  - title: Multiple accounts, isolated
    details: Give each account its own root, credentials and session store, and run them side by side.
    link: /accounts
    linkText: Set up multiple accounts
  - title: Zero-maintenance server
    details: The server starts when the first client connects and stops after the last one leaves, with a reaper for crashes.
    link: /lifecycle
    linkText: How it cleans up
  - title: Chat and terminal share sessions
    details: Continue the same conversation in WebMux or in the Martty terminal; history is replayed on resume.
    link: /usage
    linkText: Open the terminal UI
  - title: Install your way
    details: Nix flake, NixOS module, Scoop, generic Linux installer or Windows installer.
    link: /install
    linkText: Choose an install path
---
