# 集成

## WebMux

把 `zcode-acp-native` 声明为 external ACP agent，并提供直接/多实例命令绑定：

```text
match:  multi-instance zcode-acp-native 1
acp:    multi-instance zcode-acp-native 1 --acp
resume: multi-instance zcode-acp-native 1 --resume
```

状态必须与 `zcode-cli` 共享，使 CLI 与 bridge 看到同一个 `.zcode` 目录。

## Martty / zcode-acp-tui

`zcode-acp-tui` 是终端前端。Martty 用 `--acp` 启动它，最终 exec `zcode-acp-native`。resume 时 wrapper 会把第一个 `session/new` 改写为 `session/resume`。

## 多实例

每个实例有独立 root，但生命周期规则相同。bridge 不会 attach 到其他实例的 root。实例隔离由 launcher 的 bind mount 实现，而不是 bridge 内的特殊分支。
