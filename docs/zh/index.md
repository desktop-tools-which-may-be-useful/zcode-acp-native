# ZCode ACP Stack

本仓库打包 ZCode 的原生 ACP bridge，以及运行它所需的本地 `zcode-server`。

```text
WebMux / Zed / JetBrains / Martty
        │ ACP（stdio NDJSON JSON-RPC）
        ▼
zcode-acp-native
        │ WS /ws + Bearer ingress-token
        ▼
zcode-server  ──stdio──▶  zcode CLI agent
```

bridge 只做协议转换：它不启动 vendor CLI，也不依赖桌面客户端。它会 attach 到已运行的 server，或在非桌面管理的 root 上启动一个带引用计数的 server。

仓库包含 `zcode-acp-native`、`zcode-acp-tui`、`zcode-tui`、`zcode-server`、`zcode-cli`、`zcode`、Nix flake/module、通用 Linux 安装脚本和 Windows 打包脚本。

继续阅读：[快速开始](./quickstart.md) 或 [安装](./install.md)。
