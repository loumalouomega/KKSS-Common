import { defineConfig } from 'vitepress';

export default defineConfig({
  title: 'KKSS-Common',
  description: 'Shared numerical and geometry utilities for the KKSS family.',
  base: '/KKSS-Common/',
  head: [['link', { rel: 'icon', href: '/KKSS-Common/logo.png' }]],
  themeConfig: {
    logo: '/logo.png',
    nav: [
      { text: 'Guide', link: '/getting-started' },
      { text: 'Port study', link: '/port-study' },
    ],
    sidebar: [
      { text: 'Getting started', link: '/getting-started' },
      { text: 'Compatibility checks', link: '/compatibility' },
      { text: 'Publishing', link: '/releasing' },
      { text: 'Initial port study', link: '/port-study' },
    ],
    socialLinks: [{ icon: 'github', link: 'https://github.com/loumalouomega/KKSS-Common' }],
    search: { provider: 'local' },
    footer: { message: 'Released under the MIT License.' },
  },
});
