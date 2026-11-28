# ACP surface

The bridge speaks ACP as NDJSON JSON-RPC on stdin/stdout. All methods are standard ACP methods; there are no WebMux- or Martty-specific protocol methods.

## Agent methods

- `initialize`
- `session/new`
- `session/load`
- `session/resume`
- `session/list`
- `session/close`
- `session/prompt`
- `session/cancel`
- `session/set_config_option`
- `session/set_mode`

## Client methods

- `session/update`
- `session/request_permission`
- `elicitation/create`

## Config options

`session/new` and `session/load` publish:

- `model` — select
- `thought` — select
- `mode` — select (`build`, `edit`, `guarded`, `yolo`, `auto`)
- `plan` — boolean

ZCode implements plan mode as `planEnabled=true` with mode `build`, so `plan` is exposed as a separate boolean rather than a mode value.

## Not implemented

`session/fork`, image attachments and a built-in TUI. Use `zcode-acp-tui` for the terminal UI.
