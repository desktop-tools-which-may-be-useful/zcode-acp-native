# 概览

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

## 仓库内容

- `zcode-acp-native` — Rust ACP stdio bridge
- `zcode-acp-tui` — 基于 Martty 的终端前端
- `zcode-tui` — 重新构建的 `@zcode/tui` bundle
- `zcode-server` — headless vendor server derivation
- `zcode-cli` / `zcode` — 用于 provider 表格的上游资源
- Nix flake packages、overlay 与 NixOS 模块
- 通用 Linux 安装脚本与 Windows 打包脚本

## 仓库结构

Rust 实现拆成两个 crate：

```text
crates/zcode-server-client/   vendor RPC（VQL + WebSocket）、生命周期、平台适配
crates/zcode-acp-native/      ACP adapter：session 状态、方法分发、事件翻译
```

前者负责"如何和 zcode-server 通信"，后者负责"如何把它暴露成 ACP"。

继续阅读：[安装](./install.md)、[登录](./login.md) 或 [使用](./usage.md)。
