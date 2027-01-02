<script setup lang="ts">
import { computed, ref } from 'vue'
import { useWords } from './words'

const command = 'cargo install rnkit --locked'
const copied = ref(false)
async function copy() {
  await navigator.clipboard.writeText(command)
  copied.value = true
  setTimeout(() => (copied.value = false), 1600)
}

const { words, root } = useWords()
const say = computed(() => words.value.home)
const pages = ['characters', 'physics', 'graphics', 'animation', 'sound', 'story', 'ai', 'saves', 'multiplayer']
const speed = [84, 87, 114, 111]
// A command stands between backticks.
const pieces = (text: string) => text.split('`')
</script>

<template>
  <div class="gh">
    <header class="gh-hero">
      <img src="/game/skyreach.webp" :alt="say.heroAlt" width="2200" height="1233" fetchpriority="high">
      <div class="gh-hero-text">
        <h1>{{ say.title }}</h1>
        <p>{{ say.lead }}</p>
        <div class="gh-actions">
          <a class="gh-go" :href="`${root}/game/start`">{{ say.go }}</a>
          <button type="button" class="gh-copy" @click="copy"><code>{{ command }}</code><span aria-live="polite">{{ copied ? say.copied : say.copy }}</span></button>
        </div>
      </div>
    </header>

    <section class="gh-pair">
      <figure>
        <img src="/game/bloomfall.webp" :alt="say.flatAlt" width="1800" height="1009" loading="lazy">
        <figcaption>{{ say.flat }}</figcaption>
      </figure>
      <figure>
        <img src="/game/skyreach-boss.webp" :alt="say.deepAlt" width="1500" height="841" loading="lazy">
        <figcaption>{{ say.deep }}</figcaption>
      </figure>
    </section>

    <section class="gh-studio">
      <div class="gh-words">
        <h2>{{ say.studio[0] }}</h2>
        <p>{{ say.studio[1] }}</p>
        <p>{{ say.studio[2] }}</p>
        <a :href="`${root}/game/studio`">{{ say.studio[3] }}</a>
      </div>
      <img src="/game/studio-3d.webp" :alt="say.studioAlt" width="1900" height="1197" loading="lazy">
    </section>

    <section class="gh-code">
      <div class="gh-words">
        <h2>{{ say.code[0] }}</h2>
        <p>{{ say.code[1] }}</p>
        <p>{{ say.code[2] }}</p>
        <a :href="`${root}/game/code`">{{ say.code[3] }}</a>
      </div>
      <div class="gh-snippet vp-doc"><slot name="code" /></div>
    </section>

    <section class="gh-parts">
      <h2>{{ say.partsTitle }}</h2>
      <ul>
        <li v-for="(page, i) in pages" :key="page">
          <a :href="`${root}/game/${page}`"><strong>{{ say.parts[i][0] }}</strong><span>{{ say.parts[i][1] }}</span></a>
        </li>
      </ul>
    </section>

    <section class="gh-speed">
      <div class="gh-words">
        <h2>{{ say.speedTitle }}</h2>
        <p><template v-for="(piece, i) in pieces(say.speedText)" :key="i"><code v-if="i % 2">{{ piece }}</code><template v-else>{{ piece }}</template></template></p>
        <a :href="`${root}/game/performance`">{{ say.speedLink }}</a>
      </div>
      <dl>
        <div v-for="(value, i) in speed" :key="value"><dt>{{ say.speed[i] }}</dt><dd>{{ value }}</dd></div>
      </dl>
    </section>

    <section class="gh-end">
      <h2>{{ say.endTitle }}</h2>
      <div class="vp-doc"><slot name="start" /></div>
      <p>{{ say.endText }} <a :href="`${root}/game/release#what-has-been-tried`">{{ say.endLink }}</a></p>
    </section>
  </div>
</template>
