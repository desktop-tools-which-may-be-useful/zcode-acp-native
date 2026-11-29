# 更新

## Nix flake

如果本仓库是你系统 flake 的 input：

```bash
nix flake update zcode-acp-native
sudo nixos-rebuild switch --flake .#<host>
```

使用 `nix profile`：

```bash
nix profile upgrade '.*zcode-acp-native.*'
```

## Scoop（Windows）

```powershell
scoop update
scoop update zcode-acp-native
```

第一条刷新 bucket，第二条更新本包。

## 通用 Linux

用目标版本重新运行安装脚本：

```bash
ZCODE_ACP_VERSION=<version> ./linux/install.sh
```

安装脚本会下载对应 release 的 tarball，并替换 `$HOME/.local/bin` 下的二进制。

## Windows 安装器

下载新的 release zip，按 [安装](./install.md#windows) 的说明运行安装器。它会校验
checksum，并替换 `%LOCALAPPDATA%\Programs\zcode-acp-native` 下的 shim。

## 卸载

见 [安装 → 卸载](./install.md#卸载)。

## 维护者：源码 pin

`nix/sources.nix` 是 ZCode 桌面 AppImage 与 server 归档版本/哈希的唯一来源。

手动运行：

```bash
python3 nix/updates/update.py
```

环境变量：

- `ZCODE_UPDATE_FORCE_VERSION`：强制版本
- `ZCODE_CDN_BASE`：备用 CDN 根地址
- `ZCODE_UPDATE_DRY_RUN=1`：只检查不写入
- `ZCODE_UPDATE_SOURCES`：覆盖 sources 文件路径

GitHub Actions 的 `Update ZCode sources` workflow 每周运行，并在 `sources.nix`
变化时创建 PR。`nix flake update` 单独用于更新 nixpkgs 等 flake 输入。
