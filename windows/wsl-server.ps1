$ErrorActionPreference = 'Stop'

# Full local zcode-server on Windows is provided by WSL2 until the vendor
# publishes a standalone Windows server artifact. Start it in the default
# WSL distro and let the Windows ACP bridge attach over localhost.
wsl -- bash -lc 'mkdir -p "$HOME/.zcode/server/run" && exec zcode-server serve --supervisor --server-root "$HOME/.zcode/server"'
