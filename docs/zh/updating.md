# 更新

`nix/sources.nix` 是 ZCode 桌面 AppImage 与 server 归档版本/哈希的唯一来源。

手动运行：

```bash
python3 nix/updates/update.py
```

环境变量：

- `ZCODE_UPDATE_FORCE_VERSION`：强制版本
- `ZCODE_CDN_BASE`：备用 CDN 根地址
- `ZCODE_UPDATE_DRY_RUN=1`：只检查不写入
- `ZCODE_UPDATE_SOURCES`：覆盖 sources 文件路径

GitHub Actions 的 `Update ZCode sources` workflow 每周运行，并在 `sources.nix` 变化时创建 PR。`nix flake update` 单独用于更新 nixpkgs 等 flake 输入。
