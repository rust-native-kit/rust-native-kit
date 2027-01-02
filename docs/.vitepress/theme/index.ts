import type { Theme } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import GameHome from './GameHome.vue'
import Layout from './Layout.vue'
import './brand.css'
import './game.css'

export default {
  extends: DefaultTheme,
  Layout,
  enhanceApp({ app }) {
    app.component('GameHome', GameHome)
  }
} satisfies Theme
