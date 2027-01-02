<script setup lang="ts">
import { useData, useRoute } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import { computed, nextTick, onMounted, watch } from 'vue'

// The game engine has a look of its own. Its pages are always dark.
const { isDark } = useData()
const route = useRoute()
const game = computed(() => route.path.startsWith('/game/'))
const links = [
  { text: 'Start', link: '/game/start' },
  { text: 'Studio', link: '/game/studio' },
  { text: 'Guide', link: '/game/code' },
  { text: 'Release', link: '/game/release' }
]

function dress() {
  const root = document.documentElement.classList
  root.toggle('game', game.value)
  root.toggle('dark', game.value || isDark.value)
}
onMounted(() => {
  watch([game, isDark], () => nextTick(dress), { immediate: true })
})
</script>

<template>
  <DefaultTheme.Layout>
    <template #nav-bar-content-before>
      <nav v-if="game" class="game-links" aria-label="Game engine">
        <a class="game-brand" href="/game/">RNKit Game</a>
        <a v-for="l in links" :key="l.link" :href="l.link" :class="{ on: route.path.startsWith(l.link) }">{{ l.text }}</a>
      </nav>
    </template>
    <template #nav-bar-content-after>
      <a v-if="game" class="switch" href="/">Apps</a>
      <a v-else class="switch to-game" href="/game/">Game</a>
    </template>
    <template #nav-screen-content-before>
      <nav v-if="game" class="game-screen" aria-label="Game engine">
        <a href="/game/">RNKit Game</a>
        <a v-for="l in links" :key="l.link" :href="l.link">{{ l.text }}</a>
        <a href="/">Rust Native Kit for apps</a>
      </nav>
    </template>
  </DefaultTheme.Layout>
</template>
