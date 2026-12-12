// @ts-check

const siteData = require('./src/data/siteData.json');
const availableDocVersions = require('./versions.json');
const enableLocalSearch = process.env.AGNIX_DOCS_DISABLE_SEARCH !== '1';
const docsVersionLimit = Number.parseInt(process.env.AGNIX_DOCS_VERSION_LIMIT ?? '', 10);
const includedDocVersions =
  Number.isFinite(docsVersionLimit) && docsVersionLimit > 0
    ? availableDocVersions.slice(0, docsVersionLimit)
    : undefined;

const config = {
  title: 'agnix',
  tagline: 'Lint agent configurations before they break your workflow',
  favicon: 'img/logo.png',

  url: 'https://agent-sh.github.io',
  baseUrl: '/agnix/',

  organizationName: 'agent-sh',
  projectName: 'agnix',

  onBrokenLinks: 'throw',

  markdown: {
    hooks: {
      onBrokenMarkdownLinks: 'throw',
    },
  },

  i18n: {
    defaultLocale: 'en',
    locales: ['en'],
  },

  stylesheets: [
    {
      href: 'https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=JetBrains+Mono:wght@400;500;600;700&display=swap',
      type: 'text/css',
    },
  ],

  headTags: [
    {
      tagName: 'link',
      attributes: { rel: 'preconnect', href: 'https://fonts.googleapis.com' },
    },
    {
      tagName: 'link',
      attributes: { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: 'anonymous' },
    },
    {
      tagName: 'script',
      attributes: { type: 'application/ld+json' },
      innerHTML: JSON.stringify({
        '@context': 'https://schema.org',
        '@type': 'SoftwareApplication',
        name: 'agnix',
        description:
          `Linter for AI agent configurations. ${siteData.totalRules} rules across Claude Code, Codex, OpenCode, Kiro, Cursor, Copilot, and more. CLI, LSP, and IDE plugins.`,
        applicationCategory: 'DeveloperApplication',
        operatingSystem: 'Windows, macOS, Linux',
        url: 'https://agent-sh.github.io/agnix/',
        downloadUrl: 'https://github.com/agent-sh/agnix/releases',
        codeRepository: 'https://github.com/agent-sh/agnix',
        programmingLanguage: 'Rust',
        license: 'https://opensource.org/licenses/MIT',
        offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
      }),
    },
  ],

  themes: [
    [
      require.resolve('@docusaurus/theme-classic'),
      {
        customCss: require.resolve('./src/css/custom.css'),
      },
    ],
  ],

  // Register the plugins this site uses directly. The classic preset also
  // installs an unused SVGR pipeline with an unpatched deepmerge advisory.
  plugins: [
    [
      require.resolve('@docusaurus/plugin-content-docs'),
      {
        path: 'docs',
        routeBasePath: 'docs',
        sidebarPath: require.resolve('./sidebars.js'),
        editUrl: 'https://github.com/agent-sh/agnix/tree/main/website/',
        showLastUpdateTime: true,
        lastVersion: '0.66.0',
        ...(includedDocVersions ? { onlyIncludeVersions: includedDocVersions } : {}),
        versions: {
          current: {
            label: 'next',
            path: 'next',
            banner: 'unreleased',
          },
        },
      },
    ],
    require.resolve('@docusaurus/plugin-content-pages'),
    ...(process.env.NODE_ENV === 'production'
      ? [[
          require.resolve('@docusaurus/plugin-sitemap'),
          {
            changefreq: 'weekly',
            priority: 0.5,
            lastmod: 'date',
            filename: 'sitemap.xml',
          },
        ]]
      : [require.resolve('@docusaurus/plugin-debug')]),
    ...(enableLocalSearch
      ? [
          [
            require.resolve('@easyops-cn/docusaurus-search-local'),
            {
              indexDocs: true,
              docsRouteBasePath: '/docs',
              language: ['en'],
              hashed: true,
              highlightSearchTermsOnTargetPage: true,
              searchResultLimits: 8,
              searchResultContextMaxLength: 50,
            },
          ],
        ]
      : []),
    require.resolve('./plugins/wasm-plugin'),
  ],

  themeConfig: {
    image: 'img/logo.png',

    colorMode: {
      defaultMode: 'light',
      disableSwitch: false,
      respectPrefersColorScheme: true,
    },

    metadata: [
      {
        name: 'keywords',
        content:
          'agent config linter, AGENTS.md validator, Claude Code linter, MCP validation, CLAUDE.md linter, agnix, cursor rules linter, cline linter, opencode validator, gemini cli linter',
      },
      { name: 'twitter:card', content: 'summary_large_image' },
      { property: 'og:type', content: 'website' },
      { property: 'og:site_name', content: 'agnix' },
    ],

    navbar: {
      hideOnScroll: true,
      title: 'agnix',
      logo: {
        alt: 'agnix logo',
        src: 'img/logo.png',
      },
      items: [
        {
          type: 'docSidebar',
          sidebarId: 'docsSidebar',
          position: 'left',
          label: 'Docs',
        },
        {
          to: '/docs/rules',
          label: 'Rules',
          position: 'left',
        },
        {
          type: 'docsVersionDropdown',
          position: 'left',
          dropdownActiveClassDisabled: true,
        },
        {
          to: '/playground',
          label: 'Playground',
          position: 'left',
        },
        {
          label: 'Editors',
          position: 'right',
          items: [
            {
              label: 'VS Code',
              href: 'https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix',
            },
            {
              label: 'JetBrains',
              href: 'https://plugins.jetbrains.com/plugin/30087-agnix',
            },
            {
              label: 'Neovim',
              href: 'https://github.com/agent-sh/agnix/tree/main/editors/neovim',
            },
            {
              label: 'Zed',
              href: 'https://zed.dev/extensions?query=agnix',
            },
          ],
        },
        {
          href: 'https://github.com/agent-sh/agnix',
          position: 'right',
          className: 'header-github-link',
          'aria-label': 'GitHub repository',
        },
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {
          title: 'Docs',
          items: [
            { label: 'Getting Started', to: '/docs/getting-started' },
            { label: 'Playground', to: '/playground' },
            { label: 'Installation', to: '/docs/installation' },
            { label: 'Configuration', to: '/docs/configuration' },
            { label: 'Rules Reference', to: '/docs/rules' },
          ],
        },
        {
          title: 'Editors',
          items: [
            { label: 'VS Code', href: 'https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix' },
            { label: 'JetBrains', href: 'https://plugins.jetbrains.com/plugin/30087-agnix' },
            { label: 'Neovim', to: '/docs/editor-integration' },
            { label: 'Zed', to: '/docs/editor-integration' },
          ],
        },
        {
          title: 'Community',
          items: [
            { label: 'GitHub', href: 'https://github.com/agent-sh/agnix' },
            { label: 'Issues', href: 'https://github.com/agent-sh/agnix/issues' },
            { label: 'Discussions', href: 'https://github.com/agent-sh/agnix/discussions' },
          ],
        },
        {
          title: 'More',
          items: [
            { label: 'npm', href: 'https://www.npmjs.com/package/@avifen/agnix' },
            { label: 'crates.io', href: 'https://crates.io/crates/agnix-cli' },
            { label: 'Releases', href: 'https://github.com/agent-sh/agnix/releases' },
          ],
        },
      ],
      copyright: `Copyright \u00A9 ${new Date().getFullYear()} agnix contributors. MIT / Apache-2.0`,
    },
    prism: {
      additionalLanguages: ['toml', 'json', 'bash', 'yaml', 'rust'],
    },
  },
};

module.exports = config;
