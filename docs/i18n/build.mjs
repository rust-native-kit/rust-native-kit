// Makes the pages of the site in other languages.
//
//     node i18n/build.mjs            write docs/<language>/ before the site is built
//     node i18n/build.mjs --source   write target/i18n/, the text to translate
//     node i18n/build.mjs --check [language]
//
// A translation is docs/i18n/<language>/<page>.md. It holds the words only. A
// line such as %%code 3%% stands for the third block of code of the English
// page, so the code is the same in every language. The first line names the
// English text that was translated. When that changes, --check lists the page.
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

export const languages = ['ko', 'ja', 'zh', 'es', 'pt', 'de', 'fr', 'ru']
const docs = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const i18n = join(docs, 'i18n')
const work = resolve(docs, '../target/i18n')
// For people who work on the kit itself. They stay in English.
const english = new Set(['benchmarks.md', 'counter.md', 'native/sdk-updates.md', 'release.md', 'sdk.md', 'swift.md', 'transition-testing.md'])

function pages(dir = docs) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) return ['node_modules', '.vitepress', 'public', 'i18n', ...languages].includes(entry.name) ? [] : pages(path)
    return entry.name.endsWith('.md') && !entry.name.endsWith('.ko.md') ? [relative(docs, path).replaceAll('\\', '/')] : []
  }).sort()
}
const read = (file) => readFileSync(file, 'utf8').replaceAll('\r\n', '\n')

/** An English page as its words, and its blocks of code. */
function source(page) {
  const file = join(docs, page)
  const text = read(file).replace(/<!--@include: (.*?)-->/g, (_, path) => read(resolve(dirname(file), path.trim())).trim())
  const code = []
  const words = text.replace(/^```[^\n]*\n[\s\S]*?^```$/gm, (block) => `%%code ${code.push(block)}%%`)
  return { words, code, hash: createHash('sha256').update(words).digest('hex').slice(0, 12) }
}
function translation(language, page) {
  const file = join(i18n, language, page)
  if (!existsSync(file)) return
  const text = read(file)
  const first = /^<!-- english: ([0-9a-f]{12}) -->\n/.exec(text)
  return { hash: first?.[1], words: first ? text.slice(first[0].length) : text }
}

const headings = (words) => [...words.matchAll(/^(#{1,6}) (.+)$/gm)].map((m) => ({ level: m[1].length, text: m[2] }))
/** The anchor that the site gives an English heading. */
const slug = (text) =>
  text.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/<[^>]+>/g, '').replace(/[`*_]/g, '').normalize('NFKD').replace(/[\u0300-\u036F]/g, '')
    .replace(/[\u0000-\u001f]/g, '').replace(/[\s~`!@#$%^&*()\-_+=[\]{}|\\;:"'“”‘’<>,.?/]+/g, '-').replace(/-{2,}/g, '-').replace(/^-+|-+$/g, '').replace(/^(\d)/, '_$1').toLowerCase()
const all = (words, pattern) => [...words.matchAll(pattern)].map((m) => m[1]).sort()

function problems(language, page) {
  const from = source(page)
  const to = translation(language, page)
  if (!to) return ['is missing']
  const found = []
  if (to.hash !== from.hash) found.push(to.hash ? 'is older than the English page' : 'does not name its English text')
  const same = (what, a, b) => {
    if (JSON.stringify(a) === JSON.stringify(b)) return
    const lost = a.filter((x) => !b.includes(x)), extra = b.filter((x) => !a.includes(x))
    found.push(`${what}: ${a.length} in English, ${b.length} here${lost.length ? `, without ${lost.slice(0, 6).join(' | ')}` : ''}${extra.length ? `, and new ${extra.slice(0, 6).join(' | ')}` : ''}`)
  }
  const marks = (words) => [...words.matchAll(/^%%code \d+%%$/gm)].map((m) => m[0])
  same('code marks', marks(from.words), marks(to.words))
  same('headings', headings(from.words).map((h) => '#'.repeat(h.level)), headings(to.words).map((h) => '#'.repeat(h.level)))
  same('links', all(from.words, /\]\(([^)\s]+)\)/g), all(to.words, /\]\(([^)\s]+)\)/g))
  // A line may break inside a piece of code, but a paragraph may not.
  const pieces = (words) => all(words, /(?<!`)`((?:[^`\n]|\n(?!\n))+)`(?!`)/g).map((code) => code.replace(/\s+/g, ' ')).sort()
  same('inline code', pieces(from.words), pieces(to.words))
  const rows = (words) => [...words.matchAll(/^\|.*\|$/gm)].map((m) => String(m[0].replace(/\\\||`[^`]*`/g, '').split('|').length))
  same('table rows', rows(from.words), rows(to.words))
  return found
}

function finish(words, from, page, language) {
  const names = headings(from.words).map((h) => slug(h.text))
  const used = new Map()
  let n = 0
  let text = words.replace(/^(#{1,6}) (.+)$/gm, (line) => {
    let name = names[n++] ?? ''
    const times = used.get(name) ?? 0
    used.set(name, times + 1)
    if (times) name += `-${times}`
    return name && !/\{#.*\}$/.test(line) ? `${line} {#${name}}` : line
  })
  // Pages of the site are in the folder of the language. Files are not.
  const local = (path) => (/^\/(?!.*\.(webp|png|jpg|svg|txt)$)/.test(path) ? `/${language}${path}` : path)
  text = text.replace(/\]\((\/[^)\s]*)\)/g, (_, path) => `](${local(path)})`)
  text = text.replace(/^---\n[\s\S]*?\n---\n/, (front) => front
    .replace(/(link: )(\/\S*)/g, (_, key, path) => key + local(path))
    // A colon in a sentence would begin a new key.
    .replace(/^([ -]*\w+: )(?!["'])(.*(?:: |:$| #).*)$/gm, (_, key, value) => key + JSON.stringify(value)))
  return text.replace(/^%%code (\d+)%%$/gm, (_, number) => from.code[number - 1])
}

const mode = process.argv[2]
const wanted = pages()
if (mode === '--source') {
  rmSync(work, { recursive: true, force: true })
  for (const page of wanted.filter((p) => !english.has(p))) {
    const { words, hash } = source(page)
    mkdirSync(dirname(join(work, page)), { recursive: true })
    writeFileSync(join(work, page), `<!-- english: ${hash} -->\n${words}`)
  }
  console.log(`Wrote ${work}`)
} else if (mode === '--check') {
  let bad = 0
  for (const language of process.argv[3] ? [process.argv[3]] : languages)
    for (const page of wanted.filter((p) => !english.has(p)))
      for (const problem of problems(language, page)) {
        bad++
        console.log(`${language}/${page} ${problem}`)
      }
  console.log(bad ? `${bad} to correct` : 'Every translation matches its English page')
  process.exitCode = bad ? 1 : 0
} else {
  for (const language of languages) {
    rmSync(join(docs, language), { recursive: true, force: true })
    const note = JSON.parse(read(join(i18n, 'ui', `${language}.json`))).notes
    for (const page of wanted) {
      const from = source(page)
      const to = translation(language, page)
      let text = finish(to?.words ?? from.words, from, page, language)
      const say = !to ? note.english : to.hash !== from.hash ? note.older : ''
      // Below the title, or first on a page that has none.
      if (say && !/^layout: /m.test(text.slice(0, 200)))
        text = /^# .*$/m.test(text) ? text.replace(/^# .*$/m, (title) => `${title}\n\n::: info\n${say.replace('%', `/${page.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')}`)}\n:::`) : text
      mkdirSync(dirname(join(docs, language, page)), { recursive: true })
      writeFileSync(join(docs, language, page), text)
    }
  }
  console.log(`Wrote ${languages.length} languages`)
}
