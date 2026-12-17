import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'

interface Entry { text: string; link?: string; items?: Entry[] }

/** The text of a page without the parts that only the site understands. */
function page(docs: string, link: string) {
  const file = join(docs, `${link.endsWith('/') ? link + 'index' : link}.md`)
  const text = readFileSync(file, 'utf8').replace(/^---\n[\s\S]*?\n---\n/, '')
  return text.replace(/<!--@include: (.*?)-->/g, (_, path) =>
    readFileSync(resolve(dirname(file), path.trim()), 'utf8')
  )
}

/**
 * Plain text for AI assistants: an index, every page as Markdown, and one file
 * with the guide that each new app also gets.
 */
export function assistantPages(docs: string, out: string, site: string, sidebar: Entry[]) {
  const guide = readFileSync(resolve(docs, '../tools/rnkit-build/templates/ai.md'), 'utf8')
  const rules = guide.slice(guide.indexOf('## ')).trim()
  const intro =
    '# Rust Native Kit\n\n> Native apps in Rust for iOS, Android, macOS, Windows and the web. Each view is a control of the platform.\n'
  let index = `${intro}\nStart with the [guide and all pages in one file](${site}llms-full.txt). It lists the mistakes to avoid.\n`
  let full = `${intro}\n${rules}\n`
  for (const { text: title, items = [] } of sidebar) {
    index += `\n## ${title}\n\n`
    for (const { text, link } of items) {
      if (!link?.startsWith('/')) continue
      const body = page(docs, link)
      const path = `${link.endsWith('/') ? link + 'index' : link}.md`.slice(1)
      const target = join(out, path)
      mkdirSync(dirname(target), { recursive: true })
      writeFileSync(target, body)
      // The first plain paragraph of a page says what it is about.
      const about = body.split('\n\n').find((part) => /^[A-Z`]/.test(part)) ?? ''
      index += `- [${text}](${site}${path}): ${about.replace(/\s+/g, ' ').slice(0, 200)}\n`
      if (!['Project', 'Platform APIs'].includes(title)) full += `\n\n---\n\n${body.trim()}\n`
    }
  }
  writeFileSync(join(out, 'llms.txt'), index)
  writeFileSync(join(out, 'llms-full.txt'), full)
}
