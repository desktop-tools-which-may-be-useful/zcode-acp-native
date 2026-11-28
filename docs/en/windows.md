# Windows packaging

The vendor currently publishes a Windows desktop app but no standalone `zcode-server` archive. Windows support therefore has two layers:

1. native Windows `zcode-acp-native` and `zcode-acp-tui`
2. a local server from either the desktop app's bundled runtime or WSL2

## Install

```powershell
./windows/install.ps1 -Version 0.1.0
```

The installer verifies the release checksum and adds shims to the user PATH.

## Terminal front end

`zcode-acp-tui.ps1` mirrors the POSIX wrapper. It supports `login`, `--acp`, `--resume <id>` and fresh TUI launch through Martty's Windows binary.

## Local server

Use `windows/wsl-server.ps1` to start `zcode-server` inside WSL2 and let the Windows bridge attach over localhost. `windows/register-server-task.ps1` registers that helper as a per-user logon task.

If the desktop app's bundled server exposes `serve --supervisor --server-root`, point `ZCODE_SERVER_BIN` at it instead.
