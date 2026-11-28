# 故障排查

## `no credentials for <root>`

所选 root 没有 `credentials/credentials.json`。运行 `zcode-acp-native login --provider <id>`，或复制一份可用的 file-backed 凭据到该 root。

## `zcode-server is managed by the desktop`

存在 service descriptor，但 server 未运行。启动桌面管理的 server；只有在明确要接管时才使用 `--take-over`。

## 工具调用一直 pending

检查 bridge 是否实现 `session/request_permission`。server 发出的是 `permission.requested`；bridge 会把 `deny` 归一化成 ACP 的 `reject_once` 再转发。

## `plan` 退回 build

ZCode 把 plan 存为 `planEnabled=true` + `mode=build`。bridge 用独立布尔项 `plan` 表示它，不要把 `mode` 设为 `plan`。

## Martty 没有历史

bridge 会在 ACP setup 响应之后回放历史。如果仍不显示，检查 wrapper 是否收到 `ZCODE_ACP_TUI_RESUME_SESSION`，以及第一个 `session/new` 是否被改写为 `session/resume`。
