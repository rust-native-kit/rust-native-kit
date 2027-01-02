import { useData } from 'vitepress'
import { computed } from 'vue'

const files = import.meta.glob('../../i18n/ui/*.json', { eager: true, import: 'default' }) as Record<string, any>

/** The words of the page's language, and the start of its addresses. */
export function useWords() {
  const { localeIndex } = useData()
  const language = computed(() => (localeIndex.value === 'root' ? 'en' : localeIndex.value))
  const words = computed(() => files[`../../i18n/ui/${language.value}.json`])
  const root = computed(() => (language.value === 'en' ? '' : `/${language.value}`))
  return { words, root }
}
