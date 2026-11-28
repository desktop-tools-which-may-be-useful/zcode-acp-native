# Troubleshooting

## `no credentials for <root>`

The selected root has no `credentials/credentials.json`. Run `zcode-acp-native login --provider <id>` or copy a known file-backed credential set into that root.

## `zcode-server is managed by the desktop`

A service descriptor exists but the server is down. Start the desktop-managed server or pass `--take-over` only if you intentionally want to replace it.

## Tool calls stay pending

Check that the bridge implements `session/request_permission`. The server emits `permission.requested`; the bridge normalizes the option kind `deny` to ACP's `reject_once` before forwarding it.

## `plan` snaps back to build

ZCode stores plan mode as `planEnabled=true` with mode `build`. The bridge exposes `plan` as a separate boolean option; do not set `mode` to `plan`.

## History is missing in Martty

The bridge replays history after the ACP setup response. If history still does not render, check that the wrapper received `ZCODE_ACP_TUI_RESUME_SESSION` and that the first `session/new` was rewritten to `session/resume`.
