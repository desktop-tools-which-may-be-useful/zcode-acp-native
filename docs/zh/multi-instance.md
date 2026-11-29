# 多实例配置

每个 ACP 账号使用独立的根目录。桌面实例与 ACP 实例的状态键不同，所以桌面端
登录后，ACP bridge 默认看不到这份登录：

| 实例类型 | 状态目录 | 示例 |
| --- | --- | --- |
| 桌面应用 | `<stateRoot>/zcode/<N>/.zcode` | `multi-instance zcode 2` |
| ACP bridge | `<stateRoot>/zcode-cli/<N>/.zcode` | `multi-instance zcode-acp-native 2` |

`stateRoot` 默认为 `~/.local/state/multi-instance`。

## 凭据模型

- 桌面实例的凭据是 `enc:v2:os:`，由系统 keyring 加密。
- server 根使用 `enc:v2:env:`，由文件形式的 `credential-secret` 加密，才能在
  无桌面环境下运行。

不能把 `enc:v2:os:` 的值直接复制到 ACP 根。桌面端 server 会把可复用的
file-backed 凭据准备到 `~/.zcode/server/credentials/`，配置脚本复制的就是这一对
文件。

## 前提

1. 先用目标账号登录对应的桌面实例：
   ```bash
   multi-instance zcode 2
   ```
2. 确认共享 server 已准备好凭据：
   ```bash
   ls ~/.zcode/server/credentials/
   # credential-secret  credentials.json
   ```

## 配置实例

脚本完全显式：不推断状态目录、实例名或 provider 设置。

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/2/.zcode \
  --provider bigmodel
```

- `--from` 是 server root，必须包含
  `credentials/{credentials.json,credential-secret}`。
- `--to` 是 ACP 的数据根（`.zcode` 目录）。
- `--provider` 选择 provider family（`bigmodel`、`zai` 等）。它是必填的，因为
  一个凭据文件可能含多个账号，token 文件本身不说明用哪一个。

脚本会写入：

```text
<to>/server/credentials/credentials.json
<to>/server/credentials/credential-secret
<to>/v2/setting.json
```

`setting.json` 只包含 provider 选择。其余默认值由 vendor server 填充，provider
表使用内置表。

可选参数：

```bash
--provider-kind <kind>    默认 individual-coding-plan
--provider-config <file>  可选，复制一份 provider_config.json
--force                   替换已存在的目标根
--dry-run                 只打印计划
```

## 验证

真实的多实例根必须通过 `multi-instance` 启动，保证 server 和客户端看到同一路径：

```bash
ZCODE_ACP_CMD='multi-instance zcode-acp-native 2 --acp' \
  python3 scripts/acp-smoke.py ~/.local/state/multi-instance/zcode-cli/2/.zcode
```

正常输出类似：

```text
initialize: ok ...
session/new: ok sessionId= sess_...
session/new: config options = ['mode', 'model', 'thought', 'plan']
session/new: model current = account:bigmodel-start-plan\GLM-5.3-Flash
session/prompt: ok {"stopReason": "end_turn"}
```

WebMux 使用的也是同一个根：

```bash
multi-instance zcode-acp-native 2 --acp
```

直接运行 `python3 scripts/acp-smoke.py <root>` 只适用于临时 scratch 根。对
`zcode-cli/*` 根直接启动会写入宿主机路径的 `install.json`，之后沙箱启动会报
`ownership root mismatch`。

## 配置实例 3、4

先登录对应的桌面实例，再用同样的显式命令：

```bash
multi-instance zcode 3
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/3/.zcode \
  --provider bigmodel

multi-instance zcode 4
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/4/.zcode \
  --provider bigmodel
```

## 重新登录或刷新

复制过来的凭据是快照。桌面实例换账号后，用 `--force` 重新同步：

```bash
scripts/zcode-acp-instance.sh \
  --from ~/.zcode/server \
  --to   ~/.local/state/multi-instance/zcode-cli/2/.zcode \
  --provider bigmodel \
  --force
```

也可以直接给 ACP 根做一次 OAuth 登录：

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.local/state/multi-instance/zcode-cli/2/.zcode/server
```

## 复制的局限

复制的是源根**当前生效** token 的快照。凭据文件里可能还保留多个历史账号的
`project-key-location`，但每个 provider 只有一个生效的 access token。如果源根之后
又登录了同一 provider 的另一个账号，再用 `--force` 复制就会把实例切到那个更新的
账号。

要稳定地做到「一个实例一个账号」，应直接给每个 ACP 根做 OAuth 登录：

```bash
zcode-acp-native login --provider bigmodel \
  --server-root ~/.local/state/multi-instance/zcode-cli/3/.zcode/server
```

复制适合复用同一个账号，不适合固定不同账号。

## 注意

- 每个实例有独立的 `zcode-server` 进程和 session 库。
- 脚本不会修改桌面实例或全局 server 根。
- 如果某个根曾用宿主机路径直接启动过（直接 `--server-root` 测试），
  用 `multi-instance` 前先删除 `server/install.json` 和 `server/run/`。
- 请在普通用户终端运行。若环境用 tmpfs 覆盖了
  `~/.local/state/multi-instance`，真实的实例目录会被隐藏。
