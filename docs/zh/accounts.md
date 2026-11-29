# 多账号

一个 bridge 进程对应一个 server root。要同时使用多个 ZCode 账号，就给每个账号
一个独立的 root，并分别为每个 root 启动一个 bridge：

```bash
zcode-acp-native --server-root ~/.zcode-acp/1/server
zcode-acp-native --server-root ~/.zcode-acp/2/server
```

每个 root 有独立的 server 目录、凭据、run 状态和 session 库。

交互式终端 UI 用同一个 root：

```bash
ZCODE_ACP_SERVER_ROOT="$HOME/.zcode-acp/2/server" zcode-acp-tui
```

## 创建 root

最直接的方式是给每个 root 做一次 OAuth 登录：

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.zcode-acp/2/server
```

provider id 和桌面托管的情况见 [登录](./login.md)。

## 复制已有 root

`scripts/zcode-acp-instance.sh` 从已经登录的 server root 复制 file-backed 凭据对：

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.zcode-acp/2 \
  --provider bigmodel
```

- `--from` 是 server root，必须包含
  `credentials/{credentials.json,credential-secret}`。
- `--to` 是新的数据根；脚本写入 `<to>/server/credentials/` 和
  `<to>/v2/setting.json`。
- `--provider` 选择 provider family（`bigmodel`、`zai` 等）。

可选参数：

```bash
--provider-kind <kind>    默认 individual-coding-plan
--provider-config <file>  可选，复制一份 provider_config.json
--force                   替换已存在的目标根
--dry-run                 只打印计划
```

## 复制的局限

复制的是源根**当前生效** token 的快照。凭据文件里可能还保留多个历史账号的
`project-key-location`，但每个 provider 只有一个生效的 access token。如果源根之后
又登录了同一 provider 的另一个账号，再用 `--force` 复制就会把新 root 切到那个更新
的账号。

复制适合复用同一个账号。要固定不同账号，应直接给每个 root 做 OAuth 登录：

```bash
zcode-acp-native login --provider bigmodel --server-root ~/.zcode-acp/1/server
zcode-acp-native login --provider zai     --server-root ~/.zcode-acp/2/server
```

## 验证

```bash
python3 scripts/acp-smoke.py ~/.zcode-acp/2
```

正常输出类似：

```text
initialize: ok ...
session/new: ok sessionId= sess_...
session/new: config options = ['mode', 'model', 'thought', 'plan']
session/new: model current = account:bigmodel-start-plan\GLM-5.3-Flash
session/prompt: ok {"stopReason": "end_turn"}
```

## 路径一致性

server root 会把规范路径记录在 `install.json`。每次都用同一个路径启动。如果移动了
root，或通过会改写路径的工具启动，先删掉 `install.json` 和 `run/`，让 server 按新
路径重新生成。

## 注意

- 每个 root 有独立的 `zcode-server` 进程和 session 库。
- 配置脚本不会修改源 root。
- `credentials/credential-secret` 要保持私有，不要放进共享存储或提交。
