# Linux packaging

The flake is the preferred Nix-based path. For other distributions, use the release tarball.

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh --prefix /usr/local
```

`linux/lib.sh` maps `uname -m` to the release asset name. The installer verifies `SHA256SUMS` before extracting.

## Persistent server

A user systemd template is provided:

```bash
mkdir -p ~/.config/systemd/user
cp linux/systemd/zcode-server@.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now zcode-server@server
```

Do not enable this unless you want a persistent server root. The bridge normally starts one on demand.
