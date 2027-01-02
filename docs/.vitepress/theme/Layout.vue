<script setup lang="ts">
import { useData, useRoute } from 'vitepress'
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
}
onMounted(() => {
  watch([game, isDark, root], () => nextTick(dress), { immediate: true })
})
</script>

<template>
  <DefaultTheme.Layout>
    <template #nav-bar-title-after>
      <b v-if="game" class="game-brand">RNKit Game</b>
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
