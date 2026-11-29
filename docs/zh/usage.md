# 使用

先完成 [安装](./install.md) 和 [登录](./login.md)。

## 运行 bridge

`zcode-acp-native` 是 stdio ACP 进程，不是交互式界面。直接在终端运行会一直等
stdin 上的 JSON-RPC；通常由 ACP 客户端（WebMux、Zed、JetBrains 等）启动它。

默认 root：

```bash
zcode-acp-native
```

自定义 root：

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
```

指定 server 二进制：

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

## 终端 UI

`zcode-acp-tui` 是交互式 Martty 前端。

```bash
zcode-acp-tui
```

自定义 root：

```bash
zcode-acp-tui --server-root ~/.zcode-acp/1/server
```

wrapper 接受和 `zcode-acp-native` 相同的 `--server-root`、`--zcode-server`
参数。对应的环境变量（`ZCODE_ACP_SERVER_ROOT`、`ZCODE_SERVER_BIN`）也有效；
同时存在时命令行优先。

恢复会话：

```bash
zcode-acp-tui --server-root ~/.zcode-acp/1/server --resume <session-id>
```

给 ACP 客户端用的 agent 形式：

```bash
zcode-acp-tui --acp
```

resume 时 wrapper 会把 Martty 的第一个 `session/new` 改写成 `session/resume`，
使终端与客户端共享会话。

## ACP 客户端

WebMux 绑定：

```text
match:  zcode-acp-native
acp:    zcode-acp-native
resume: zcode-acp-tui --resume
```

非默认 root：

```text
acp:    zcode-acp-native --server-root ~/.zcode-acp/1/server
```

详见 [集成](./integrations.md)。

## 多个 root

一个 bridge 进程对应一个 root。要跑多个账号，就为每个 root 启动一个 bridge，
并让终端 UI 指向同一个 root。见 [多账号](./accounts.md)。
