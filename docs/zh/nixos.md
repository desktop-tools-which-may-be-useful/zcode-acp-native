# NixOS 模块

导入 `inputs.zcode-acp-native.nixosModules.default` 并启用：

```nix
modules.zcode-acp-native = {
  enable = true;
};
```

## 选项

- `enable`：安装整个栈
- `package`：bridge 包
- `tuiPackage`：Martty 前端
- `cliPackage`：vendor `zcode-cli`
- `serverPackage`：`zcode-server`
- `serverRoot`：数据 root，默认 `$HOME/.zcode/server`
- `takeOver`：允许在桌面管理的 root 上启动

模块不会创建 systemd unit；server 生命周期由 bridge 自己管理。
