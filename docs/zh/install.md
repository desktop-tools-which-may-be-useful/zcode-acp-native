# 安装

## Nix flake

```nix
{
  inputs.zcode-acp-native.url = "github:desktop-tools-which-may-be-useful/zcode-acp-native";
}
```

通过 overlay 使用：

```nix
nixpkgs.overlays = [ inputs.zcode-acp-native.overlays.default ];
environment.systemPackages = with pkgs; [ zcode-acp-native zcode-acp-tui zcode-server ];
```

支持的 Nix 系统：

- `x86_64-linux`、`aarch64-linux`：完整栈
- `x86_64-darwin`、`aarch64-darwin`：`zcode-acp-native`、`zcode-server`、`zcode-tui`

`zcode` / `zcode-cli` 仅支持 Linux，因为它们从桌面 AppImage 中提取。`zcode-server` 是 unfree 包，需要显式允许。

## 通用 Linux

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh
```

默认安装到 `$HOME/.local/bin`。

## Windows

见 [Windows](./windows.md)。安装脚本会下载 release zip、校验 SHA256，并安装命令 shim。
