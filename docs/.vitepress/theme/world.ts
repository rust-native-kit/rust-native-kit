// A small island of blocks in a screen of an app. The app can raise the hill,
// and hears about each block that somebody raises.
type Cell = { i: number; j: number; h: number; y: number; wait: number; water: boolean; tree: boolean; house: boolean }
type Point = [number, number]
const SIZE = 11
const GROUND: Record<number, [string, string, string]> = {
  1: ['#a9cf8c', '#86aa72', '#6b9162'],
  2: ['#c2da98', '#97b27a', '#7a986a'],
  3: ['#e3dcc0', '#bdb294', '#a0957c'],
  4: ['#f6f0de', '#cfc4a8', '#b0a58b']
}

function land(): Cell[] {
  const cells: Cell[] = []
  const trees = ['8,7', '7,9', '2,6', '4,9', '9,5', '1,5', '5,1']
  for (let i = 0; i < SIZE; i++)
    for (let j = 0; j < SIZE; j++) {
      const far = Math.hypot(i - 5, j - 5)
      if (far > 5.3) continue
      const hill = Math.hypot(i - 3, j - 3.2)
      const h = hill < 1.1 ? 4 : hill < 2 ? 3 : hill < 2.9 ? 2 : 1
      cells.push({
        i, j, h, y: 0, wait: far * 0.09 + ((i * 7 + j * 13) % 5) * 0.03,
        water: i >= 6 && j >= 2 && j <= 5 && h === 1 && i + j < 12,
        tree: trees.includes(`${i},${j}`), house: i === 3 && j === 3
      })
    }
  return cells
}

export interface Island {
  raise(): void
  stop(): void
}

export function island(canvas: HTMLCanvasElement, raised: () => void): Island {
  const pen = canvas.getContext('2d')!
  const cells = land()
  const order = [...cells].sort((a, b) => a.i + a.j - b.i - b.j)
  const at = (i: number, j: number) => cells.find((c) => c.i === i && c.j === j)
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let [s, ox, oy, frame, last, age, seen] = [40, 0, 0, 0, 0, 0, false]
  let under: Cell | undefined
  const walk = { from: at(5, 6)!, to: at(5, 6)!, part: 0 }
  const place = (i: number, j: number, z: number): Point => [ox + (i - j) * s, oy + (i + j) * s * 0.5 - z * s * 0.62]
  function area(fill: string, ...points: Point[]) {
    pen.fillStyle = pen.strokeStyle = fill
    pen.beginPath()
    points.forEach(([x, y], n) => (n ? pen.lineTo(x, y) : pen.moveTo(x, y)))
    pen.closePath()
    pen.fill()
    pen.lineWidth = 0.6
    pen.stroke()
  }
  function block(i: number, j: number, low: number, high: number, wide: number, [top, left, right]: [string, string, string]) {
    const [a, x, y] = [wide / 2, i + 0.5, j + 0.5]
    area(left, place(x - a, y + a, low), place(x + a, y + a, low), place(x + a, y + a, high), place(x - a, y + a, high))
    area(right, place(x + a, y - a, low), place(x + a, y + a, low), place(x + a, y + a, high), place(x + a, y - a, high))
    area(top, place(x - a, y - a, high), place(x + a, y - a, high), place(x + a, y + a, high), place(x - a, y + a, high))
  }
  function onward() {
    walk.from = walk.to
    walk.part = 0
    const ways = [[1, 0], [-1, 0], [0, 1], [0, -1]]
      .map(([x, y]) => at(walk.from.i + x, walk.from.j + y))
      .filter((c): c is Cell => !!c && !c.water && !c.tree && !c.house && Math.abs(c.h - walk.from.h) < 2)
    if (ways.length) walk.to = ways[Math.floor(Math.random() * ways.length)]
  }
  function draw(now: number) {
    frame = 0
    const dt = last ? Math.min((now - last) / 1000, 0.05) : 0
    last = now
    age = calm.matches ? 9 : age + dt
    const ratio = Math.min(devicePixelRatio, 2)
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    if (canvas.width !== Math.round(w * ratio) || canvas.height !== Math.round(h * ratio))
      [canvas.width, canvas.height] = [Math.round(w * ratio), Math.round(h * ratio)]
    pen.setTransform(ratio, 0, 0, ratio, 0, 0)
    pen.clearRect(0, 0, w, h)
    s = Math.min(w / 20.4, h / 12.8)
    ox = w / 2
    oy = h / 2 - s * 4.5
    if (!calm.matches && age > 1.8) walk.part += dt * 1.5
    if (walk.part >= 1) onward()
    const ease = walk.part * walk.part * (3 - 2 * walk.part)
    const mi = walk.from.i + (walk.to.i - walk.from.i) * ease
    const mj = walk.from.j + (walk.to.j - walk.from.j) * ease
    const front = Math.max(walk.from.i, walk.to.i) + Math.max(walk.from.j, walk.to.j)
    for (const c of order) {
      const grown = Math.min(1, Math.max(0, (age - c.wait) * 1.4))
      const e = 1 - (1 - grown) ** 3
      const goal = ((c.water ? 0.62 : c.h) + (under === c ? 0.16 : 0)) * e
      c.y += (goal - c.y) * (calm.matches ? 1 : 1 - Math.exp(-dt * 11))
      if (!grown) continue
      pen.globalAlpha = Math.min(1, grown * 2.5)
      const [z, low] = [c.y, -1.2 - (1 - e) * 2.5]
      if (c.water) {
        block(c.i, c.j, low, z + Math.sin(age * 1.3 + c.i * 1.1 + c.j * 0.8) * 0.03, 1, ['#7fc3d4', '#5d9fb4', '#4b889f'])
      } else {
        const ground = GROUND[Math.max(1, Math.min(4, Math.round(c.h)))]
        block(c.i, c.j, low, z - 0.22, 1, [ground[0], '#b39372', '#8f7358'])
        block(c.i, c.j, z - 0.22, z, 1, ground)
        if (under === c) area('rgba(255,255,255,.34)', place(c.i, c.j, z), place(c.i + 1, c.j, z), place(c.i + 1, c.j + 1, z), place(c.i, c.j + 1, z))
      }
      const up = Math.min(1, Math.max(0, (age - c.wait - 0.8) * 2))
      if (c.tree && up) {
        block(c.i, c.j, z, z + 0.45 * up, 0.16, ['#8a6a4c', '#7b5c41', '#664b35'])
        block(c.i, c.j, z + 0.4 * up, z + 1.15 * up, 0.66 * up, ['#e98f76', '#cf715d', '#b65c4c'])
        block(c.i, c.j, z + 1.15 * up, z + 1.6 * up, 0.38 * up, ['#f2a488', '#d98069', '#c06a57'])
      }
      if (c.house && up) {
        block(c.i, c.j, z, z + 1.15 * up, 0.72, ['#ffffff', '#f1ece0', '#d8d0bf'])
        block(c.i, c.j, z + 1.15 * up, z + 1.4 * up, 0.84, ['#35506b', '#2c4359', '#22364a'])
        block(c.i, c.j, z + 1.4 * up, z + 1.95 * up, 0.3, ['#ffd27a', '#ffbf52', '#eda63a'])
      }
      if (age > 1.8 && c.i + c.j === front && (c === walk.from || c === walk.to)) {
        const floor = walk.from.y + (walk.to.y - walk.from.y) * ease
        const foot = floor + Math.sin(Math.min(1, walk.part) * Math.PI) * (walk.from === walk.to ? 0 : 0.5)
        const [x, y] = place(mi + 0.5, mj + 0.5, floor)
        pen.fillStyle = 'rgba(22,32,43,.2)'
        pen.beginPath()
        pen.ellipse(x, y, s * 0.27, s * 0.13, 0, 0, 7)
        pen.fill()
        block(mi, mj, foot, foot + 0.62, 0.36, ['#ff7a59', '#ef6244', '#d4502f'])
        block(mi, mj, foot + 0.62, foot + 1.02, 0.42, ['#ffe3c8', '#f4cfae', '#dfb692'])
      }
      pen.globalAlpha = 1
    }
    if (!calm.matches) next()
  }
  const next = () => {
    if (!frame && seen && !document.hidden) frame = requestAnimationFrame(draw)
  }
  const wake = () => {
    last = 0
    next()
  }
  function find(e: PointerEvent) {
    const box = canvas.getBoundingClientRect()
    const [x, y] = [(e.clientX - box.left - ox) / s, (e.clientY - box.top - oy) / (s * 0.5)]
    let found: Cell | undefined
    for (const c of order) {
      const z = c.y * 1.24
      if (Math.floor((x + y + z) / 2) === c.i && Math.floor((y + z - x) / 2) === c.j) found = c
    }
    return found && !found.water && !found.house ? found : undefined
  }
  const move = (e: PointerEvent) => {
    under = e.pointerType === 'mouse' ? find(e) : undefined
    canvas.style.cursor = under ? 'pointer' : ''
    if (calm.matches) wake()
  }
  const leave = () => (under = undefined)
  function lift(c: Cell) {
    c.h = (c.h % 4) + 1
    raised()
    if (calm.matches) wake()
  }
  const press = (e: MouseEvent) => {
    const c = find(e as PointerEvent)
    if (c) lift(c)
  }
  const watch = new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting
    wake()
  }, { threshold: 0.15 })
  watch.observe(canvas)
  const size = new ResizeObserver(wake)
  size.observe(canvas)
  canvas.addEventListener('pointermove', move)
  canvas.addEventListener('pointerleave', leave)
  canvas.addEventListener('click', press)
  document.addEventListener('visibilitychange', wake)
  // The lowest blocks next to the house come first.
  function raise() {
    const near = (c: Cell) => Math.hypot(c.i - 3, c.j - 3.2)
    const free = cells.filter((c) => !c.water && !c.house && !c.tree && c.h < 4 && c !== walk.from && c !== walk.to)
    const [first] = free.sort((a, b) => near(a) + a.h * 0.8 - near(b) - b.h * 0.8)
    if (first) lift(first)
  }
  const stop = () => {
    cancelAnimationFrame(frame)
    watch.disconnect()
    size.disconnect()
    document.removeEventListener('visibilitychange', wake)
  }
  return { raise, stop }
}
