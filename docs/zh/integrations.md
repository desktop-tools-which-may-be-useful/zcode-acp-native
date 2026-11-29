# 集成

## WebMux

把 `zcode-acp-native` 声明为 external ACP agent。bridge 使用标准 ACP，WebMux
只需要命令绑定：

```text
match:  zcode-acp-native
acp:    zcode-acp-native
resume: zcode-acp-tui --resume
```

`acp` 运行 stdio bridge；`resume` 在已有 session 上打开终端 UI。如果 server 使用
非默认 root，两条命令都要带同样的参数：

```text
acp:    zcode-acp-native --server-root ~/.zcode-acp/2/server
resume: zcode-acp-tui --server-root ~/.zcode-acp/2/server --resume
```

所有绑定指向同一个 `--server-root` 时，chat 和终端会共享 session。

## Martty / zcode-acp-tui

`zcode-acp-tui` 是终端前端。Martty 用 `--acp` 启动它，最终 exec
`zcode-acp-native`。resume 时 wrapper 会把第一个 `session/new` 改写为
`session/resume`。

## 多个 root

每个 root 有独立的凭据、server 进程和 session 库。隔离来自 `--server-root`，
不是 bridge 内的特殊开关。bridge 不会扫描端口，只读取所选 root 的
`run/status.json`。

第二个 root 的创建方式见 [多账号](./accounts.md)。
