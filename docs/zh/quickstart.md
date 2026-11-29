# 快速开始

## Nix

```bash
nix build .#zcode-acp-native .#zcode-server .#zcode-acp-tui
```

运行 bridge：

```bash
zcode-acp-native --zcode-server /path/to/zcode-server
```

如果桌面管理的 server 已在运行，不需要参数：

```bash
zcode-acp-native
```

## 登录 root

```bash
zcode-acp-native login --provider zai_cn
```

不带 `--provider` 运行会列出可用 provider。命令打开浏览器并完成 OAuth 轮询，然后把 token 写入该 root 的 `credentials/` 目录。自定义 root、桌面托管 server 和重新登录的触发条件见 [登录](./login.md)。

## 混合终端 UI

```bash
zcode-acp-tui --acp
zcode-acp-tui --resume <session-id>
zcode-acp-tui
```

resume 时 wrapper 会把 Martty 的第一个 `session/new` 改写成 `session/resume`，使终端与 WebMux 共享会话。
