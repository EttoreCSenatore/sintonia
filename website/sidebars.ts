import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';

const sidebars: SidebarsConfig = {
  docsSidebar: [
    'intro',
    'instalacao',
    {
      type: 'category',
      label: 'Manual',
      collapsed: false,
      items: [
        'manual/mixer',
        'manual/headset',
        'manual/equalizador',
        'manual/microfone',
        'manual/roteamento',
        'manual/configuracoes',
        'manual/cli',
      ],
    },
    {
      type: 'category',
      label: 'Técnico',
      items: ['tecnico/arquitetura', 'tecnico/protocolo', 'tecnico/desenvolvimento'],
    },
    'roadmap',
    'licenca',
  ],
};

export default sidebars;
