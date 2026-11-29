# 登录

bridge 自己不完成认证。它驱动一个 `zcode-server` root，root 需要先有 OAuth
凭据，才能创建 session。

## 选择 root

- 默认：`~/.zcode/server`
- 显式：所有使用该 root 的命令都加 `--server-root <dir>`

root 可能是桌面托管的，也可能是独立的。两种情况登录方式不同。

## 桌面托管的 root

如果 ZCode 桌面端管理这个 root，直接在桌面端登录。桌面 server 会写入凭据，
bridge 直接 attach，不需要单独登录。

如果桌面 service 已安装但处于停止状态，bridge 默认不会接管该 root，除非传入
`--take-over`。

## 无桌面登录

```bash
zcode-acp-native login --provider zai
```

不传 `--provider` 会列出可用 id（`zai`、`zai_cn`、`bigmodel`）。命令会：

1. 为选定的 root 启动 `zcode-server`；
2. 打印 OAuth 链接；
3. 等待浏览器回调；
4. 把 token 写入该 root。

自定义 root：

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.zcode-acp/2/server
```

这个命令本身就是交互式的：需要浏览器和运行中的 server。每个 root 手动跑一次，
不要放进无人值守的 unit。

## 打开终端 UI

`zcode-acp-native` 本身是 stdio bridge。直接在终端运行会等 ACP 输入，看起来像卡住。
交互式 Martty 界面要用 wrapper：

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/2/server" zcode-acp-tui
```

不设置 `ZCODE_ACP_SERVER_ROOT` 时，TUI 使用默认的 `~/.zcode/server`。

## 复制已有 root

如果另一个 root 已经登录，可以直接复制它的 file-backed 凭据对，不必再走一次
OAuth：

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.zcode-acp/2 \
  --provider bigmodel
```

这是快照复制，不是新的登录。局限见 [多账号](./accounts.md)。

## 凭据文件

```text
<server-root>/credentials/credentials.json
<server-root>/credentials/credential-secret
```

`credential-secret` 是 32–4096 字节的文件（权限 `0600`），用于无桌面运行时解密
凭据。不要提交、写入日志或放到共享存储。

## 验证

```bash
python3 scripts/acp-smoke.py ~/.zcode-acp/2
```

`session/new` 和 `session/prompt` 都成功，说明 root 已登录且模型路由正常。

## 什么时候需要重新登录

- `no credentials for <root>`
- `reauthentication-required` 或 `login required`
- 在桌面端切换了账号

当前版本存储的是 access token，不是 refresh token。没有自动续期：token 过期或被
撤销后，需要重新做一次 OAuth 登录。
