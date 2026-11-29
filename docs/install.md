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

Supported systems:

- `x86_64-linux`, `aarch64-linux`: full stack
- `x86_64-darwin`, `aarch64-darwin`: `zcode-acp-native`, `zcode-server`, `zcode-tui`

`zcode` / `zcode-cli` are Linux-only because they are extracted from the desktop
AppImage. `zcode-server` has an unfree license; allow it explicitly in
`nixpkgs.config`.

The standalone macOS release also ships `zcode-acp-tui` and `martty`; see
[macOS](#macos) below.

## NixOS module

Import `inputs.zcode-acp-native.nixosModules.default` and enable:

```nix
modules.zcode-acp-native = {
  enable = true;
  # package defaults come from the overlay or the flake input
};
```

| Option | Type | Description |
|---|---|---|
| `enable` | bool | install the stack |
| `package` | package | bridge package |
| `tuiPackage` | null \| package | Martty front end |
| `cliPackage` | null \| package | vendor `zcode-cli` |
| `serverPackage` | null \| package | `zcode-server` |
| `serverRoot` | null \| string | data root; default `$HOME/.zcode/server` |
| `takeOver` | bool | allow starting in a desktop-owned root |

The module installs binaries only. It creates no systemd unit; the bridge owns
the on-demand lifecycle.

## Generic Linux

From a checkout of this repository, run the installer:

```bash
ZCODE_ACP_VERSION=0.2.2 ./linux/install.sh
```

Choose a prefix if needed:

```bash
ZCODE_ACP_VERSION=0.2.2 ./linux/install.sh --prefix /usr/local
```

By default binaries go under `$HOME/.local/bin`. `linux/lib.sh` maps `uname -m`
to the release asset name, and the installer verifies `SHA256SUMS` before
extracting.

The release tarball contains `zcode-acp-native`, `zcode-acp-tui` and `martty`;
the installer puts all three in `$BIN_DIR`. `zcode-server` is a separate asset,
see [zcode-server](#zcode-server).

### Persistent server (optional)

```bash
mkdir -p ~/.config/systemd/user
cp linux/systemd/zcode-server@.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now zcode-server@server
```

Only do this if you want a persistent server root. The bridge normally starts
one on demand.

## macOS

From a checkout of this repository, the Apple Silicon and Intel installers
behave the same:

```bash
ZCODE_ACP_VERSION=0.2.2 ./macos/install.sh
```

Custom prefix:

```bash
ZCODE_ACP_VERSION=0.2.2 ./macos/install.sh --prefix /usr/local
```

The tarball contains `zcode-acp-native`, `zcode-acp-tui` and `martty`. Binaries
are installed under `$HOME/.local/bin` by default. They are not notarized; if
macOS blocks one, allow it in System Settings > Privacy & Security.

## zcode-server

Each release publishes the vendor server runtime with the provider table already
in place:

```bash
ZCODE_ACP_VERSION=0.2.2
curl -LO "https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native/releases/download/v${ZCODE_ACP_VERSION}/zcode-server-x86_64-linux.tar.gz"
tar -xzf zcode-server-x86_64-linux.tar.gz
export ZCODE_SERVER_BIN="$PWD/zcode-server-x86_64-linux/bin/zcode"
```

Use `aarch64-linux`, `x86_64-macos` or `aarch64-macos` for the other platforms.
The archive includes `runtime/provider/zcode-builtin.json`; without it the
vendor server cannot locate its provider table. `ZCODE_SERVER_BIN` only selects
the executable; the bridge still owns the `--server-root` lifecycle.

## Windows

The vendor publishes a Windows desktop app but no standalone `zcode-server`
archive. Windows uses native `zcode-acp-native` / `zcode-acp-tui` plus a local
server from WSL2 or the desktop app's bundled runtime.

The x86_64 zip includes `zcode-acp-native`, the TUI wrapper and `martty.exe`.
The arm64 zip is native-only; use it with an external ACP client or an existing
Martty install.

### Scoop

```powershell
scoop bucket add scoop-air https://github.com/desktop-tools-which-may-be-useful/scoop-air
scoop install zcode-acp-native
```

### PowerShell installer

From a checkout of this repository:

```powershell
./windows/install.ps1 -Version 0.2.2
```

The installer verifies the release checksum and adds shims to the user PATH.

### Terminal front end

`zcode-acp-tui.ps1` mirrors the POSIX wrapper. It supports `login`, `--acp`,
`--resume <id>` and a fresh TUI launch through Martty's Windows binary. Like the
POSIX wrapper, it accepts `--server-root` and `--zcode-server` before the
subcommand; command-line values win over the environment.

### Local server

`windows/wsl-server.ps1` starts `zcode-server` inside WSL2 and the Windows
bridge attaches over localhost. `windows/register-server-task.ps1` registers that
helper as a per-user logon task.

If the desktop app's bundled server exposes `serve --supervisor --server-root`,
point `ZCODE_SERVER_BIN` at it instead.

To remove an installation, see [Uninstall](./uninstall.md).
