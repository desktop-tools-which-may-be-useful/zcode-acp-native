# 安装

## Nix flake

```nix
{
  inputs.zcode-acp-native.url = "github:desktop-tools-which-may-be-useful/zcode-acp-native";
}
```

通过 overlay 使用：

```nix
nixpkgs.overlays = [ inputs.zcode-acp-native.overlays.default ];
environment.systemPackages = with pkgs; [ zcode-acp-native zcode-acp-tui zcode-server ];
```

或直接引用：

```nix
inputs.zcode-acp-native.packages.${system}.zcode-acp-native
```

支持的 Nix 系统：

- `x86_64-linux`、`aarch64-linux`：完整栈
- `x86_64-darwin`、`aarch64-darwin`：`zcode-acp-native`、`zcode-server`、`zcode-tui`

`zcode` / `zcode-cli` 仅支持 Linux，因为它们从桌面 AppImage 中提取。
`zcode-server` 是 unfree 包，需要在 `nixpkgs.config` 中显式允许。

macOS 独立 release 还包含 `zcode-acp-tui` 和 `martty`，见下方 [macOS](#macos)。

## NixOS 模块

导入 `inputs.zcode-acp-native.nixosModules.default` 并启用：

```nix
modules.zcode-acp-native = {
  enable = true;
  # package 默认值来自 overlay 或 flake input
};
```

| 选项 | 类型 | 说明 |
|---|---|---|
| `enable` | bool | 安装整套栈 |
| `package` | package | bridge 包 |
| `tuiPackage` | null \| package | Martty 前端 |
| `cliPackage` | null \| package | vendor `zcode-cli` |
| `serverPackage` | null \| package | `zcode-server` |
| `serverRoot` | null \| string | 数据根；默认 `$HOME/.zcode/server` |
| `takeOver` | bool | 允许在桌面托管的 root 上启动 |

模块只安装二进制，不创建 systemd unit；按需生命周期由 bridge 管理。

## 通用 Linux

在本仓库 checkout 中运行安装脚本：

```bash
ZCODE_ACP_VERSION=0.2.1 ./linux/install.sh
```

需要时指定 prefix：

```bash
ZCODE_ACP_VERSION=0.2.1 ./linux/install.sh --prefix /usr/local
```

默认安装到 `$HOME/.local/bin`。`linux/lib.sh` 把 `uname -m` 映射到 release
资源名，安装脚本在解压前会校验 `SHA256SUMS`。

release tarball 包含 `zcode-acp-native`、`zcode-acp-tui` 和 `martty`，安装脚本
会把三者都放进 `$BIN_DIR`。`zcode-server` 是单独的 asset，见
[zcode-server](#zcode-server)。

### 常驻 server（可选）

```bash
mkdir -p ~/.config/systemd/user
cp linux/systemd/zcode-server@.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now zcode-server@server
```

只有确实需要常驻 server root 时才启用。bridge 默认按需启动。

## macOS

在本仓库 checkout 中，Apple Silicon 和 Intel 使用同一个安装脚本：

```bash
ZCODE_ACP_VERSION=0.2.1 ./macos/install.sh
```

自定义 prefix：

```bash
ZCODE_ACP_VERSION=0.2.1 ./macos/install.sh --prefix /usr/local
```

tarball 包含 `zcode-acp-native`、`zcode-acp-tui` 和 `martty`，默认安装到
`$HOME/.local/bin`。二进制没有 notarize；如果 macOS 拦截，在“系统设置 >
隐私与安全性”中允许。

## zcode-server

每个 release 都会发布带好 provider 表的 vendor server：

```bash
ZCODE_ACP_VERSION=0.2.1
curl -LO "https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native/releases/download/v${ZCODE_ACP_VERSION}/zcode-server-x86_64-linux.tar.gz"
tar -xzf zcode-server-x86_64-linux.tar.gz
export ZCODE_SERVER_BIN="$PWD/zcode-server-x86_64-linux/bin/zcode"
```

其他平台把 asset 换成 `aarch64-linux`、`x86_64-macos` 或 `aarch64-macos`。
归档里包含 `runtime/provider/zcode-builtin.json`；没有它，vendor server 找不到
provider 表。`ZCODE_SERVER_BIN` 只选择可执行文件；`--server-root` 生命周期仍由
bridge 管理。

## Windows

厂商提供 Windows 桌面端，但没有独立的 `zcode-server` 归档。Windows 使用原生
`zcode-acp-native` / `zcode-acp-tui`，本地 server 来自 WSL2 或桌面端自带的
runtime。

x86_64 zip 包含 `zcode-acp-native`、TUI wrapper 和 `martty.exe`。arm64 zip 只有
native；需要配合外部 ACP 客户端或已有的 Martty。

### Scoop

```powershell
scoop bucket add scoop-air https://github.com/desktop-tools-which-may-be-useful/scoop-air
scoop install zcode-acp-native
```

### PowerShell 安装器

在仓库 checkout 中：

```powershell
./windows/install.ps1 -Version 0.2.1
```

安装器会校验 release checksum，并把 shim 加入用户 PATH。

### 终端前端

`zcode-acp-tui.ps1` 对应 POSIX wrapper，支持 `login`、`--acp`、`--resume <id>`
以及通过 Martty Windows 二进制启动 TUI。和 POSIX wrapper 一样，它接受
`--server-root` 和 `--zcode-server`（放在子命令前），命令行优先于环境变量。

### 本地 server

`windows/wsl-server.ps1` 在 WSL2 中启动 `zcode-server`，Windows 端 bridge 通过
localhost attach。`windows/register-server-task.ps1` 把该 helper 注册为当前用户的
登录任务。

如果桌面端自带的 server 支持 `serve --supervisor --server-root`，也可以把
`ZCODE_SERVER_BIN` 指向它。

卸载说明见 [卸载](./uninstall.md)。
