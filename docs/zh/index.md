---
layout: home

hero:
  name: ZCode ACP Stack
  text: 一个 bridge，连接所有 ACP 客户端
  tagline: 让 WebMux、Zed、JetBrains 或 Martty 接入本地 zcode-server —— 无需桌面客户端。
  actions:
    - theme: brand
      text: 安装
      link: /zh/install
    - theme: alt
      text: 使用
      link: /zh/usage
    - theme: alt
      text: 技术
      link: /zh/protocol

features:
  - title: 接入你现有的客户端
    details: 通过标准 ACP 支持 WebMux、Zed、JetBrains 和 Martty，不需要换编辑器或聊天界面。
    link: /zh/integrations
    linkText: 查看集成
  - title: 不需要桌面端
    details: 可以跑在服务器或无桌面环境；自动 attach 本地 zcode-server，或按需启动一个。
    link: /zh/usage
    linkText: 无桌面运行
  - title: 多账号隔离
    details: 每个账号独立 root、凭据和 session 库，可以并行运行。
    link: /zh/accounts
    linkText: 配置多账号
  - title: 零维护的 server
    details: 第一个客户端连接时启动，最后一个退出后停止；崩溃时有 reaper 兜底。
    link: /zh/lifecycle
    linkText: 清理机制
  - title: 聊天和终端共享会话
    details: 在 WebMux 和 Martty 之间继续同一个会话，resume 时自动回放历史。
    link: /zh/usage
    linkText: 打开终端 UI
  - title: 按你的方式安装
    details: Nix flake、NixOS 模块、Scoop、Linux/macOS 安装脚本或 Windows 安装器。
    link: /zh/install
    linkText: 选择安装方式
---
