import { defineConfig } from 'vitepress'

const github = 'https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native'

const navEn = [
  { text: 'Overview', link: '/overview' },
  { text: 'Guide', link: '/quickstart' },
  { text: 'Install', link: '/install' },
  { text: 'Login', link: '/login' },
  { text: 'Integrations', link: '/integrations' },
  { text: 'Reference', link: '/protocol' },
]

const navZh = [
  { text: '概览', link: '/zh/overview' },
  { text: '指南', link: '/zh/quickstart' },
  { text: '安装', link: '/zh/install' },
  { text: '登录', link: '/zh/login' },
  { text: '集成', link: '/zh/integrations' },
  { text: '参考', link: '/zh/protocol' },
]

const sidebarEn = [
  {
    text: 'Getting started',
    items: [
      { text: 'Overview', link: '/overview' },
      { text: 'Quickstart', link: '/quickstart' },
      { text: 'Install', link: '/install' },
      { text: 'Login', link: '/login' },
    ],
  },
  {
    text: 'Architecture',
    items: [
      { text: 'Lifecycle', link: '/lifecycle' },
      { text: 'Protocol', link: '/protocol' },
    ],
  },
  {
    text: 'Platforms',
    items: [
      { text: 'NixOS', link: '/nixos' },
      { text: 'Linux', link: '/linux' },
      { text: 'Windows', link: '/windows' },
    ],
  },
  {
    text: 'Operations',
    items: [
      { text: 'Accounts', link: '/accounts' },
      { text: 'Updating', link: '/updating' },
      { text: 'Integrations', link: '/integrations' },
      { text: 'Troubleshooting', link: '/troubleshooting' },
    ],
  },
]

const sidebarZh = sidebarEn.map((group) => ({
  ...group,
  text: group.text === 'Getting started' ? '开始'
    : group.text === 'Architecture' ? '架构'
    : group.text === 'Platforms' ? '平台'
    : '运维',
  items: group.items.map((item) => ({
    ...item,
    link: item.link === '/' ? '/zh/' : item.link.replace(/^\//, '/zh/'),
    text: ({
      Overview: '概览', Quickstart: '快速开始', Install: '安装',
      Lifecycle: '生命周期', Protocol: '协议', NixOS: 'NixOS',
      Linux: 'Linux', Windows: 'Windows', Updating: '更新',
      Integrations: '集成', Troubleshooting: '故障排查',
      Login: '登录', Accounts: '多账号',
    } as Record<string, string>)[item.text] ?? item.text,
  })),
}))

export default defineConfig({
  base: '/zcode-acp-native/',
  title: 'ZCode ACP Stack',
  description: 'Native ACP bridge, terminal front end and server packaging for ZCode',
  lastUpdated: true,
  cleanUrls: true,
  themeConfig: {
    socialLinks: [{ icon: 'github', link: github }],
    search: { provider: 'local' },
  },
  locales: {
    root: {
      lang: 'en-US',
      label: 'English',
      themeConfig: { nav: navEn, sidebar: sidebarEn, editLink: { pattern: `${github}/edit/main/docs/:path`, text: 'Edit this page' } },
    },
    zh: {
      lang: 'zh-CN',
      label: '简体中文',
      link: '/zh/',
      themeConfig: { nav: navZh, sidebar: sidebarZh, editLink: { pattern: `${github}/edit/main/docs/:path`, text: '编辑此页' } },
    },
  },
})
