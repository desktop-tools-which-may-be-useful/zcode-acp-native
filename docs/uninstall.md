# Uninstall

Uninstalling removes the installed programs. Account data is left in place; see
[Data](#data).

## Nix flake

Remove the packages from `environment.systemPackages`, or uninstall them from a
profile:

```bash
nix profile remove zcode-acp-native
```

Then rebuild your system or profile.

## NixOS module

Set `modules.zcode-acp-native.enable = false` (or remove the import) and run
`nixos-rebuild switch`.

## Scoop

```powershell
scoop uninstall zcode-acp-native
```

If you added the bucket only for this package:

```powershell
scoop bucket rm scoop-air
```

## Generic Linux

```bash
./linux/install.sh --uninstall
```

With a custom prefix, pass the same prefix:

```bash
./linux/install.sh --prefix /usr/local --uninstall
```

## macOS

```bash
./macos/install.sh --uninstall
```

With a custom prefix, pass the same prefix.

## Windows

```powershell
./windows/install.ps1 -Uninstall
```

## Server

The `zcode-server-*` tarball is a directory, not an installed package. Remove the
extracted directory. Account data under its `--server-root` is separate; see
[Data](#data).

## Data

Uninstalling removes binaries only. Account data stays under `~/.zcode`, and any
custom roots (for example `~/.zcode-acp`) are left untouched. Delete those
directories manually if you want a clean removal.
