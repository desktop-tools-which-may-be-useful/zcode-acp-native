# 概览

ZCode ACP Stack 让 ACP 客户端通过本地 [zcode-server](https://zcode.z.ai/) 驱动
ZCode agent，可以用桌面端，也可以完全不用。

## 为什么用它

- 继续用 WebMux、Zed、JetBrains 或 Martty，不需要改变工作流。
- 可以跑在服务器或无桌面环境，不需要桌面客户端。
- 多个账号并行使用，每个账号有独立的 root 和 session。
- server 按需启动，最后一个客户端退出后自动停止。
- 聊天和终端可以继续同一个会话。

## 工作方式

```mermaid
flowchart TD
    client["ACP 客户端<br/>WebMux · Zed · JetBrains · Martty"]
    bridge["zcode-acp-native"]
    server["zcode-server"]
    agent["zcode CLI agent"]

    client -->|"ACP · stdio NDJSON JSON-RPC"| bridge
    bridge -->|"WS /ws + Bearer ingress-token"| server
    server -->|"stdio"| agent
```

bridge 把 ACP 翻译成 server 的本地 WebSocket RPC。server 负责凭据、项目和
session；bridge 负责 ACP session 状态。

## 包含的包

- `zcode-acp-native` — Rust ACP stdio bridge
- `zcode-acp-tui` — 基于 Martty 的终端前端
- `zcode-server` — headless vendor server
- `zcode-tui` — 重新构建的 `@zcode/tui` bundle
- `zcode-cli` / `zcode` — 用于 provider 表格的上游资源

## 开始使用

- [安装](./install.md)
- [登录](./login.md)
- [使用](./usage.md)

技术细节见 [生命周期](./lifecycle.md) 和 [协议](./protocol.md)。
