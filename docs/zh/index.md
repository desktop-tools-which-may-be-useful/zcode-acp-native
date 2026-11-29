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
      text: 架构总览
      link: /zh/overview

features:
  - title: 标准 ACP
    details: 基于 stdio 的 NDJSON JSON-RPC，兼容 WebMux、Zed、JetBrains、Martty 等 ACP 客户端。
    link: /zh/protocol
    linkText: 协议参考
  - title: 清晰的两层结构
    details: zcode-server-client 负责厂商 VQL 与 WebSocket 通信；zcode-acp-native 负责 session 状态、方法分发与事件翻译。
    link: /zh/overview
    linkText: 查看结构
  - title: 引用计数的生命周期
    details: 可 attach 到桌面客户端管理的 server，也可按需启动，使用 flock 引用计数与独立的回收进程。
    link: /zh/lifecycle
    linkText: 生命周期说明
  - title: 每个 root 独立登录
    details: 每个 server root 独立 OAuth 登录，使用文件形式的 credential secret 与 server 共享。
    link: /zh/login
    linkText: 登录
  - title: 全平台打包
    details: Nix flake、overlay 与 NixOS 模块，通用 Linux 安装脚本，Windows 资源与 Scoop bucket。
    link: /zh/install
    linkText: 选择安装方式
  - title: 中英双语文档
    details: 中英文文档发布到 GitHub Pages，可在导航栏切换语言。
---
