# Translations of the site

English is the original. `ko`, `ja`, `zh` (simplified), `es`, `pt` (Brazil), `de`, `fr` and `ru` hold the words of each page, and `ui/` the words around the pages. `npm run build` in `docs` makes the pages from them.

```sh
node docs/i18n/build.mjs --source     # writes target/i18n, the English text to translate
node docs/i18n/build.mjs --check ko   # what does not match the English page
```

Translate `target/i18n/<page>` into `docs/i18n/<language>/<page>`, with the same path.

- Keep the first line. It names the English text, so a later change is found.
- Keep each `%%code 3%%` on a line of its own, in the same order. The code comes from the English page.
- Keep inline code, addresses of links, HTML tags and the number of headings, columns and rows. Translate the words of a link.
- In the front matter translate the values of `title`, `titleTemplate`, `description`, `text`, `tagline`, `alt` and `details`. Keep the names of products.
- Names that a person sees in Studio, in a system or in a store are English in the program. Keep them in English and in bold, as `**Run game**`. Explain one in words if it is hard to understand.
- Write as a native speaker explains a tool to a colleague: plain words, short sentences, polite and direct. Do not follow the English sentence by sentence where that sounds foreign. Leave nothing out and add nothing.
- Use one word for one thing on all pages.
- A page that does not exist in a language is shown in English, with a note.
