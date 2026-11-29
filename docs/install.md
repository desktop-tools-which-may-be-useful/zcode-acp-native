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

Download a release tarball and run the installer:

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh
```

Choose a prefix if needed:

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh --prefix /usr/local
```

By default binaries go under `$HOME/.local/bin`. `linux/lib.sh` maps `uname -m`
to the release asset name, and the installer verifies `SHA256SUMS` before
extracting.

The release tarball contains `zcode-acp-native` only. Use Nix for
`zcode-acp-tui` and `zcode-server`, or build them from source.

### Persistent server (optional)

```bash
mkdir -p ~/.config/systemd/user
cp linux/systemd/zcode-server@.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now zcode-server@server
```

Only do this if you want a persistent server root. The bridge normally starts
one on demand.

## Windows

The vendor publishes a Windows desktop app but no standalone `zcode-server`
archive. Windows uses native `zcode-acp-native` / `zcode-acp-tui` plus a local
server from WSL2 or the desktop app's bundled runtime.

### Scoop

```powershell
scoop bucket add scoop-air https://github.com/desktop-tools-which-may-be-useful/scoop-air
scoop install zcode-acp-native
```

### PowerShell installer

```powershell
./windows/install.ps1 -Version 0.1.0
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

## Uninstall

### Nix flake

Remove the packages from `environment.systemPackages`, or uninstall them from a
profile:

```bash
nix profile remove zcode-acp-native
```

Then rebuild your system or profile.

### NixOS module

Set `modules.zcode-acp-native.enable = false` (or remove the import) and run
`nixos-rebuild switch`.

### Scoop

```powershell
scoop uninstall zcode-acp-native
```

If you added the bucket only for this package:

```powershell
scoop bucket rm scoop-air
```

### Generic Linux

```bash
./linux/install.sh --uninstall
```

With a custom prefix, pass the same prefix:

```bash
./linux/install.sh --prefix /usr/local --uninstall
```

### Windows

```powershell
./windows/install.ps1 -Uninstall
```

### Data

Uninstalling removes binaries only. Account data stays under `~/.zcode`, and any
custom roots (for example `~/.zcode-acp`) are left untouched. Delete those
directories manually if you want a clean removal.
