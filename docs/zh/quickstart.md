# 快速开始

## Nix

```bash
nix build .#zcode-acp-native .#zcode-server .#zcode-acp-tui
```

`zcode-acp-native` 是 stdio ACP 进程，不是交互式界面。直接在终端运行会一直等
stdin 上的 JSON-RPC；通常由 ACP 客户端（WebMux、Zed、JetBrains 等）启动它。
指定 PATH 中的 server：

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

如果桌面管理的 server 已在运行，不需要参数：

```bash
zcode-acp-native
```

使用自定义 root 时，指向它的 server 目录：

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
```

## 登录 root

```bash
zcode-acp-native login --provider zai_cn
```

不带 `--provider` 运行会列出可用 provider。命令打开浏览器并完成 OAuth 轮询，然后把 token 写入该 root 的 `credentials/` 目录。自定义 root、桌面托管 server 和重新登录的触发条件见 [登录](./login.md)。

## 终端 UI

`zcode-acp-tui` 是交互式 Martty 前端。使用默认 root：

```bash
zcode-acp-tui
```

使用自定义 root 时，通过 `ZCODE_ACP_SERVER_ROOT` 让子 agent 使用它：

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/1/server" zcode-acp-tui
```

同一个 wrapper 也提供 agent 和 resume 形式：

```bash
zcode-acp-tui --acp                    # 给 ACP 客户端用的 stdio agent
zcode-acp-tui --resume <session-id>    # 在 Martty 中重新打开会话
```

resume 时 wrapper 会把 Martty 的第一个 `session/new` 改写成 `session/resume`，使终端与 WebMux 共享会话。
