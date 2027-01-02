// A marble on a board that tilts, as the game in the app of the page. Light,
// shadows and the marble are computed for every pixel. When nobody plays, the
// marble finds its own way to the stars.
type Point = [number, number]
type Wall = [number, number, number, number] // middle and half size
const HALF = 5 // of the board, which has 5 by 5 rooms of 2 by 2
const THICK = 0.17
const BALL = 0.46
const STARS: Point[] = [[-4, -4], [4, 0], [-2, 2]]
const START: Point = [0, 4]
// Walls between rooms: column or row of the line, and where it runs.
const UPRIGHT: [number, number, number][] = [[-3, -3, 1], [1, -5, -1], [-1, 1, 5], [3, -3, -1], [1, 1, 3]]
const LEVEL: [number, number, number][] = [[-3, -1, 1], [1, 1, 5], [-1, -3, -1], [3, -5, -3], [3, 1, 3]]
const WALLS: Wall[] = [
  ...UPRIGHT.map(([x, a, b]): Wall => [x, (a + b) / 2, THICK, (b - a) / 2 + THICK]),
  ...LEVEL.map(([y, a, b]): Wall => [(a + b) / 2, y, (b - a) / 2 + THICK, THICK])
]
const RIM: Wall[] = [
  [0, -HALF - 0.3, HALF + 0.6, 0.3], [0, HALF + 0.3, HALF + 0.6, 0.3],
  [-HALF - 0.3, 0, 0.3, HALF + 0.6], [HALF + 0.3, 0, 0.3, HALF + 0.6]
]

const SOURCE = `precision highp float;
uniform vec2 R;uniform vec2 K;uniform vec3 B;uniform mat3 Q;uniform vec4 G[3];uniform vec4 W[${WALLS.length}];uniform float T;
const float H=.62;
float box(vec2 p,vec4 w){vec2 q=abs(p-w.xy)-w.zw;return length(max(q,0.))+min(max(q.x,q.y),0.);}
float plan(vec2 p){float d=-(max(abs(p.x),abs(p.y))-5.);for(int i=0;i<${WALLS.length};i++)d=min(d,box(p,W[i])-.02);return d;}
float walls(vec3 p){float d=plan(p.xz)+.05;float o=max(abs(p.x),abs(p.z))-5.6;d=max(d,-(-o)-99.);vec2 q=vec2(d,p.y-H+.05);
  float w=length(max(q,0.))+min(max(q.x,q.y),0.)-.05;vec2 e=vec2(length(max(abs(p.xz)-5.35,0.))-.25,p.y-H);return max(w,length(max(e,0.))+min(max(e.x,e.y),0.));}
float star(vec2 p,float r){const vec2 a=vec2(.809016994,-.587785252),b=vec2(-.809016994,-.587785252);p.x=abs(p.x);p-=2.*max(dot(a,p),0.)*a;p-=2.*max(dot(b,p),0.)*b;p.x=abs(p.x);p.y-=r;
  const float rf=.5;vec2 ba=rf*vec2(.587785252,.809016994)-vec2(0.,1.);float h=clamp(dot(p,ba)/dot(ba,ba),0.,r);return length(p-ba*h)*sign(p.y*ba.x-p.x*ba.y);}
float gold(vec3 p){float d=9.;for(int i=0;i<3;i++){if(G[i].w<.01)continue;vec3 q=p-vec3(G[i].x,.50+G[i].z,G[i].y);float c=cos(.45*sin(T+float(i)*2.)),s=sin(.45*sin(T+float(i)*2.));q.xz=vec2(c*q.x-s*q.z,s*q.x+c*q.z);q.yz=vec2(.42*q.y-.9075*q.z,.9075*q.y+.42*q.z);
  float e=star(q.xy/G[i].w,.56)*G[i].w;vec2 w=vec2(e+.06,abs(q.z)-.05);d=min(d,length(max(w,0.))+min(max(w.x,w.y),0.)-.05);}return d*.8;}
float base(vec3 p){vec3 q=abs(p-vec3(0.,-.32,0.))-vec3(5.45,.17,5.45);return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-.15;}
float map(vec3 p){return min(min(walls(p),p.y+.0),gold(p));}
float solid(vec3 p){return min(min(walls(p),gold(p)),base(p));}
vec3 nor(vec3 p){vec2 e=vec2(1.,-1.)*.002;return normalize(e.xyy*solid(p+e.xyy)+e.yyx*solid(p+e.yyx)+e.yxy*solid(p+e.yxy)+e.xxx*solid(p+e.xxx));}
float ball(vec3 o,vec3 d){vec3 q=o-B;float b=dot(q,d),c=dot(q,q)-${(BALL * BALL).toFixed(4)},h=b*b-c;return h<0.?-1.:-b-sqrt(h);}
const vec3 L=normalize(vec3(-.46,1.,-.34));
float shade(vec3 o){float s=1.,t=.04;for(int i=0;i<20;i++){vec3 p=o+L*t;if(p.y>1.3)break;float h=min(walls(p),gold(p));s=min(s,.5+.5*h/(.09*t));if(s<0.)break;t+=clamp(h,.035,.28);}
  vec3 q=B-o;float a=dot(q,L);if(a>0.){float d=length(q-L*a);s=min(s,smoothstep(-.07,.13,d-${BALL.toFixed(2)}+.02));}s=max(s,0.);return s*s*(3.-2.*s);}
float near(vec3 p,vec3 n){float a=0.,k=.55;for(int i=1;i<=4;i++){float h=.11*float(i);a+=(h-min(solid(p+n*h),h))*k;k*=.72;}float b=length(B-p);a+=.16*pow(${BALL.toFixed(2)}/max(b,${BALL.toFixed(2)}),4.)*max(dot(n,(B-p)/b)+.3,0.);return clamp(1.-1.5*a,0.,1.);}
vec3 room(vec3 d){float u=d.y*.5+.5;vec3 c=mix(vec3(.30,.27,.25),vec3(.80,.85,.92),u);vec2 q=d.xz/max(d.y,.05);
  float w=smoothstep(.05,.0,max(abs(q.x+.55)-.42,abs(q.y+.35)-.62))*step(.05,d.y);return c+vec3(1.,.96,.88)*w*3.6+vec3(1.,.9,.8)*smoothstep(.85,1.,dot(d,normalize(vec3(.8,.25,.55))))*.5;}
vec3 paint(vec3 p,vec3 n,vec3 d,out float shiny){shiny=.04;
  if(gold(p)<.01){shiny=.75;return vec3(1.,.58,.13);}
  if(walls(p)<.01)return vec3(.80,.735,.635);
  if(p.y>-.02)return mix(vec3(.0135,.0560,.0420),vec3(.0165,.0650,.0490),step(.5,fract((floor(p.x*.5+.5)+floor(p.z*.5+.5))*.5)));
  return vec3(.74,.665,.56);}
vec3 lit(vec3 p,vec3 n,vec3 d,bool full){float m;vec3 c=paint(p,n,d,m);float s=full?shade(p+n*.012):.8,a=full?near(p,n):.9;
  vec3 k=c*(vec3(1.,.945,.86)*1.55*s*max(dot(n,L),0.)+vec3(.40,.44,.50)*a*(.62+.38*n.y)+vec3(.5,.42,.34)*a*max(-n.y*.5+.3,0.)*.4);
  vec3 r=reflect(d,n);float f=m+(1.-m)*pow(1.-max(dot(n,-d),0.),5.)*(m>.5?1.:p.y<.02?.10:.35);vec3 e=room(r)*a;return m>.5?k*.25+c*e*1.25:k+e*f*(p.y<.02&&walls(p)>.01?0.:.55);}
float walk(vec3 o,vec3 d,float far){float t=0.;
  float a=(1.35-o.y)/d.y;if(o.y>1.35){if(d.y>=0.)return far;t=a;}
  for(int i=0;i<64;i++){vec3 p=o+d*t;if(t>far||p.y<-.8)return far;float h=solid(p);if(h<.0016)return t;t+=h*.93;if(p.y>1.5&&d.y>0.)return far;}return t;}
vec3 scene(vec2 f){vec2 u=(f*2.-R)/min(R.x,R.y);vec3 o=vec3(0.,24.,9.6),z=normalize(vec3(0.,-.25,.18)-o),x=normalize(cross(z,vec3(0.,0.,-1.))),y=cross(x,z);
  vec3 d=normalize(u.x*x+u.y*y+3.72*z);vec3 wo=o,wd=d;o=o*Q;d=d*Q;
  float b=ball(o,d),t=walk(o,d,60.);
  if(b>0.&&b<t){vec3 p=o+d*b,n=normalize(p-B),r=reflect(d,n);float q=walk(p+n*.01,r,9.);vec3 e=q<9.?lit(p+n*.01+r*q,nor(p+n*.01+r*q),r,false):room(r);
    float s=shade(p+n*.02);vec3 c=vec3(.56,.035,.018);float fr=.05+.95*pow(1.-max(dot(n,-d),0.),5.);
    vec3 k=c*(vec3(1.,.945,.86)*1.7*mix(.35,1.,s)*max(dot(n,L),0.)+vec3(.55,.62,.72)*(.5+.5*n.y)+vec3(.05,.16,.12)*max(-n.y,0.));
    return k+e*fr*.9+vec3(1.,.97,.9)*pow(max(dot(r,L),0.),260.)*5.*s;}
  if(t<60.){vec3 p=o+d*t;return lit(p,nor(p),d,true);}
  // The table below
  float g=(-1.05-wo.y)/wd.y;vec3 p=wo+wd*g;vec2 w=p.xz-vec2(.30,.34);float s=smoothstep(.1,1.25,length(max(abs(w)-4.9,0.))),c=smoothstep(-.2,.55,length(max(abs(p.xz)-5.35,0.)));
  return -vec3(mix(.80,1.,s)*mix(.80,1.,c));}
vec3 show(vec3 c){if(c.x<0.)return pow(vec3(246.,243.,238.)/255.,vec3(1.))*mix(vec3(1.),vec3(1.-(1.+c.x)*1.,1.-(1.+c.x)*1.06,1.-(1.+c.x)*1.16),1.);c*=.86;c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14);return pow(clamp(c,0.,1.),vec3(1./2.2));}
void main(){vec2 f=gl_FragCoord.xy;gl_FragColor=vec4((show(scene(f+vec2(-.25,.25)))+show(scene(f+vec2(.25,-.25))))*.5,1.);}`

export interface Marble {
  again(): void
  stop(): void
}

export function marble(canvas: HTMLCanvasElement, collected: (stars: number) => void): Marble | undefined {
  const gl = canvas.getContext('webgl', { antialias: false, alpha: false })
  if (!gl) return
  const program = gl.createProgram()!
  for (const [kind, text] of [[gl.VERTEX_SHADER, 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}'], [gl.FRAGMENT_SHADER, SOURCE]] as const) {
    const shader = gl.createShader(kind)!
    gl.shaderSource(shader, text)
    gl.compileShader(shader)
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) console.error(gl.getShaderInfoLog(shader))
    gl.attachShader(program, shader)
  }
  gl.bindAttribLocation(program, 0, 'p')
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
  gl.useProgram(program)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
  const at = (name: string) => gl.getUniformLocation(program, name)
  const [uR, uB, uQ, uG, uT] = ['R', 'B', 'Q', 'G', 'T'].map(at)
  gl.uniform4fv(at('W'), WALLS.flat())

  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  const ball = { x: START[0], y: START[1], vx: 0, vy: 0 }
  const taken = [0, 0, 0] // seconds since each star was taken
  let tilt: Point = [0, 0]
  let hand: Point | undefined
  let [frame, last, seen, free, done, turn, scale, slow] = [0, 0, false, 0, 0, 0, Math.min(devicePixelRatio, 2), 0]

  /** The next room on the shortest way to a star that is left. */
  function ahead(): Point | undefined {
    const room = (v: number) => Math.max(0, Math.min(4, Math.round((v + 4) / 2)))
    const from = room(ball.x) + room(ball.y) * 5
    const left = STARS.filter((_, i) => !taken[i]).map(([x, y]) => room(x) + room(y) * 5)
    const before = new Map<number, number>([[from, -1]])
    const open = [from]
    for (const here of open) {
      if (left.includes(here)) {
        let step = here
        while (before.get(step) !== from && before.get(step) !== -1) step = before.get(step)!
        return [(step % 5) * 2 - 4, Math.floor(step / 5) * 2 - 4]
      }
      const [c, r] = [here % 5, Math.floor(here / 5)]
      for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const [nc, nr] = [c + dc, r + dr]
        if (nc < 0 || nr < 0 || nc > 4 || nr > 4 || before.has(nc + nr * 5)) continue
        const [mx, my] = [(c + nc) - 4, (r + nr) - 4]
        if (WALLS.some(([x, y, w, h]) => Math.abs(mx - x) < w && Math.abs(my - y) < h)) continue
        before.set(nc + nr * 5, here)
        open.push(nc + nr * 5)
      }
    }
  }
  function step(dt: number) {
    let want: Point = [0, 0]
    if (hand) want = hand
    else if (free <= 0) {
      const goal = ahead()
      if (goal) want = [(goal[0] - ball.x) * 0.55 - ball.vx * 0.3, (goal[1] - ball.y) * 0.55 - ball.vy * 0.3]
    }
    const size = Math.hypot(...want)
    if (size > 1) want = [want[0] / size, want[1] / size]
    tilt = [tilt[0] + (want[0] - tilt[0]) * (1 - Math.exp(-dt * 9)), tilt[1] + (want[1] - tilt[1]) * (1 - Math.exp(-dt * 9))]
    ball.vx = (ball.vx + tilt[0] * 15 * dt) * Math.exp(-dt * 0.55)
    ball.vy = (ball.vy + tilt[1] * 15 * dt) * Math.exp(-dt * 0.55)
    ball.x += ball.vx * dt
    ball.y += ball.vy * dt
    for (const [x, y, w, h] of [...WALLS, ...RIM]) {
      const [px, py] = [Math.max(x - w, Math.min(x + w, ball.x)), Math.max(y - h, Math.min(y + h, ball.y))]
      const [dx, dy] = [ball.x - px, ball.y - py]
      const far = Math.hypot(dx, dy)
      if (far >= BALL || !far) continue
      const [nx, ny] = [dx / far, dy / far]
      ball.x = px + nx * BALL
      ball.y = py + ny * BALL
      const into = ball.vx * nx + ball.vy * ny
      if (into < 0) {
        ball.vx -= nx * into * 1.32
        ball.vy -= ny * into * 1.32
      }
    }
    STARS.forEach(([x, y], i) => {
      if (taken[i]) taken[i] += dt
      else if (Math.hypot(ball.x - x, ball.y - y) < BALL + 0.34) {
        taken[i] = 0.001
        collected(taken.filter(Boolean).length)
      }
    })
    if (taken.every(Boolean)) done += dt
    if (done > 5 && !hand && free <= 0) again()
  }
  function again() {
    Object.assign(ball, { x: START[0], y: START[1], vx: 0, vy: 0 })
    taken.fill(0)
    done = 0
    collected(0)
    wake()
  }
  function draw(now: number) {
    frame = 0
    const dt = last ? Math.min((now - last) / 1000, 0.05) : 0
    slow = now - last > 24 ? slow + 1 : Math.max(0, slow - 0.5)
    last = now
    if (slow > 24 && scale > 1) [scale, slow] = [Math.max(1, scale * 0.8), 0]
    if (!calm.matches || hand) {
      free -= dt
      turn += dt * 1.1
      for (let n = 0; n < 8; n++) step(dt / 8)
    }
    const [w, h] = [Math.round(canvas.clientWidth * scale), Math.round(canvas.clientHeight * scale)]
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h]
    const [a, b] = [tilt[1] * 0.13, -tilt[0] * 0.13]
    const [ca, sa, cb, sb] = [Math.cos(a), Math.sin(a), Math.cos(b), Math.sin(b)]
    gl!.viewport(0, 0, w, h)
    gl!.uniform2f(uR, w, h)
    gl!.uniform3f(uB, ball.x, BALL, ball.y)
    // Around x, then around z. Columns for WebGL.
    gl!.uniformMatrix3fv(uQ, false, [cb, ca * sb, sa * sb, -sb, ca * cb, sa * cb, 0, -sa, ca])
    gl!.uniform1f(uT, turn)
    gl!.uniform4fv(uG, STARS.flatMap(([x, y], i) => {
      const t = taken[i]
      return [x, y, t ? t * 2.6 : Math.sin(turn * 1.7 + i) * 0.05, t ? Math.max(0, 1 - t * 2.4) : 1]
    }))
    gl!.drawArrays(gl!.TRIANGLES, 0, 3)
    if (!calm.matches || hand) next()
  }
  const next = () => {
    if (!frame && seen && !document.hidden) frame = requestAnimationFrame(draw)
  }
  const wake = () => {
    last = 0
    next()
  }
  const lean = (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect()
    const limit = (v: number) => Math.max(-1, Math.min(1, v * 2.6))
    hand = [limit((e.clientX - r.left) / r.width - 0.5), limit((e.clientY - r.top) / r.height - 0.5)]
    wake()
  }
  const hold = (e: PointerEvent) => {
    canvas.setPointerCapture(e.pointerId)
    lean(e)
  }
  const over = (e: PointerEvent) => {
    if (e.pointerType === 'mouse' || e.buttons) lean(e)
  }
  const drop = (e: PointerEvent) => {
    if (e.type === 'pointerup' && e.pointerType === 'mouse') return
    hand = undefined
    free = 1.6
  }
  const watch = new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting
    wake()
  }, { threshold: 0.1 })
  watch.observe(canvas)
  const size = new ResizeObserver(wake)
  size.observe(canvas)
  canvas.addEventListener('pointerdown', hold)
  canvas.addEventListener('pointermove', over)
  for (const name of ['pointerup', 'pointercancel', 'pointerleave'] as const) canvas.addEventListener(name, drop)
  document.addEventListener('visibilitychange', wake)
  return {
    again,
    stop() {
      cancelAnimationFrame(frame)
      watch.disconnect()
      size.disconnect()
      document.removeEventListener('visibilitychange', wake)
      gl.getExtension('WEBGL_lose_context')?.loseContext()
    }
  }
}
