# 卸载

卸载只移除已安装的程序。账号数据会保留，见 [数据](#数据)。

## Nix flake

从 `environment.systemPackages` 移除相关包，或用 profile 卸载：

```bash
nix profile remove zcode-acp-native
```

然后重新构建系统或 profile。

## NixOS 模块

设置 `modules.zcode-acp-native.enable = false`（或移除 import），再运行
`nixos-rebuild switch`。

## Scoop

```powershell
scoop uninstall zcode-acp-native
```

如果这个 bucket 只为该包添加：

```powershell
scoop bucket rm scoop-air
```

## 通用 Linux

```bash
./linux/install.sh --uninstall
```

自定义 prefix 时传入同一个 prefix：

```bash
./linux/install.sh --prefix /usr/local --uninstall
```

## macOS

```bash
./macos/install.sh --uninstall
```

自定义 prefix 时传入同一个 prefix。

## Windows

```powershell
./windows/install.ps1 -Uninstall
```

## server

`zcode-server-*` tarball 是一个目录，不是安装包；直接删除解压后的目录即可。
它 `--server-root` 下的账号数据是独立的，见 [数据](#数据)。

## 数据

卸载只删除二进制。账号数据仍在 `~/.zcode`，自定义 root（例如 `~/.zcode-acp`）
也不会被删除。需要彻底清理时手动删除这些目录。
