<script setup lang="ts">
import { ref } from 'vue'

const command = 'cargo install rnkit --locked'
const copied = ref(false)
async function copy() {
  await navigator.clipboard.writeText(command)
  copied.value = true
  setTimeout(() => (copied.value = false), 1600)
}

const parts = [
  ['Characters', '/game/characters', 'Platformers, top-down and third- or first-person characters, cars, ladders and water. Touch sticks, keyboards and controllers.'],
  ['Physics', '/game/physics', 'Rigid bodies, joints with motors, ropes that tear, and collision shapes made from your models. 2D and 3D.'],
  ['Light and landscape', '/game/graphics', 'A sky that follows the sun, shadows, fog, hills, grass, lakes, decals and mirrors of a room.'],
  ['Animation', '/game/animation', 'States, blends and body parts for models, sprite sheets, paper puppets and cutscenes.'],
  ['Sound', '/game/sound', 'Music, voices and effects in space, with echoes, walls that muffle and a clock for rhythm games.'],
  ['Screens and stories', '/game/story', 'Menus, scrolling lists, dialogue, items, quests, a bag and translations.'],
  ['Opponents', '/game/ai', 'Ways around walls and over stairs, behavior written in plain lines, and crowds that make room.'],
  ['Saves', '/game/saves', 'Checked save files with a backup, migrations, and time that passed while the game was closed.'],
  ['Playing together', '/game/multiplayer', 'Prediction, catching up after a bad connection, and encrypted rooms on a server.']
]
const speed = [
  ['10,000 objects with sun and shadows', '84'],
  ['3,000 falling boxes', '87'],
  ['64 lamps over 1,200 objects', '114'],
  ['A small scene with sky and metal', '111']
]
</script>

<template>
  <div class="gh">
    <header class="gh-hero">
      <img src="/game/skyreach.webp" alt="A swordsman walks through a temple court under red trees, in the 3D sample Skyreach" width="2200" height="1235" fetchpriority="high">
      <div class="gh-hero-text">
        <h1>Make the game.<br>Keep it in Rust.</h1>
        <p>RNKit Game is an engine for 2D and 3D games with an editor of its own. The same project runs on Mac, Windows, iPhone and Android.</p>
        <div class="gh-actions">
          <a class="gh-go" href="/game/start">Start a game</a>
          <button type="button" class="gh-copy" @click="copy"><code>{{ command }}</code><span aria-live="polite">{{ copied ? 'Copied' : 'Copy' }}</span></button>
        </div>
      </div>
    </header>

    <section class="gh-pair">
      <figure>
        <img src="/game/bloomfall.webp" alt="A fox swordsman on floating islands in front of a large moon, in the 2D sample Bloomfall" width="1800" height="1008" loading="lazy">
        <figcaption>Bloomfall, a 2D sample: platforms, dashes, a boss.</figcaption>
      </figure>
      <figure>
        <img src="/game/skyreach-boss.webp" alt="A giant warden raises its sword and marks the ground it will hit" width="1500" height="842" loading="lazy">
        <figcaption>Skyreach, a 3D sample: the red field shows where the blow lands.</figcaption>
      </figure>
    </section>

    <section class="gh-studio">
      <div class="gh-words">
        <h2>Build it by hand in Studio</h2>
        <p>Place things, paint tiles, raise hills, connect doors. Press Play and the scene runs in the same window. Stop, and your scene is as it was.</p>
        <p>Run game starts your own Rust code with edits you have not saved yet. Pause it, go one step at a time, and read every value.</p>
        <a href="/game/studio">See what Studio does</a>
      </div>
      <img src="/game/studio-3d.webp" alt="RNKit Studio with a camera made of 317 parts, the list of objects on the left and the settings on the right" width="1900" height="1192" loading="lazy">
    </section>

    <section class="gh-code">
      <div class="gh-words">
        <h2>Write the rules in Rust</h2>
        <p>A game is a struct with an update. It is called 60 or 120 times a second of game time, however fast the screen is, so a jump is the same on every device.</p>
        <p>The same rules run without a window. That is how tests play your levels, and how a server runs a match.</p>
        <a href="/game/code">Read how a game is put together</a>
      </div>
      <div class="gh-snippet vp-doc"><slot name="code" /></div>
    </section>

    <section class="gh-parts">
      <h2>What you don’t have to build</h2>
      <ul>
        <li v-for="[name, link, text] in parts" :key="link">
          <a :href="link"><strong>{{ name }}</strong><span>{{ text }}</span></a>
        </li>
      </ul>
    </section>

    <section class="gh-speed">
      <div class="gh-words">
        <h2>How fast it is</h2>
        <p>Pictures per second on a MacBook Pro with M1 Pro, 1920 × 1080, high settings. The command <code>rnkit game profile</code> measures your own game the same way.</p>
        <a href="/game/performance">All numbers and how to repeat them</a>
      </div>
      <dl>
        <div v-for="[name, value] in speed" :key="name"><dt>{{ name }}</dt><dd>{{ value }}</dd></div>
      </dl>
    </section>

    <section class="gh-end">
      <h2>A character that walks and jumps, in two commands</h2>
      <div class="vp-doc"><slot name="start" /></div>
      <p>The engine is young, and its API still changes between versions. <a href="/game/release#what-has-been-tried">See what has been tried on which device.</a></p>
    </section>
  </div>
</template>
