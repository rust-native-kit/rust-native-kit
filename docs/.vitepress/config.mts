import { existsSync, readFileSync, statSync } from 'node:fs'
import { dirname, extname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitepress'
import { assistantPages } from './llms.mts'

const repo = 'https://github.com/rust-native-kit/rust-native-kit'
const base = '/'
const docs = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const root = resolve(docs, '..')
const site = 'https://rnkit.dev'
const title = 'Rust Native Kit'
const description = 'Build native apps for iOS, Android, macOS, Windows and the web in Rust.'

// Search results and link previews show a page's description. Without one in
// the front matter, use the first paragraph of the page, cut at a sentence.
function summary(page: string): string | undefined {
  let text: string
  try {
    text = readFileSync(join(docs, page), 'utf8')
  } catch {
    return undefined
  }
  const body = text.replace(/^---\n[\s\S]*?\n---\n/, '')
  for (const block of body.split(/\n\s*\n/)) {
    const line = block.trim()
    if (/^(#|```|\||<|>|-|\*|\d+\.|:::|!\[)/.test(line)) continue
    const plain = line
      .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
      .replace(/[`*_]/g, '')
      .replace(/\s+/g, ' ')
      .trim()
    if (plain.length < 40) continue
    let out = ''
    for (const sentence of plain.split(/(?<=[.!?])\s+/)) {
      if (out && out.length + 1 + sentence.length > 160) break
      out = out ? `${out} ${sentence}` : sentence
    }
    return out
  }
  return undefined
}

// Pages link to sources with paths that also work on GitHub. On the site those
// files live in the repository.
function sourceLink(href: string, page: string) {
  if (/^([a-z]+:|#|\/)/i.test(href)) return href
  const [path, hash] = href.split('#')
  // sdk.md ships as the README of the SDK bundle, so its paths start at the root.
  // A translated page is one folder deeper than the English one.
  const english = join(docs, split(relative(docs, page).replaceAll('\\', '/'))[1])
  const from = english === join(docs, 'sdk.md') ? root : dirname(english)
  const file = resolve(from, decodeURIComponent(path))
  const inDocs = !relative(docs, file).startsWith('..')
  if ((inDocs && extname(file) === '.md') || !existsSync(file)) return href
  const kind = statSync(file).isDirectory() ? 'tree' : 'blob'
  return `${repo}/${kind}/main/${relative(root, file)}${hash ? '#' + hash : ''}`
}

const gameTitle = 'RNKit Game'
// The words around the pages, in every language.
const names = { en: 'English', ko: '한국어', ja: '日本語', zh: '简体中文', es: 'Español', pt: 'Português', de: 'Deutsch', fr: 'Français', ru: 'Русский' }
const codes: Record<string, string> = { zh: 'zh-Hans', pt: 'pt-BR' }
type Language = keyof typeof names
const words = (language: Language) => JSON.parse(readFileSync(join(docs, `i18n/ui/${language}.json`), 'utf8'))
interface Entry { text: string; link?: string; activeMatch?: string; items?: Entry[] }

/** Names and addresses of a menu in another language. */
function local(entries: Entry[], language: Language, labels: Record<string, string>): Entry[] {
  const before = language === 'en' ? '' : `/${language}`
  return entries.map((e) => ({
    ...e,
    text: labels[e.text] ?? e.text,
    ...(e.link?.startsWith('/') ? { link: before + e.link } : {}),
    ...(e.items ? { items: local(e.items, language, labels) } : {})
  }))
}

const gameSidebar: Entry[] = [
  {
    text: 'Begin',
    items: [
      { text: 'Your first game', link: '/game/start' },
      { text: 'The project', link: '/game/project' },
      { text: 'Studio', link: '/game/studio' },
      { text: 'How a game is put together', link: '/game/code' }
    ]
  },
  {
    text: 'The world',
    items: [
      { text: 'Characters and controls', link: '/game/characters' },
      { text: 'Physics', link: '/game/physics' },
      { text: 'Light and landscape', link: '/game/graphics' },
      { text: 'Animation', link: '/game/animation' },
      { text: 'Sound', link: '/game/sound' }
    ]
  },
  {
    text: 'The game',
    items: [
      { text: 'Screens, dialogue and items', link: '/game/story' },
      { text: 'Opponents and ways', link: '/game/ai' },
      { text: 'Saves', link: '/game/saves' },
      { text: 'Playing together', link: '/game/multiplayer' }
    ]
  },
  {
    text: 'To the players',
    items: [
      { text: 'Release a game', link: '/game/release' },
      { text: 'Speed', link: '/game/performance' },
      { text: 'A game inside an app', link: '/game/apps' },
      { text: 'Commands', link: '/game/commands' }
    ]
  }
]

const nav: Entry[] = [
      { text: 'Get started', link: '/start/quick-start', activeMatch: '/start/' },
      { text: 'Guide', link: '/guide/state', activeMatch: '/guide/' },
      { text: 'Platform APIs', link: '/native/', activeMatch: '/native/' },
      { text: 'Tools', link: '/tools/cli', activeMatch: '/tools/|/testing|/transition-testing|/devtools|/ota|/release' }
    ]

const sidebar: Entry[] = [
  {
    text: 'Get started',
    items: [
      { text: 'Quick start', link: '/start/quick-start' },
      { text: 'Your first app', link: '/start/first-app' },
      { text: 'Create a project', link: '/start/projects' },
      { text: 'Hot reload', link: '/start/hot-reload' },
      { text: 'Upgrade to 0.4', link: '/start/upgrade' },
      { text: 'What stays compatible', link: '/start/stability' },
      { text: 'Run and edit an app', link: '/start/run' },
      { text: 'Work with an AI assistant', link: '/start/ai' },
      { text: 'App settings', link: '/start/settings' },
      { text: 'Release an app', link: '/start/release-app' }
    ]
  },
  {
    text: 'Build screens',
    items: [
      { text: 'State', link: '/guide/state' },
      { text: 'Layout', link: '/guide/layout' },
      { text: 'Controls', link: '/guide/controls' },
      { text: 'Device features', link: '/guide/device' },
      { text: 'Permissions and app settings', link: '/guide/permissions' },
      { text: 'Translations', link: '/guide/translations' },
      { text: 'Crash reports', link: '/guide/crashes' },
      { text: 'Text input', link: '/guide/text-input' },
      { text: 'Lists', link: '/guide/lists' },
      { text: 'Images', link: '/guide/images' },
      { text: 'Fonts', link: '/guide/fonts' },
      { text: 'Navigation', link: '/guide/navigation' },
      { text: 'Dialogs and sheets', link: '/guide/dialogs' },
      { text: 'Themes and window size', link: '/guide/themes' },
      { text: 'Make a part of your own', link: '/guide/parts' }
    ]
  },
  {
    text: 'Interaction',
    items: [
      { text: 'Scrolling', link: '/guide/scrolling' },
      { text: 'Gestures', link: '/guide/gestures' },
      { text: 'Animation', link: '/guide/animation' },
      { text: 'Drawing', link: '/guide/drawing' },
      { text: 'Background work', link: '/guide/background' },
      { text: 'API functions and files', link: '/guide/api-functions' },
      { text: 'Networking', link: '/guide/networking' },
      { text: 'Web pages', link: '/guide/webview' },
      { text: 'Video, sound and recording', link: '/guide/media' },
      { text: 'Push notifications', link: '/guide/push' },
      { text: 'In-app purchases', link: '/guide/store' },
      { text: 'Leaderboards and achievements', link: '/guide/scores' },
      { text: 'Accessibility', link: '/guide/accessibility' }
    ]
  },
  {
    text: 'Editors, players and games',
    items: [
      { text: 'An engine of your own', link: '/guide/gl' },
      { text: 'An editor of your own', link: '/guide/editor' },
      { text: 'Letters and pictures as pixels', link: '/guide/raster' },
      { text: 'Samples and film files', link: '/guide/av' },
      { text: 'Printing and the clipboard', link: '/guide/output' }
    ]
  },
  {
    text: 'Platform APIs',
    items: [
      { text: 'Overview', link: '/native/' },
      { text: 'Apple', link: '/native/apple' },
      { text: 'Swift', link: '/swift' },
      { text: 'Android', link: '/native/android' },
      { text: 'Windows', link: '/native/windows' },
      { text: 'Web', link: '/native/web' },
      { text: 'Check an SDK update', link: '/native/sdk-updates' }
    ]
  },
  {
    text: 'Tools and release',
    items: [
      { text: 'Command line', link: '/tools/cli' },
      { text: 'DevTools', link: '/devtools' },
      { text: 'Testing', link: '/testing' },
      { text: 'Screen transitions', link: '/transition-testing' },
      { text: 'Native packages', link: '/tools/packages' },
      { text: 'Over-the-air updates', link: '/ota' },
      { text: 'Release', link: '/release' }
    ]
  },
  {
    text: 'Project',
    items: [
      { text: 'SDK bundle', link: '/sdk' },
      { text: 'Counter example', link: '/counter' },
      { text: 'Performance', link: '/benchmarks' },
      { text: 'Contributing', link: `${repo}/blob/main/CONTRIBUTING.md` }
    ]
  }
]

function locale(language: Language) {
  const { labels, theme, site: about } = words(language)
  const root = language === 'en' ? '/' : `/${language}/`
  return {
    label: names[language],
    lang: codes[language] ?? (language === 'en' ? 'en-US' : language),
    description: about.description,
    themeConfig: {
      nav: local(nav, language, labels),
      sidebar: { [`${root}game/`]: local(gameSidebar, language, labels), [root]: local(sidebar, language, labels) },
      outline: { level: [2, 3] as [number, number], label: theme.outline },
      docFooter: { prev: theme.previous, next: theme.next },
      lastUpdated: { text: theme.updated },
      editLink: { pattern: `${repo}/edit/main/docs/${language === 'en' ? '' : 'i18n/'}:path`, text: theme.edit },
      sidebarMenuLabel: theme.menu,
      returnToTopLabel: theme.top,
      darkModeSwitchLabel: theme.appearance,
      lightModeSwitchTitle: theme.light,
      darkModeSwitchTitle: theme.dark,
      langMenuLabel: theme.languages,
      notFound: { title: theme.notFoundTitle, quote: theme.notFoundText, linkText: theme.notFoundLink }
    }
  }
}
function searchWords(language: Language) {
  const { search: s } = words(language)
  return {
    translations: {
      button: { buttonText: s.button, buttonAriaLabel: s.button },
      modal: {
        displayDetails: s.details, resetButtonTitle: s.reset, backButtonTitle: s.back, noResultsText: s.none,
        footer: { selectText: s.select, navigateText: s.navigate, closeText: s.close }
      }
    }
  }
}
const all = Object.keys(names) as Language[]
/** The language of a page, and its path without it. */
function split(path: string): [Language, string] {
  const [first, ...rest] = path.split('/')
  return first !== 'en' && first in names ? [first as Language, rest.join('/')] : ['en', path]
}

export default defineConfig({
  base,
  title,
  description,
  locales: Object.fromEntries(all.map((l) => [l === 'en' ? 'root' : l, locale(l)])),
  cleanUrls: true,
  lastUpdated: true,
  srcExclude: ['node_modules/**', 'i18n/**', '**/*.ko.md'],
  sitemap: { hostname: site },
  transformPageData(pageData) {
    const [language, page] = split(pageData.relativePath)
    const path = page.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
    const address = (l: Language) => `${site}/${l === 'en' ? '' : `${l}/`}${path}`
    const url = address(language)
    pageData.description ||= summary(pageData.relativePath) ?? description
    const game = page.startsWith('game/')
    const product = game ? gameTitle : title
    const name = pageData.title === product ? product : `${pageData.title} | ${product}`
    if (game) pageData.titleTemplate ??= `:title | ${gameTitle}`
    pageData.frontmatter.head ??= []
    pageData.frontmatter.head.push(
      ...all.map((l): [string, Record<string, string>] => ['link', { rel: 'alternate', hreflang: codes[l] ?? l, href: address(l) }]),
      ['link', { rel: 'alternate', hreflang: 'x-default', href: address('en') }],
      ['link', { rel: 'canonical', href: url }],
      ['meta', { property: 'og:url', content: url }],
      ['meta', { property: 'og:title', content: name }],
      ['meta', { property: 'og:description', content: pageData.description }],
      ['meta', { property: 'og:image', content: `${site}/${game ? 'game/og.jpg' : 'og.png'}` }]
    )
  },
  // The game pages have their own look from the first picture on.
  transformHtml(code, _, { pageData }) {
    if (split(pageData.relativePath)[1].startsWith('game/')) return code.replace('<html ', '<html class="game dark" ').replace(`${base}favicon.svg`, `${base}game/icon.svg`)
  },
  buildEnd(config) {
    const address = new URL(base, site).href
    assistantPages(docs, config.outDir, address, [...sidebar, ...gameSidebar])
  },
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }],
    ['meta', { name: 'theme-color', content: '#0B0D14' }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:site_name', content: title }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }]
  ],
  markdown: {
    theme: { light: 'github-light', dark: 'github-dark' },
    config(md) {
      md.core.ruler.push('repository-links', (state) => {
        const page = state.env.path ?? join(docs, state.env.relativePath ?? 'index.md')
        for (const token of state.tokens) {
          // Rustdoc attributes such as compile_fail are not languages.
          if (token.type === 'fence' && (token.info.startsWith('compile_fail') || token.info.startsWith('rust,'))) token.info = 'rust'
          for (const child of token.children ?? [])
            if (child.type === 'link_open') {
              const href = child.attrGet('href')
              if (href) child.attrSet('href', sourceLink(href, page))
            }
        }
      })
    }
  },
  themeConfig: {
    logo: '/icon.svg',
    search: {
      provider: 'local',
      options: {
        locales: Object.fromEntries(all.map((l) => [l === 'en' ? 'root' : l, searchWords(l)])),
        miniSearch: {
          // Chinese and Japanese have no spaces. Find them by each letter.
          options: { tokenize: (text: string) => text.match(/[\u3040-\u30ff\u3400-\u9fff]|[^\s\p{P}\u3040-\u30ff\u3400-\u9fff]+/gu) ?? [] }
        }
      }
    },
    socialLinks: [{ icon: 'github', link: repo }],
  }
})
