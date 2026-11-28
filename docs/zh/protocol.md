# ACP 协议

bridge 在 stdin/stdout 上使用 NDJSON JSON-RPC。所有方法都是标准 ACP 方法，没有 WebMux 或 Martty 专用方法。

## Agent 方法

`initialize`、`session/new`、`session/load`、`session/resume`、`session/list`、`session/close`、`session/prompt`、`session/cancel`、`session/set_config_option`、`session/set_mode`。

## Client 方法

`session/update`、`session/request_permission`、`elicitation/create`。

## 配置项

- `model`：模型选择
- `thought`：思考强度
- `mode`：build/edit/guarded/yolo/auto
- `plan`：布尔值

ZCode 内部把 plan 表示为 `planEnabled=true` + `mode=build`，因此 `plan` 作为独立布尔项暴露，而不是 mode 值。
