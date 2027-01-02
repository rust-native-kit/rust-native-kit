<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { clock } from './clock'
import { light } from './light'
import { useWords } from './words'
import { marble, type Marble } from './marble'

const { words, root } = useWords()
const say = computed(() => words.value.home)
const pages = ['characters', 'physics', 'graphics', 'animation', 'sound', 'story', 'ai', 'saves', 'multiplayer']
// Milliseconds of both sides, which work at the same time.
const speed = [[6.4, 12.2], [11.6, 8.4], [3.7, 9.1], [4.0, 9.4]]
// A command stands between backticks.
const pieces = (text: string) => text.split('`')

const command = 'cargo install rnkit --locked'
const copied = ref(false)
async function copy() {
  await navigator.clipboard.writeText(command)
  copied.value = true
  setTimeout(() => (copied.value = false), 1600)
}

const [scene, ground, jump] = [ref<HTMLCanvasElement>(), ref<HTMLCanvasElement>(), ref<HTMLCanvasElement>()]
const lit = ref(false)
const stars = ref(0)
let game: Marble | undefined
const star = 'M12 2.6l2.9 5.9 6.5.95-4.7 4.6 1.1 6.5L12 17.5l-5.8 3.05 1.1-6.5-4.7-4.6 6.5-.95z'
const icons = [
  'M4 10.8 12 4.200l8 6.600V19a1.2 1.2 0 0 1-1.2 1.200h-4.300v-5.700h-5v5.700H5.200A1.2 1.2 0 0 1 4 19z',
  'M6 4v6.500a2.7 2.7 0 0 0 5.4 0V4M8.7 4v16M17.8 20v-6.300M17.8 13.700c-2.2 0-3.2-1.8-3.2-4.6 0-3 1.3-5.1 3.2-5.100z',
  'M4.5 9h12.700v5.300a5 5 0 0 1-5 5H9.500a5 5 0 0 1-5-5zM17.2 10.600h1.100a2.4 2.4 0 0 1 0 4.800h-1.200M8.5 3.300c-.9 1.1.9 1.8 0 3M13 3.300c-.9 1.1.9 1.8 0 3',
  'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 20.200c.6-3.7 3.7-5.7 7.5-5.700s6.9 2 7.5 5.7'
]
const builds = [['Mac', 'macos'], ['Windows', 'windows'], ['iPhone, iPad', 'ios'], ['Android', 'android']]
const stop: (() => void)[] = []
onMounted(() => {
  const end = light(scene.value!, () => (lit.value = true))
  if (end) stop.push(end)
  const near = new IntersectionObserver(([entry]) => {
    if (!entry.isIntersecting) return
    near.disconnect()
    game = marble(ground.value!, (n) => (stars.value = n))
    if (game) stop.push(game.stop)
  }, { rootMargin: '600px' })
  near.observe(ground.value!)
  stop.push(() => near.disconnect())
  stop.push(clock(jump.value!))
})
onBeforeUnmount(() => stop.forEach((end) => end()))
</script>

<template>
  <div class="gh">
    <header class="gh-top">
      <canvas ref="scene" :class="{ lit }" aria-hidden="true"></canvas>
      <div class="gh-intro">
        <h1>{{ say.title }}</h1>
        <p>{{ say.lead }}</p>
        <div class="gh-actions">
          <a class="gh-go" :href="`${root}/game/start`">{{ say.go }}</a>
          <button type="button" class="gh-copy" @click="copy"><code>{{ command }}</code><span aria-live="polite">{{ copied ? say.copied : say.copy }}</span></button>
        </div>
      </div>
    </header>

    <section class="gh-studio">
      <h2>{{ say.studio[0] }}</h2>
      <picture>
        <source media="(max-width: 700px)" srcset="/game/studio-3d-phone.webp" width="1213" height="847">
        <img src="/game/studio-3d.webp" :alt="say.studioAlt" width="1900" height="1197" loading="lazy">
      </picture>
      <div class="two">
        <p>{{ say.studio[1] }}</p>
        <p>{{ say.studio[2] }} <a :href="`${root}/game/studio`">{{ say.studio[3] }}</a></p>
      </div>
    </section>

    <section class="gh-code">
      <div class="gh-snippet vp-doc"><slot name="code" /></div>
      <div>
        <h2>{{ say.code[0] }}</h2>
        <p>{{ say.code[1] }}</p>
        <canvas ref="jump" aria-hidden="true"></canvas>
        <p>{{ say.code[2] }} <a :href="`${root}/game/code`">{{ say.code[3] }}</a></p>
      </div>
    </section>

    <section class="gh-app">
      <div class="words">
        <h2>{{ say.app[0] }}</h2>
        <p>{{ say.app[1] }} <a :href="`${root}/game/apps`">{{ say.app[2] }}</a></p>
        <div class="gh-snippet vp-doc"><slot name="app" /></div>
      </div>
      <div class="phone">
        <i class="keys" aria-hidden="true"></i>
        <div class="screen">
          <div class="sys" aria-hidden="true">
            <b>9:41</b><i></i>
            <svg viewBox="0 0 78 14" fill="currentColor">
              <rect y="8" width="3.2" height="4.5" rx="1" /><rect x="5" y="5.8" width="3.2" height="6.7" rx="1" /><rect x="10" y="3.4" width="3.2" height="9.1" rx="1" /><rect x="15" y="1" width="3.2" height="11.5" rx="1" />
              <g fill="none" stroke="currentColor" stroke-width="2"><path d="M25.4 5.100a10.4 10.4 0 0 1 14.2 0" /><path d="M28.1 8a6.5 6.5 0 0 1 8.8 0" /></g><path d="M32.5 12.700l-2.3-2.400a3.4 3.4 0 0 1 4.6 0z" />
              <rect x="47.5" y="1" width="25" height="12" rx="3.8" fill="none" stroke="currentColor" stroke-opacity=".38" /><rect x="49.2" y="2.7" width="21.6" height="8.6" rx="2.3" /><path d="M74 5v4c.9-.3 1.5-1.1 1.5-2S74.9 5.3 74 5z" fill-opacity=".45" />
            </svg>
          </div>
          <div class="head" aria-hidden="true">
            <span><svg viewBox="0 0 24 24"><path d="M14.5 5.5 8 12l6.5 6.5" /></svg></span>
            <b>{{ say.demo[6] }}</b>
            <span><svg viewBox="0 0 24 24" class="dots"><circle cx="5.5" cy="12" r="1.7" /><circle cx="12" cy="12" r="1.7" /><circle cx="18.5" cy="12" r="1.7" /></svg></span>
          </div>
          <p class="when">{{ say.demo[0] }}</p>
          <p class="what">{{ say.demo[1] }}</p>
          <ol><li v-for="(name, i) in say.demo[2]" :key="name" :class="{ past: i === 0, now: i === 1 }">{{ name }}</li></ol>
          <canvas ref="ground" role="img" :aria-label="say.demo[3]"></canvas>
          <div class="coupon" :class="{ won: stars === 3 }">
            <span class="stars" aria-hidden="true"><svg v-for="n in 3" :key="n" viewBox="0 0 24 24" :class="{ got: stars >= n }"><path :d="star" /></svg></span>
            <span aria-live="polite">{{ stars === 3 ? say.demo[4] : say.demo[3] }}</span>
            <button v-if="stars === 3" type="button" @click="game?.again()">{{ say.demo[5] }}</button>
          </div>
          <div class="tabs" aria-hidden="true">
            <span v-for="(name, i) in say.demo[7]" :key="name" :class="{ here: i === 2 }"><svg viewBox="0 0 24 24"><path :d="icons[i]" /></svg>{{ name }}</span>
          </div>
        </div>
      </div>
    </section>

    <section class="gh-out">
      <div>
        <h2>{{ say.out[0] }}</h2>
        <p>{{ say.out[1] }} <a :href="`${root}/game/release`">{{ say.out[2] }}</a></p>
      </div>
      <dl>
        <template v-for="[name, target] in builds" :key="target"><dt>{{ name }}</dt><dd><code>rnkit game build --target {{ target }}</code></dd></template>
        <dt>Server</dt><dd><code>rnkit game server --online</code></dd>
      </dl>
    </section>

    <section class="gh-parts">
      <h2>{{ say.partsTitle }}</h2>
      <div class="columns">
        <p v-for="(page, i) in pages" :key="page"><a :href="`${root}/game/${page}`">{{ say.parts[i][0] }}</a> {{ say.parts[i][1] }}</p>
      </div>
    </section>

    <section class="gh-speed">
      <h2>{{ say.speedTitle }}</h2>
      <p><template v-for="(piece, i) in pieces(say.speedText)" :key="i"><code v-if="i % 2">{{ piece }}</code><template v-else>{{ piece }}</template></template> <a :href="`${root}/game/performance`">{{ say.speedLink }}</a></p>
      <div class="chart" role="img" :aria-label="say.speed.map((n: string, i: number) => `${n}: ${speed[i].join(' / ')} ms`).join(', ')">
        <div class="key"><span>{{ say.bars[0] }}</span><span class="cpu">{{ say.bars[1] }}</span><span class="gpu">{{ say.bars[2] }}</span></div>
        <div v-for="([cpu, gpu], i) in speed" :key="i" class="row">
          <span>{{ say.speed[i] }}</span>
          <div><i class="cpu" :style="{ width: `${(cpu / 16.7) * 100}%` }"></i><b>{{ cpu.toFixed(1) }}</b></div>
          <div><i class="gpu" :style="{ width: `${(gpu / 16.7) * 100}%` }"></i><b>{{ gpu.toFixed(1) }}</b></div>
        </div>
        <div class="limit"><span>16.7 ms, 60 fps</span></div>
      </div>
    </section>

    <section class="gh-end">
      <h2>{{ say.endTitle }}</h2>
      <div class="vp-doc"><slot name="start" /></div>
    </section>
  </div>
</template>
