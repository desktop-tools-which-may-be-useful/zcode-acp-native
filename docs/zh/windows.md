# Windows 打包

vendor 目前提供 Windows 桌面 App，但没有独立的 `zcode-server` 归档。Windows 支持分两层：

1. 原生 Windows `zcode-acp-native` 和 `zcode-acp-tui`
2. 本地 server 来自桌面 App 内置运行时或 WSL2

## 安装

```powershell
./windows/install.ps1 -Version 0.1.0
```

安装器校验 release 校验和并把 shim 加入用户 PATH。

## 终端前端

`zcode-acp-tui.ps1` 与 POSIX wrapper 行为一致，支持 `login`、`--acp`、`--resume <id>` 和直接启动 Martty。

## 本地 server

`windows/wsl-server.ps1` 在 WSL2 中启动 `zcode-server`，Windows bridge 通过 localhost attach。`windows/register-server-task.ps1` 可注册为每用户登录任务。
