<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { clock } from './clock'
import { light } from './light'
import { useWords } from './words'
import { marble, type Marble } from './marble'

const { words, root } = useWords()
const say = computed(() => words.value.home)
const pages = ['characters', 'physics', 'graphics', 'animation', 'sound', 'story', 'ai', 'saves', 'multiplayer']
// Milliseconds of both sides, which work at the same time.
const speed = [[6.4, 12.2], [11.6, 8.4], [3.7, 9.1], [4.0, 9.4]]
const colors = ['#ffdcb0', '#ff9d6e', '#ff8fa3', '#8fc1ff', '#7be0bd', '#ffffff']
const lamp = reactive({ color: colors[0], brightness: 1, spin: 1 })
const rate = ref(0)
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
const builds = [['Mac', 'macos'], ['Windows', 'windows'], ['iPhone, iPad', 'ios'], ['Android', 'android']]
const stop: (() => void)[] = []
onMounted(() => {
  const end = light(scene.value!, lamp, () => (lit.value = true), (fps) => (rate.value = fps))
  if (end) stop.push(end)
  game = marble(ground.value!, (n) => (stars.value = n))
  if (game) stop.push(game.stop)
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
      <form class="gh-inspector" @submit.prevent>
        <div class="bar"><strong>Inspector</strong><span>#1</span></div>
        <div class="name">Point light</div>
        <div class="field"><span>{{ say.lamp[0] }}</span>
          <div class="swatches">
            <label v-for="c in colors" :key="c" :style="{ background: c }"><input v-model="lamp.color" type="radio" name="lamp" :value="c" :aria-label="c"></label>
          </div>
        </div>
        <label class="field"><span>{{ say.lamp[1] }}</span><input v-model.number="lamp.brightness" type="range" min="0.15" max="1.8" step="0.01"><output>{{ lamp.brightness.toFixed(2) }}</output></label>
        <label class="field"><span>{{ say.lamp[2] }}</span><input v-model.number="lamp.spin" type="range" min="0" max="6" step="0.1"><output>{{ lamp.spin.toFixed(1) }}</output></label>
      </form>
      <div class="gh-status"><span>{{ say.lamp[3] }}</span><span class="who">{{ say.lamp[4] }}</span><span v-if="rate" class="rate">{{ rate }} fps</span></div>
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
        <div class="screen">
          <div class="sys" aria-hidden="true">
            <b>9:41</b><i></i>
            <svg viewBox="0 0 68 14" fill="currentColor"><rect y="8.5" width="3" height="4.500" rx=".8" /><rect x="4.700" y="6" width="3" height="7" rx=".8" /><rect x="9.400" y="3.500" width="3" height="9.500" rx=".8" /><rect x="14.100" y="1" width="3" height="12" rx=".8" /><path d="M29.500 3.200c2.300 0 4.400.9 6 2.400l1.200-1.300A10.400 10.400 0 0 0 29.500 1.400c-2.800 0-5.300 1.100-7.200 2.900l1.200 1.300a8.600 8.600 0 0 1 6-2.400zm0 3.900c1.300 0 2.500.5 3.400 1.300l1.200-1.300a6.700 6.700 0 0 0-9.200 0l1.200 1.300a5 5 0 0 1 3.400-1.300zm0 3.700-1.900 0 1.900 2.100 1.900-2.100z" /><rect x="42.500" y="1.500" width="21" height="11" rx="3.300" fill="none" stroke="currentColor" stroke-opacity=".4" /><rect x="44" y="3" width="18" height="8" rx="2" /><path d="M65 5v4c.8-.3 1.300-1.100 1.300-2S65.800 5.300 65 5z" fill-opacity=".5" /></svg>
          </div>
          <p class="shop">{{ say.demo[6] }}</p>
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
            <svg viewBox="0 0 24 24"><path d="M4 10.5 12 4l8 6.500V19a1 1 0 0 1-1 1h-4.500v-5.500h-5V20H5a1 1 0 0 1-1-1z" /></svg>
            <svg viewBox="0 0 24 24"><path d="M6 4v7a2.500 2.500 0 0 0 5 0V4M8.500 4v16M17.500 20v-6.500M17.500 13.500c-2 0-3-1.800-3-4.500 0-3 1.300-5 3-5z" /></svg>
            <svg viewBox="0 0 24 24" class="here"><path d="M5 9h12v5.500A4.500 4.500 0 0 1 12.500 19h-3A4.500 4.500 0 0 1 5 14.500zM17 10.500h1.200a2.300 2.300 0 0 1 0 4.600H17M8.500 3.500c-.8 1 .8 1.700 0 2.900M12.500 3.500c-.8 1 .8 1.700 0 2.900" /></svg>
            <svg viewBox="0 0 24 24"><path d="M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.500 20c.6-3.700 3.700-5.500 7.500-5.500s6.900 1.800 7.500 5.500" /></svg>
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
