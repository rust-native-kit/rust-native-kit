// A marble on a board that tilts, as the game in the app of the page. The board
// is a mesh. Its shadows never change, so they are drawn once into a texture,
// and a picture costs next to nothing. When nobody plays, the marble finds its
// own way to the stars.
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

const TOP = 0.62 // of the walls
const WIDE = 12 // what the baked texture covers
const SHADOWS = 768
const f = (n: number) => n.toFixed(4)

const COMMON = `precision highp float;
const vec3 L=vec3(-.3992,.8679,-.2951);
float box(vec2 p,vec4 w){vec2 q=abs(p-w.xy)-w.zw;return length(max(q,0.))+min(max(q.x,q.y),0.);}
`
// Once: sunlight and dimness of the floor, and how far the next wall is.
const BAKE = `${COMMON}uniform vec4 W[${WALLS.length}];
float plan(vec2 p){float d=5.-max(abs(p.x),abs(p.y));for(int i=0;i<${WALLS.length};i++)d=min(d,box(p,W[i]));return d;}
void main(){vec2 p=(gl_FragCoord.xy/${f(SHADOWS)}-.5)*${f(WIDE)};float s=1.,d=plan(p);
  for(int i=1;i<=48;i++){float y=float(i)/48.*${f(TOP)};vec2 q=p+L.xz/L.y*y;s=min(s,.5+plan(q)/(.05+.26*y));}
  s=clamp(s,0.,1.);float a=1.-.42*exp(-max(d,0.)*4.2)-.16*exp(-max(d,0.)*1.3);
  gl_FragColor=vec4(s*s*(3.-2.*s),a,clamp(d*.5,0.,1.),1.);}`

const VERTEX = `attribute vec3 p;attribute vec3 n;attribute float m;
uniform mat4 C;uniform mat3 M;uniform vec3 O;varying vec3 P;varying vec3 N;varying float K;
void main(){P=M*p+O;N=M*n;K=m;gl_Position=C*vec4(P,1.);}`
// Materials: 0 wood, 1 floor, 2 gold, 3 steel, 4 the page under the board.
const PAINT = `${COMMON}uniform sampler2D S;uniform vec3 E;uniform vec3 B;uniform vec4 G[3];varying vec3 P;varying vec3 N;varying float K;
vec3 baked(vec2 p){return texture2D(S,p/${f(WIDE)}+.5).xyz;}
float noise(vec2 p){vec2 i=floor(p),u=fract(p);u*=u*(3.-2.*u);vec4 h=fract(sin(vec4(0.,1.,57.,58.)+dot(i,vec2(1.,57.)))*43758.5453);return mix(mix(h.x,h.y,u.x),mix(h.z,h.w,u.x),u.y);}
float star(vec2 p){const vec2 a=vec2(.809017,-.587785),b=vec2(-.809017,-.587785);p.x=abs(p.x);p-=2.*max(dot(a,p),0.)*a;p-=2.*max(dot(b,p),0.)*b;p.x=abs(p.x);p.y-=.5;
  vec2 c=.5*vec2(.587785,.809017)-vec2(0.,1.);float h=clamp(dot(p,c)/dot(c,c),0.,.5);return length(p-c*h)*sign(p.y*c.x-p.x*c.y);}
float marbleShade(vec3 p){vec3 q=B-p;float a=dot(q,L);return a<0.?1.:smoothstep(-.10,.14,length(q-L*a)-${f(BALL)}+.02);}
vec3 room(vec3 d){float u=d.y*.5+.5;vec3 c=mix(vec3(.20,.18,.16),vec3(.66,.72,.80),u*u);vec2 q=d.xz/max(d.y,.05);
  float w=smoothstep(.08,0.,max(abs(q.x+.62)-.40,abs(q.y+.42)-.58))*step(.05,d.y)*(1.-.75*smoothstep(.035,.02,min(abs(q.x+.62),abs(q.y+.42))));
  return c+vec3(1.,.96,.9)*w*4.2+vec3(1.,.86,.7)*smoothstep(.80,1.,dot(d,normalize(vec3(.8,.3,.5))))*.7;}
vec3 wood(vec3 p,vec3 n){vec2 q=abs(n.x)>.7?p.zy:p.xz;float along=step(abs(p.z),abs(p.x))*step(4.9,abs(p.x));q=mix(q,q.yx,along);
  float g=noise(vec2(q.x*1.1,q.y*9.)+noise(q*.7)*2.)*.6+noise(vec2(q.x*3.,q.y*46.))*.4;return mix(vec3(.50,.285,.135),vec3(.70,.455,.245),g);}
vec3 cloth(vec2 p){return vec3(.0125,.0640,.0455)*(.86+.28*noise(p*34.));}
vec3 under(vec2 p){vec3 k=baked(p);return cloth(p)*(vec3(1.,.95,.87)*1.6*k.x*L.y+vec3(.42,.46,.52)*k.y);}
vec3 show(vec3 c){c*=.86;c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14);return pow(clamp(c,0.,1.),vec3(1./2.2));}
void main(){
  if(K>3.5){vec2 w=P.xz-vec2(.34,.40);float s=smoothstep(-.1,1.5,length(max(abs(w)-4.9,0.))),c=smoothstep(-.1,.6,length(max(abs(P.xz)-5.3,0.)));
    float v=1.-mix(.74,1.,s)*mix(.72,1.,c);gl_FragColor=vec4(vec3(246.,243.,238.)/255.*(1.-v*vec3(1.,1.08,1.18)),1.);return;}
  vec3 n=normalize(N),v=normalize(P-E),r=reflect(v,n),c;float f=pow(1.-max(dot(n,-v),0.),5.);
  if(K>2.5){
    // Walk through the baked distances to see walls and floor in the steel.
    vec3 e=room(r);float flat_=max(length(r.xz),.001),end=r.y<-.01?-P.y/r.y:3.,t=.04;bool wall=false;
    for(int i=0;i<12;i++){vec3 q=P+r*t;if(t>end||q.y>${f(TOP)})break;float d=baked(q.xz).z*2.;if(d<.015){wall=true;break;}t+=max(d,.03)/flat_;}
    vec3 q=P+r*min(t,end);
    if(wall)e=mix(vec3(.30,.17,.085),vec3(.62,.40,.22),clamp(q.y/${f(TOP)},0.,1.));
    else if(r.y<-.01){float own=smoothstep(.1,1.1,length(q.xz-B.xz));e=under(q.xz)*mix(.25,1.,own)*1.5;}
    c=e*mix(vec3(.80,.82,.85),vec3(1.),f)+vec3(1.,.97,.9)*pow(max(dot(r,L),0.),420.)*9.;
  }else if(K>1.5){
    c=vec3(1.,.56,.11)*(vec3(1.,.95,.87)*1.5*max(dot(n,L),0.)*.55+room(r)*.95)+vec3(1.,.9,.7)*pow(max(dot(r,L),0.),60.)*1.2;
  }else{
    float m=marbleShade(P),far=length(B-P),near=1.-.5*pow(${f(BALL)}/max(far,${f(BALL)}),3.)*max(dot(n,(B-P)/far)+.35,0.);
    if(K>.5){vec3 k=baked(P.xz);float s=min(k.x,m);
      for(int i=0;i<3;i++){vec2 q=P.xz-G[i].xy-vec2(.46,.34)*(.42+G[i].z);s=min(s,G[i].w<.02?1.:smoothstep(-.05,.09,star(vec2(q.x,-q.y)/G[i].w)*G[i].w));}
      c=cloth(P.xz)*(vec3(1.,.95,.87)*1.6*s*L.y+vec3(.42,.46,.52)*k.y*near);
    }else{
      float s=m,l=max(dot(n,L),0.);
      if(n.y<.7&&l>0.)for(int i=1;i<=6;i++){float t=float(i)*.14;vec3 q=P+n*.04+L*t;if(q.y>${f(TOP)})break;s=min(s,smoothstep(0.,.08,baked(q.xz).z*2.));}
      float a=mix(mix(.48,1.,smoothstep(-.05,${f(TOP)},P.y)),1.,max(n.y,0.));vec3 w=wood(P,n);
      c=w*(vec3(1.,.95,.87)*1.75*s*l+vec3(.44,.47,.52)*a*near*(.66+.34*n.y))+room(r)*(.02+.22*f)*a+vec3(1.,.95,.85)*pow(max(dot(r,L),0.),36.)*.10*s;}
  }
  gl_FragColor=vec4(show(c),1.);}`

type Loop = { x: number; z: number; nx: number; nz: number }[]
/** A rectangle with round corners, seen from above. */
function rounded(x: number, z: number, w: number, h: number, r: number, steps: number): Loop {
  const loop: Loop = []
  for (const [i, [sx, sz]] of [[1, 1], [-1, 1], [-1, -1], [1, -1]].entries())
    for (let k = 0; k <= steps; k++) {
      const a = (i + k / steps) * Math.PI * 0.5
      const [nx, nz] = [Math.cos(a), Math.sin(a)]
      loop.push({ x: x + sx * (w - r) + nx * r, z: z + sz * (h - r) + nz * r, nx, nz })
    }
  return loop
}

/** All that stands still, and one star and one ball to be placed. */
function shapes() {
  const data: number[] = []
  const index: number[] = []
  const point = (x: number, y: number, z: number, nx: number, ny: number, nz: number, m: number) => data.push(x, y, z, nx, ny, nz, m) / 7 - 1
  const quad = (a: number, b: number, c: number, d: number) => index.push(a, b, c, a, c, d)
  /** The side of a loop with a soft edge at the top. `side` is -1 for a hole. */
  const side = (loop: Loop, low: number, side: number, bevel: number) => {
    const rows = [[low, 0, 0], ...[0, 1, 2, 3, 4].map((k) => {
      const a = (k / 4) * Math.PI * 0.5
      return [TOP - bevel + bevel * Math.sin(a), bevel * (1 - Math.cos(a)), a]
    })].map(([y, inset, a]) => loop.map((p) => point(p.x - p.nx * inset * side, y, p.z - p.nz * inset * side, p.nx * Math.cos(a) * side, Math.sin(a), p.nz * Math.cos(a) * side, 0)))
    for (let r = 1; r < rows.length; r++) loop.forEach((_, i) => quad(rows[r - 1][i], rows[r - 1][(i + 1) % loop.length], rows[r][(i + 1) % loop.length], rows[r][i]))
    return rows[rows.length - 1]
  }
  const parts: [number, number][] = []
  const part = (make: () => void) => {
    const from = index.length
    make()
    parts.push([from, index.length - from])
  }
  part(() => {
    const floor = [[-5.1, -5.1], [5.1, -5.1], [5.1, 5.1], [-5.1, 5.1]].map(([x, z]) => point(x, 0, z, 0, 1, 0, 1))
    quad(floor[0], floor[1], floor[2], floor[3])
    const outer = side(rounded(0, 0, 5.6, 5.6, 0.55, 10), -0.5, 1, 0.08)
    const inner = side(rounded(0, 0, 5, 5, 0.1, 10), 0, -1, 0.05)
    outer.forEach((_, i) => quad(outer[i], outer[(i + 1) % outer.length], inner[(i + 1) % inner.length], inner[i]))
    for (const [x, z, w, h] of WALLS) {
      const top = side(rounded(x, z, w, h, 0.07, 3), 0, 1, 0.045)
      for (let i = 2; i < top.length; i++) index.push(top[0], top[i - 1], top[i])
    }
  })
  part(() => {
    const rim = Array.from({ length: 10 }, (_, i) => {
      const [a, r] = [(i * Math.PI) / 5, i % 2 ? 0.27 : 0.56]
      return [Math.sin(a) * r, Math.cos(a) * r]
    })
    for (const front of [1, -1])
      rim.forEach(([x, y], i) => {
        const [x2, y2] = rim[(i + 1) % 10]
        const [cx, cy, cz] = [y * 0.17 - y2 * 0.17, x2 * 0.17 - x * 0.17, x * y2 - y * x2]
        const way = Math.sign(cz)
        const size = Math.hypot(cx, cy, cz) * way
        const normal = [cx / size, cy / size, (cz / size) * front] as const
        index.push(point(0, 0, 0.17 * front, ...normal, 2), point(x, y, 0, ...normal, 2), point(x2, y2, 0, ...normal, 2))
      })
  })
  part(() => {
    const [rows, around] = [24, 40]
    const first = data.length / 7
    for (let r = 0; r <= rows; r++)
      for (let k = 0; k <= around; k++) {
        const [a, b] = [(r / rows) * Math.PI, (k / around) * Math.PI * 2]
        const [x, y, z] = [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)]
        point(x * BALL, y * BALL, z * BALL, x, y, z, 3)
      }
    for (let r = 0; r < rows; r++)
      for (let k = 0; k < around; k++) {
        const at = first + r * (around + 1) + k
        quad(at, at + 1, at + around + 2, at + around + 1)
      }
  })
  part(() => {
    const page = [[-9, -9], [9, -9], [9, 9], [-9, 9]].map(([x, z]) => point(x, -1.05, z, 0, 1, 0, 4))
    quad(page[0], page[1], page[2], page[3])
  })
  return { data: new Float32Array(data), index: new Uint16Array(index), parts }
}

/** The camera looks down at the board from the side of the player. */
const EYE = [0, 24, 9.6]
const ZOOM = 3.94
function camera(width: number, height: number) {
  const unit = (v: number[]) => v.map((n) => n / Math.hypot(...v))
  const cross = (a: number[], b: number[]) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
  const z = unit([-EYE[0], -0.25 - EYE[1], 0.18 - EYE[2]])
  const x = unit(cross(z, [0, 0, -1]))
  const y = cross(x, z)
  const [near, far, small] = [12, 42, Math.min(width, height)]
  const row = (v: number[], k: number, add = 0) => [...v.map((n) => n * k), -(v[0] * EYE[0] + v[1] * EYE[1] + v[2] * EYE[2]) * k + add]
  return [row(x, (ZOOM * small) / width), row(y, (ZOOM * small) / height), row(z, (far + near) / (far - near), (-2 * far * near) / (far - near)), row(z, 1)]
}
const IDENTITY = [1, 0, 0, 0, 1, 0, 0, 0, 1]

export interface Marble {
  again(): void
  stop(): void
}

export function marble(canvas: HTMLCanvasElement, collected: (stars: number) => void): Marble | undefined {
  const gl = canvas.getContext('webgl', { antialias: true, alpha: false })
  if (!gl) return
  const build = (vertex: string, fragment: string) => {
    const program = gl.createProgram()!
    for (const [kind, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)!
      gl.shaderSource(shader, text)
      gl.compileShader(shader)
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) console.error(gl.getShaderInfoLog(shader))
      gl.attachShader(program, shader)
    }
    ;['p', 'n', 'm'].forEach((name, i) => gl.bindAttribLocation(program, i, name))
    gl.linkProgram(program)
    return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : undefined
  }
  const bake = build('attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}', BAKE)
  const paint = build(VERTEX, PAINT)
  if (!bake || !paint) return

  const sheet = gl.createTexture()
  gl.bindTexture(gl.TEXTURE_2D, sheet)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, SHADOWS, SHADOWS, 0, gl.RGBA, gl.UNSIGNED_BYTE, null)
  for (const [key, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
    gl.texParameteri(gl.TEXTURE_2D, key, value)
  gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer())
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, sheet, 0)
  gl.viewport(0, 0, SHADOWS, SHADOWS)
  gl.useProgram(bake)
  gl.uniform4fv(gl.getUniformLocation(bake, 'W'), WALLS.flat())
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
  gl.drawArrays(gl.TRIANGLES, 0, 3)
  gl.bindFramebuffer(gl.FRAMEBUFFER, null)

  const { data, index, parts } = shapes()
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW)
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.STATIC_DRAW)
  for (const [i, size, at] of [[0, 3, 0], [1, 3, 12], [2, 1, 24]]) {
    gl.enableVertexAttribArray(i)
    gl.vertexAttribPointer(i, size, gl.FLOAT, false, 28, at)
  }
  gl.useProgram(paint)
  gl.enable(gl.DEPTH_TEST)
  gl.clearColor(246 / 255, 243 / 255, 238 / 255, 1)
  const at = (name: string) => gl.getUniformLocation(paint, name)
  const [uC, uM, uO, uE, uB, uG] = ['C', 'M', 'O', 'E', 'B', 'G'].map(at)
  const show = (part: number, turn: number[], x = 0, y = 0, z = 0) => {
    gl.uniformMatrix3fv(uM, false, turn)
    gl.uniform3f(uO, x, y, z)
    gl.drawElements(gl.TRIANGLES, parts[part][1], gl.UNSIGNED_SHORT, parts[part][0] * 2)
  }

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
    // Around x, then around z. Columns, as WebGL wants them.
    const q = [cb, ca * sb, sa * sb, -sb, ca * cb, sa * cb, 0, -sa, ca]
    const rows = camera(w, h)
    const view = (q: number[]) => {
      const all = [0, 1, 2].flatMap((c) => rows.map((r) => r[0] * q[c * 3] + r[1] * q[c * 3 + 1] + r[2] * q[c * 3 + 2]))
      gl!.uniformMatrix4fv(uC, false, [...all, ...rows.map((r) => r[3])])
    }
    gl!.viewport(0, 0, w, h)
    gl!.clear(gl!.COLOR_BUFFER_BIT | gl!.DEPTH_BUFFER_BIT)
    gl!.uniform3f(uB, ball.x, BALL, ball.y)
    gl!.uniform3fv(uE, [0, 1, 2].map((c) => q[c * 3] * EYE[0] + q[c * 3 + 1] * EYE[1] + q[c * 3 + 2] * EYE[2]))
    const stars = STARS.map(([x, y], i) => {
      const t = taken[i]
      return [x, y, t ? t * 2.6 : Math.sin(turn * 1.7 + i) * 0.05, t ? Math.max(0, 1 - t * 2.4) : 1]
    })
    gl!.uniform4fv(uG, stars.flat())
    view(IDENTITY)
    show(3, IDENTITY)
    view(q)
    show(0, IDENTITY)
    show(2, IDENTITY, ball.x, BALL, ball.y)
    stars.forEach(([x, y, up, size], i) => {
      if (size < 0.02) return
      // It leans back to face the player, and sways.
      const sway = 0.45 * Math.sin(turn + i * 2)
      const [c, s] = [Math.cos(sway) * size, Math.sin(sway) * size]
      const [lean, back] = [0.42, 0.9075]
      show(1, [c, s * back, -s * lean, 0, lean * size, -back * size, s, c * back, c * lean], x, 0.5 + up, y)
    })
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
