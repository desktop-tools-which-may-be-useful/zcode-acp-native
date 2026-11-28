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

`zcode-server` 是 unfree 包，需要显式允许。

## 通用 Linux

```bash
ZCODE_ACP_VERSION=0.1.0 ./linux/install.sh
```

默认安装到 `$HOME/.local/bin`。

## Windows

见 [Windows](./windows.md)。安装脚本会下载 release zip、校验 SHA256，并安装命令 shim。
