# Linux 打包

Nix 用户优先使用 flake。其他发行版可以使用 release tarball：

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh --prefix /usr/local
```

`linux/lib.sh` 根据 `uname -m` 选择 release asset；安装脚本会先校验 `SHA256SUMS`。

## 持久 server

仓库提供 user systemd 模板：

```bash
mkdir -p ~/.config/systemd/user
cp linux/systemd/zcode-server@.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now zcode-server@server
```

只有确实需要常驻 server 时才启用；通常 bridge 会按需启动。
