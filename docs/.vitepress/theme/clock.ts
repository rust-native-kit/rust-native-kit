// Three screens show the same jump. Each draws as often as it can, and the
// rules take the same steps for all of them.
const STEP = 1 / 60
const RATES = [30, 60, 120]
const TRACK = (() => {
  const points = [0]
  let [y, v] = [0, 0]
  for (let n = 1; n <= 96; n++) {
    if (n === 12) v = 7.4
    v -= 20 * STEP
    y = Math.max(0, y + v * STEP)
    if (!y) v = 0
    points.push(y)
  }
  return points
})()

export function clock(canvas: HTMLCanvasElement): () => void {
  const pen = canvas.getContext('2d')!
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let [frame, last, time, seen] = [0, 0, 0, false]
  function draw(now: number) {
    frame = 0
    time += last ? Math.min((now - last) / 1000, 0.1) : 0
    last = now
    const ratio = Math.min(devicePixelRatio, 2)
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    ;[canvas.width, canvas.height] = [Math.round(w * ratio), Math.round(h * ratio)]
    pen.setTransform(ratio, 0, 0, ratio, 0, 0)
    const lane = w / RATES.length
    const end = TRACK.length - 1
    const whole = calm.matches ? 30 : (time / STEP) % (end + 24)
    const top = Math.max(...TRACK)
    RATES.forEach((rate, n) => {
      const [left, wide, floor, tall] = [n * lane + 14, lane - 28, h - 34, h - 74]
      const point = (step: number): [number, number] => {
        const a = Math.min(end, Math.floor(step))
        const y = TRACK[a] + (TRACK[Math.min(end, a + 1)] - TRACK[a]) * (step - Math.floor(step))
        return [left + (Math.min(step, end) / end) * wide, floor - (y / top) * tall]
      }
      pen.strokeStyle = 'rgba(154,163,180,.3)'
      pen.lineWidth = 1
      pen.beginPath()
      pen.moveTo(left, floor + 7.5)
      pen.lineTo(left + wide, floor + 7.5)
      pen.stroke()
      // What this screen has shown so far.
      const each = 60 / rate
      const shown = Math.min(end, Math.floor(whole / each) * each)
      for (let step = 0; step <= shown; step += each) {
        const [x, y] = point(step)
        pen.fillStyle = `rgba(255,181,100,${0.16 + 0.34 * (step / end)})`
        pen.beginPath()
        pen.arc(x, y, 1.7, 0, 7)
        pen.fill()
      }
      const [x, y] = point(shown)
      pen.fillStyle = '#ffb564'
      pen.beginPath()
      pen.arc(x, y, 5.5, 0, 7)
      pen.fill()
      pen.fillStyle = '#9aa3b4'
      pen.font = '13px Inter, system-ui, sans-serif'
      pen.fillText(`${rate} Hz`, left, h - 6)
    })
    if (!calm.matches) next()
  }
  const next = () => {
    if (!frame && seen && !document.hidden) frame = requestAnimationFrame(draw)
  }
  const wake = () => {
    last = 0
    next()
  }
  const watch = new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting
    wake()
  })
  watch.observe(canvas)
  const size = new ResizeObserver(wake)
  size.observe(canvas)
  document.addEventListener('visibilitychange', wake)
  return () => {
    cancelAnimationFrame(frame)
    watch.disconnect()
    size.disconnect()
    document.removeEventListener('visibilitychange', wake)
  }
}
