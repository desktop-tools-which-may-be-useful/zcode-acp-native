# Install

## Nix flake

```nix
{
  inputs.zcode-acp-native.url = "github:desktop-tools-which-may-be-useful/zcode-acp-native";
}
```

Consume packages through the overlay:

```nix
nixpkgs.overlays = [ inputs.zcode-acp-native.overlays.default ];
environment.systemPackages = with pkgs; [ zcode-acp-native zcode-acp-tui zcode-server ];
```

or pin them directly:

```nix
inputs.zcode-acp-native.packages.${system}.zcode-acp-native
```

Supported Nix systems:

- `x86_64-linux`, `aarch64-linux`: full stack
- `x86_64-darwin`, `aarch64-darwin`: `zcode-acp-native`, `zcode-server`, `zcode-tui`

`zcode` / `zcode-cli` are Linux-only because they are extracted from the desktop AppImage. `zcode-server` has an unfree license; allow it explicitly in `nixpkgs.config`.

## Generic Linux

Download a release tarball and run the installer:

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh
```

By default binaries are installed under `$HOME/.local/bin`.

## Windows

See [Windows](./windows.md). The Windows installer downloads the release zip, verifies the checksum and installs shims into `%LOCALAPPDATA%\Programs\zcode-acp-native`.
