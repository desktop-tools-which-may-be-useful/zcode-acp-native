import { defineConfig } from 'vitepress'

const github = 'https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native'

const navEn = [
  { text: 'Overview', link: '/overview' },
  { text: 'Install', link: '/install' },
  { text: 'Login', link: '/login' },
  { text: 'Usage', link: '/usage' },
  { text: 'Integrations', link: '/integrations' },
  { text: 'Reference', link: '/protocol' },
]

const navZh = [
  { text: '概览', link: '/zh/overview' },
  { text: '安装', link: '/zh/install' },
  { text: '登录', link: '/zh/login' },
  { text: '使用', link: '/zh/usage' },
  { text: '集成', link: '/zh/integrations' },
  { text: '参考', link: '/zh/protocol' },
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
    text: 'Guides',
    items: [
      { text: 'Accounts', link: '/accounts' },
      { text: 'Integrations', link: '/integrations' },
    ],
  },
  {
    text: 'Reference',
    items: [
      { text: 'Lifecycle', link: '/lifecycle' },
      { text: 'Protocol', link: '/protocol' },
      { text: 'Troubleshooting', link: '/troubleshooting' },
    ],
  },
  {
    text: 'Operations',
    items: [
      { text: 'Updating', link: '/updating' },
    ],
  },
]

const sidebarZh = sidebarEn.map((group) => ({
  ...group,
  text: group.text === 'Getting started' ? '开始'
    : group.text === 'Guides' ? '指南'
    : group.text === 'Reference' ? '参考'
    : '运维',
  items: group.items.map((item) => ({
    ...item,
    link: item.link === '/' ? '/zh/' : item.link.replace(/^\//, '/zh/'),
    text: ({
      Overview: '概览', Install: '安装', Login: '登录', Usage: '使用',
      Accounts: '多账号', Integrations: '集成',
      Lifecycle: '生命周期', Protocol: '协议', Troubleshooting: '故障排查',
      Updating: '更新',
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
