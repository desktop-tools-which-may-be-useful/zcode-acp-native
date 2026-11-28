# 生命周期

bridge 与 server 生命周期不同。server 拥有凭据、项目和会话；bridge 是短生命周期的协议客户端。

| 场景 | 行为 |
|---|---|
| 桌面管理的 server 健康 | 只 attach，不停止 |
| 桌面管理的 server 未运行 | 拒绝；除非使用 `--take-over` |
| 无 service descriptor 且无 server | 启动 on-demand server |
| 实例私有 root | 同样的引用计数生命周期，无 service descriptor |

每个 bridge 持有 `run/acp-clients.lock` 的共享锁。最后一个退出时升级为排他锁并运行 `zcode-server stop --server-root <root>`。detached `reaper` 在最后一个 bridge 被 SIGKILL 时做同样清理。

bridge 不把 vendor 的 `run/server.lock` 当进程句柄：`status.json` 的 `pid` 是 core 进程，不是 supervisor。
