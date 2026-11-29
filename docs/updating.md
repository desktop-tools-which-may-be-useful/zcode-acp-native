# Updating

## Nix flake

If this repo is a flake input of your system flake:

```bash
nix flake update zcode-acp-native
sudo nixos-rebuild switch --flake .#<host>
```

With `nix profile`:

```bash
nix profile upgrade '.*zcode-acp-native.*'
```

## Scoop (Windows)

```powershell
scoop update
scoop update zcode-acp-native
```

The first line refreshes the bucket; the second updates this package.

## Generic Linux

Re-run the installer with the release version you want:

```bash
ZCODE_ACP_VERSION=<version> ./linux/install.sh
```

The installer fetches the matching release tarball and replaces the binaries in
`$HOME/.local/bin`.

## macOS

Re-run the installer with the new version:

```bash
ZCODE_ACP_VERSION=<version> ./macos/install.sh
```

## Windows installer

Download the new release zip and run the installer described in
[Install](./install.md#windows). It verifies the checksum and replaces the shims
in `%LOCALAPPDATA%\Programs\zcode-acp-native`.

## zcode-server

Download the new `zcode-server-*` tarball and point `ZCODE_SERVER_BIN` at the new
`bin/zcode`. The data root is unchanged.

## Uninstall

See [Uninstall](./uninstall.md).

## Maintainer: source pins

`nix/sources.nix` is the single source of truth for the ZCode desktop AppImage
and server archive versions and hashes.

Run manually:

```bash
python3 nix/updates/update.py
```

Environment overrides:

- `ZCODE_UPDATE_FORCE_VERSION` — pin a version
- `ZCODE_CDN_BASE` — alternate CDN root
- `ZCODE_UPDATE_DRY_RUN=1` — validate without writing
- `ZCODE_UPDATE_SOURCES` — override the sources file path

The GitHub Actions `Update ZCode sources` workflow runs weekly and opens a PR
when `sources.nix` changes. `nix flake update` remains separate for nixpkgs and
other flake inputs.
