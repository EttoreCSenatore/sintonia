import {themes as prismThemes} from 'prism-react-renderer';
import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';

const config: Config = {
  title: 'Sintonia',
  tagline: 'O app para o headset SteelSeries Arctis Nova 7 no Linux.',
  favicon: 'img/favicon.svg',

  future: {
    v4: true,
  },

  url: 'https://ettorecsenatore.github.io',
  baseUrl: '/sintonia/',
  organizationName: 'EttoreCSenatore',
  projectName: 'sintonia',
  trailingSlash: false,

  onBrokenLinks: 'throw',

  markdown: {
    mermaid: true,
    hooks: {
      onBrokenMarkdownLinks: 'throw',
    },
  },
  themes: ['@docusaurus/theme-mermaid'],

  i18n: {
    defaultLocale: 'pt-BR',
    locales: ['pt-BR', 'en'],
    localeConfigs: {
      'pt-BR': {label: 'Português (BR)', htmlLang: 'pt-BR'},
      en: {label: 'English', htmlLang: 'en'},
    },
  },

  presets: [
    [
      'classic',
      {
        docs: {
          sidebarPath: './sidebars.ts',
          showLastUpdateTime: false,
        },
        blog: false,
        theme: {
          customCss: './src/css/custom.css',
        },
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    colorMode: {
      defaultMode: 'dark',
      respectPrefersColorScheme: true,
    },
    mermaid: {
      theme: {light: 'neutral', dark: 'dark'},
    },
    navbar: {
      title: 'Sintonia',
      logo: {
        alt: 'Logo do Sintonia',
        src: 'img/logo.svg',
      },
      items: [
        {
          type: 'docSidebar',
          sidebarId: 'docsSidebar',
          position: 'left',
          label: 'Documentação',
        },
        {to: '/docs/roadmap', label: 'Roadmap', position: 'left'},
        {type: 'localeDropdown', position: 'right'},
        {
          href: 'https://github.com/EttoreCSenatore/sintonia',
          label: 'GitHub',
          position: 'right',
        },
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {
          title: 'Produto',
          items: [
            {label: 'Visão geral', to: '/docs/intro'},
            {label: 'Instalação', to: '/docs/instalacao'},
            {label: 'Roadmap', to: '/docs/roadmap'},
          ],
        },
        {
          title: 'Manual',
          items: [
            {label: 'Mixer', to: '/docs/manual/mixer'},
            {label: 'Equalizador', to: '/docs/manual/equalizador'},
            {label: 'Microfone', to: '/docs/manual/microfone'},
            {label: 'Configurações', to: '/docs/manual/configuracoes'},
          ],
        },
        {
          title: 'Técnico',
          items: [
            {label: 'Arquitetura', to: '/docs/tecnico/arquitetura'},
            {label: 'Protocolo USB', to: '/docs/tecnico/protocolo'},
            {label: 'Desenvolvimento', to: '/docs/tecnico/desenvolvimento'},
          ],
        },
        {
          title: 'Projeto',
          items: [
            {label: 'Licença', to: '/docs/licenca'},
            {label: 'GitHub', href: 'https://github.com/EttoreCSenatore/sintonia'},
          ],
        },
      ],
      copyright: `Sintonia © ${new Date().getFullYear()} Ettore Senatore. Software livre (AGPL-3.0-or-later). Sem ligação com a SteelSeries. Feito com Docusaurus.`,
    },
    prism: {
      theme: prismThemes.github,
      darkTheme: prismThemes.dracula,
      additionalLanguages: ['bash', 'toml', 'rust', 'json'],
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
