import { defineConfig } from 'vitepress'
import { withMermaid } from 'vitepress-plugin-mermaid'

const github = 'https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native'

const navEn = [
  { text: 'Overview', link: '/overview' },
  { text: 'Install', link: '/install' },
  { text: 'Login', link: '/login' },
  { text: 'Usage', link: '/usage' },
  { text: 'Integrations', link: '/integrations' },
  { text: 'Technical', link: '/protocol' },
]

const navZh = [
  { text: '概览', link: '/zh/overview' },
  { text: '安装', link: '/zh/install' },
  { text: '登录', link: '/zh/login' },
  { text: '使用', link: '/zh/usage' },
  { text: '集成', link: '/zh/integrations' },
  { text: '技术', link: '/zh/protocol' },
]

const sidebarEn = [
  {
    text: 'Getting started',
    items: [
      { text: 'Overview', link: '/overview' },
      { text: 'Install', link: '/install' },
      { text: 'Login', link: '/login' },
      { text: 'Usage', link: '/usage' },
    ],
  },
  {
    text: 'User guide',
    items: [
      { text: 'Accounts', link: '/accounts' },
      { text: 'Integrations', link: '/integrations' },
      { text: 'Updating', link: '/updating' },
      { text: 'Uninstall', link: '/uninstall' },
      { text: 'Troubleshooting', link: '/troubleshooting' },
    ],
  },
  {
    text: 'Technical',
    items: [
      { text: 'Design', link: '/design' },
      { text: 'Lifecycle', link: '/lifecycle' },
      { text: 'Protocol', link: '/protocol' },
    ],
  },
]

const sidebarZh = sidebarEn
  .map((group) => ({
    ...group,
    text: group.text === 'Getting started' ? '开始'
      : group.text === 'User guide' ? '使用指南'
      : '技术',
    items: group.items
      // design.md is English-only; keep the zh sidebar free of dead links.
      .filter((item) => item.text !== 'Design')
      .map((item) => ({
        ...item,
        link: item.link === '/' ? '/zh/' : item.link.replace(/^\//, '/zh/'),
        text: ({
          Overview: '概览', Install: '安装', Login: '登录', Usage: '使用',
          Accounts: '多账号', Integrations: '集成', Updating: '更新',
          Uninstall: '卸载', Troubleshooting: '故障排查',
          Lifecycle: '生命周期', Protocol: '协议',
        } as Record<string, string>)[item.text] ?? item.text,
      })),
  }))

export default withMermaid(defineConfig({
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
}))
