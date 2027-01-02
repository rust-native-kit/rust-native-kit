<script setup lang="ts">
import { useData, useRoute, withBase } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import { computed, nextTick, onMounted, watch } from 'vue'
import { useWords } from './words'

// The game engine has a look of its own. Its pages are always dark.
const { isDark } = useData()
const route = useRoute()
const { words, root } = useWords()
const game = computed(() => route.path.startsWith(`${root.value}/game/`))
const say = computed(() => words.value.switch)
const links = computed(() => [
  { text: say.value.start, link: `${root.value}/game/start` },
  { text: say.value.studio, link: `${root.value}/game/studio` },
  { text: say.value.guide, link: `${root.value}/game/code` },
  { text: say.value.release, link: `${root.value}/game/release` }
])

function dress() {
  const list = document.documentElement.classList
  list.toggle('game', game.value)
  list.toggle('dark', game.value || isDark.value)
  // The name at the top leads to the first page of its own section.
  document.querySelector('.VPNavBarTitle a')?.setAttribute('href', game.value ? `${root.value}/game/` : `${root.value}/`)
  document.querySelector('link[rel=icon]')?.setAttribute('href', withBase(game.value ? '/game/icon.svg' : '/favicon.svg'))
}
onMounted(() => {
  watch([game, isDark, root], () => nextTick(dress), { immediate: true })
})
</script>

<template>
  <DefaultTheme.Layout>
    <template #nav-bar-title-after>
      <b v-if="game" class="game-brand"><svg viewBox="0 0 20 20" aria-hidden="true"><path fill="#ffc483" d="M1 5 10 .5 19 5 14.5 7.3 10 5 5.6 7.300z" /><path fill="#fb8b44" d="M1 7 5 9V13.2L9 15.4V19.6L1 15.400z" /><path fill="#ffb564" d="M7 10 19 7V15.4L11 19.6V15.4L15 13.2V11.9L10.5 13.200z" /></svg>RNKit Game</b>
    </template>
    <template #nav-bar-content-before>
      <nav v-if="game" class="game-links" :aria-label="say.nav">
        <a v-for="l in links" :key="l.link" :href="l.link" :class="{ on: route.path.startsWith(l.link) }">{{ l.text }}</a>
      </nav>
    </template>
    <template #nav-bar-content-after>
      <a v-if="game" class="switch" :href="`${root}/`">{{ say.apps }}</a>
      <a v-else class="switch to-game" :href="`${root}/game/`">{{ say.game }}</a>
    </template>
    <template #nav-screen-content-before>
      <nav v-if="game" class="game-screen" :aria-label="say.nav">
        <a :href="`${root}/game/`">RNKit Game</a>
        <a v-for="l in links" :key="l.link" :href="l.link">{{ l.text }}</a>
        <a :href="`${root}/`">{{ say.home }}</a>
      </nav>
    </template>
  </DefaultTheme.Layout>
</template>
