<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { clock } from './clock'
import { light } from './light'
import { useWords } from './words'
import { island, type Island } from './world'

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
const raised = ref(0)
let game: Island | undefined
const builds = [['Mac', 'macos'], ['Windows', 'windows'], ['iPhone, iPad', 'ios'], ['Android', 'android']]
const stop: (() => void)[] = []
onMounted(() => {
  const end = light(scene.value!, lamp, () => (lit.value = true), (fps) => (rate.value = fps))
  if (end) stop.push(end)
  game = island(ground.value!, () => raised.value++)
  stop.push(game.stop, clock(jump.value!))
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
        <div class="top"><strong>{{ say.demo[0] }}</strong></div>
        <p aria-live="polite">{{ say.demo[1] }}<b>{{ raised }}</b></p>
        <canvas ref="ground" role="img" :aria-label="say.demo[0]"></canvas>
        <button type="button" @click="game?.raise()">{{ say.demo[2] }}</button>
        <div class="line">{{ say.demo[4] }}</div>
        <div class="line">{{ say.demo[3] }}</div>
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
