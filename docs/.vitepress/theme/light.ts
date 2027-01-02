// The scene at the top of the game page: a lamp in three turning frames, with
// its shadows in the air and on a polished floor.
// The air is soft, so a small picture of it is enough, and a larger one of the
// shadow on the floor. The frames are sharp and get every pixel.
const SOURCE = `precision highp float;
uniform sampler2D V;uniform sampler2D U;uniform vec2 R;uniform float T;uniform mat3 A;uniform mat3 B;uniform mat3 D;uniform vec3 W;uniform vec3 C;uniform float S;
const vec3 L=vec3(0.,.42,0.);
const float F=-1.52;
// The distance to the twelve bars of a cube. The bars are thin, so the inside
// needs no distance of its own.
float frame(vec3 p,float b,float e,float k){
  p=abs(p)-b;vec3 q=max(abs(p+e)-e,0.);p=max(p,0.);vec3 a=p*p,c=q*q;
  return sqrt(min(min(a.x+c.y+c.z,c.x+a.y+c.z),c.x+c.y+a.z))-k;}
float shape(vec3 p){p-=L;return min(min(frame(A*p,1.06,.030,.008),frame(B*p,.68,.021,.006)),frame(D*p,.40,.014,.004));}
float lamp(vec3 p){return length(p-L)-.105;}
float map(vec3 p){return min(shape(p),lamp(p));}
vec3 nor(vec3 p,float t){vec2 e=vec2(1.,-1.)*.0007*(1.+t);return normalize(e.xyy*shape(p+e.xyy)+e.yyx*shape(p+e.yyx)+e.yxy*shape(p+e.yxy)+e.xxx*shape(p+e.xxx));}
float n1(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
float shade(vec3 o,float w){
  vec3 d=L-o;float m=length(d),s=1.;d/=m;float a=max(.02,m-1.95),z=m-.2;float t=a;
  for(int i=0;i<24;i++){if(t>=z)break;float h=shape(o+d*t);s=min(s,.5+.5*h/(w*t));if(s<0.)break;t+=clamp(h,.014,.2);}
  s=max(s,0.);return s*s*(3.-2.*s);}
vec3 sky(vec3 d){float u=clamp(d.y*.5+.5,0.,1.);return mix(vec3(.0060,.0068,.0088),vec3(.0125,.0145,.0195),u);}
vec3 metal(vec3 p,vec3 n,vec3 v){
  vec3 l=L-p;float q=dot(l,l);l/=sqrt(q);vec3 h=normalize(l-v);
  float f=pow(1.-max(dot(n,-v),0.),5.);float s=shade(p+n*.014,.012);
  vec3 c=W*s*(max(dot(n,l),0.)*.95+pow(max(dot(n,h),0.),110.)*6.)/(.14+q)*.92;
  vec3 r=reflect(v,n);
  c+=vec3(.50,.62,.86)*(smoothstep(.35,.98,dot(r,normalize(vec3(-.55,.75,-.35))))*.50+smoothstep(.72,.99,dot(r,normalize(vec3(.9,.25,-.2))))*.34);
  c+=sky(r)*2.+vec3(.05,.065,.1)*f;return c;}
vec2 hit(vec3 o,vec3 d,float far){
  float b=dot(o-L,d),c=dot(o-L,o-L)-3.35,k=b*b-c;if(k<0.)return vec2(far,1.);k=sqrt(k);
  float t=max(0.,-b-k),z=min(far,-b+k),m=1.;
  for(int i=0;i<72;i++){if(t>z)break;float h=map(o+d*t);m=min(m,h/(.0016*max(t,.4)));if(h<.0011){return vec2(t,0.);}t+=h*.94;}
  return vec2(far,clamp(m,0.,1.));}
vec3 glow(vec3 o,vec3 d,float t){vec3 q=o-L;float b=dot(d,q),c=dot(q,q),s=1./sqrt(max(c-b*b,.0012));return W*s*(atan((t+b)*s)-atan(b*s));}
vec3 see(vec3 o,vec3 d,float t){vec3 p=o+d*t;if(lamp(p)<.004){float c=max(dot(normalize(p-L),-d),0.);return mix(W*3.6,mix(W,vec3(1.),.6)*7.,c*c);}return metal(p,nor(p,t),d);}
vec3 ray(vec2 u){vec3 d=normalize(vec3(u-C.xy,C.z));float a=-.055,c=cos(a),s=sin(a);d.yz=mat2(c,-s,s,c)*d.yz;return d;}
const vec3 O=vec3(0.,.52,-7.2);
#ifdef FLOOR
void main(){
  vec3 d=ray((gl_FragCoord.xy*2.-R)/R.y);float s=0.;
  if(d.y<0.){vec3 p=O+d*((F-O.y)/d.y),l=L-p;s=shade(p,.016+.0045*dot(l,l));}
  gl_FragColor=vec4(s,0.,0.,1.);}
#else
#ifdef AIR
void main(){
  vec2 u=(gl_FragCoord.xy*2.-R)/R.y;vec3 d=ray(u);
  float tf=d.y<0.?(F-O.y)/d.y:60.,b=-dot(O-L,d),from=max(0.,b-2.9),to=min(tf,b+2.9),w=max(to-from,0.)/26.,a=0.;
  float j=n1(gl_FragCoord.xy);
  for(int i=0;i<26;i++){vec3 p=O+d*(from+(float(i)+j)*w),l=L-p;float q=dot(l,l);a+=shade(p,.022)/(.09+q)*exp(-q*.30);}
  gl_FragColor=vec4(sqrt(clamp(a*w*.15,0.,1.)),0.,0.,1.);}
#else
void main(){
  vec2 u=(gl_FragCoord.xy*2.-R)/R.y;vec3 d=ray(u);
  float tf=d.y<0.?(F-O.y)/d.y:60.,far=min(tf,60.);
  vec4 air=texture2D(V,gl_FragCoord.xy/R);
  vec3 col=sky(d);float t=far;
  if(tf<60.){vec3 p=O+d*tf,l=L-p;float q=dot(l,l);
    vec3 base=W*texture2D(U,gl_FragCoord.xy/R).x*l.y/sqrt(q)/(1.3+q*.85);
    vec3 r=vec3(d.x,-d.y,d.z);vec2 g=hit(p,r,30.);vec3 m=g.x<30.?see(p,r,g.x):sky(r);
    m=mix(sky(r),m,exp(-g.x*.16))+glow(p,r,min(g.x,30.))*.007;
    float fr=.055+.9*pow(1.-max(-d.y,0.),6.);
    col=base*.20+m*fr*1.35;col=mix(sky(vec3(d.x,0.,d.z)),col,exp(-max(tf-6.5,0.)*.12));}
  vec2 h=hit(O,d,far);
  if(h.x<far){col=see(O,d,h.x);t=h.x;}
  else if(h.y<1.){float k=-dot(O-L,d);vec3 p=O+d*k;vec3 edge=metal(p,normalize(O-p),d);col=mix(edge,col,.35+.65*h.y);}
  vec3 all=glow(O,d,far),front=glow(O,d,t);
  col+=W*air.x*air.x*.34*front.x/max(all.x,1e-4)+front*.0050;
  vec2 c=u/vec2(max(R.x/R.y,1.),1.);col*=1.-.16*dot(c,c);
  col*=1.6;col=clamp(col*(2.51*col+.03)/(col*(2.43*col+.59)+.14),0.,1.);
  col=pow(col,vec3(1./2.2));col+=(n1(gl_FragCoord.xy*1.7+S*31.)-.5)/170.;
  gl_FragColor=vec4(col,1.);}
#endif
#endif`

/** #ffdcb0, as light. */
const WARM = [0xff, 0xdc, 0xb0].map((v) => (v / 255) ** 2.2)
/** More pixels than this cannot be seen in a moving picture. */
const PIXELS = 2.6e6
/** The light in the air is the costly part, and it is soft. */
const AIR = 7e4
/** The shadow on the floor has edges that show. */
const FLOOR = 4e5
type M3 = number[]
const mul = (a: M3, b: M3): M3 => [0, 1, 2].flatMap((r) => [0, 1, 2].map((c) => a[r * 3] * b[c] + a[r * 3 + 1] * b[c + 3] + a[r * 3 + 2] * b[c + 6]))
const rx = (a: number): M3 => [1, 0, 0, 0, Math.cos(a), -Math.sin(a), 0, Math.sin(a), Math.cos(a)]
const ry = (a: number): M3 => [Math.cos(a), 0, Math.sin(a), 0, 1, 0, -Math.sin(a), 0, Math.cos(a)]
const rz = (a: number): M3 => [Math.cos(a), -Math.sin(a), 0, Math.sin(a), Math.cos(a), 0, 0, 0, 1]
/** Columns for WebGL. */
const columns = (m: M3) => [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
// A cube that stands on a corner.
const corner = mul(rx(Math.atan(Math.SQRT1_2)), rz(Math.PI / 4))

/** Draw until the returned function is called. False when the browser cannot. */
export function light(canvas: HTMLCanvasElement, ready: () => void): (() => void) | false {
  const gl = canvas.getContext('webgl', { antialias: false, alpha: false, powerPreference: 'high-performance' })
  if (!gl) return false
  const build = (head: string) => {
    const program = gl.createProgram()!
    for (const [kind, text] of [[gl.VERTEX_SHADER, 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}'], [gl.FRAGMENT_SHADER, head + SOURCE]] as const) {
      const shader = gl.createShader(kind)!
      gl.shaderSource(shader, text)
      gl.compileShader(shader)
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) console.error(gl.getShaderInfoLog(shader))
      gl.attachShader(program, shader)
    }
    gl.bindAttribLocation(program, 0, 'p')
    gl.linkProgram(program)
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
    const at = (name: string) => gl.getUniformLocation(program, name)
    return { program, R: at('R'), A: at('A'), B: at('B'), D: at('D'), W: at('W'), C: at('C'), S: at('S'), V: at('V'), U: at('U') }
  }
  const air = build('#define AIR\n')
  const floor = build('#define FLOOR\n')
  const scene = build('')
  if (!air || !floor || !scene) return false
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
  /** A smaller picture that the scene reads from texture `unit`. */
  const sheet = (unit: number) => {
    gl.activeTexture(gl.TEXTURE0 + unit)
    const texture = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, texture)
    for (const [key, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]])
      gl.texParameteri(gl.TEXTURE_2D, key, value)
    const buffer = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, buffer)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0)
    return { unit, buffer, width: 0, height: 0 }
  }
  const [soft, shadow] = [sheet(0), sheet(1)]

  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let scale = Math.min(devicePixelRatio, 2)
  let [x, y, px, py] = [0, 0, 0, 0]
  let [frame, last, slow, clock, shown, seen] = [0, 0, 0, 3.2, false, true]
  let turn = 3.2
  const begin = clock
  let held: [number, number] | undefined
  const grab = (e: PointerEvent) => {
    held = [e.clientX, e.clientY]
    canvas.setPointerCapture(e.pointerId)
  }
  const move = (e: PointerEvent) => {
    if (!held) return
    px += (e.clientX - held[0]) / 260
    py = Math.max(-1.6, Math.min(1.6, py + (e.clientY - held[1]) / 260))
    held = [e.clientX, e.clientY]
    if (calm.matches) wake()
  }
  const drop = () => (held = undefined)
  function draw(now: number) {
    frame = 0
    const passed = last ? Math.min(now - last, 100) : 16
    last = now
    // A weak graphics chip gets fewer pixels, never fewer pictures.
    // The first second belongs to the page that is still loading.
    if (clock > begin + 1) slow = passed > 24 ? slow + 1 : Math.max(0, slow - 0.5)
    if (slow > 20 && scale > 0.7) {
      scale = Math.max(0.7, scale * 0.82)
      slow = 0
    }
    const [w, h] = [canvas.clientWidth, canvas.clientHeight]
    const sharp = Math.min(scale, Math.sqrt(PIXELS / (w * h)))
    const [pw, ph] = [Math.round(w * sharp), Math.round(h * sharp)]
    if (canvas.width !== pw || canvas.height !== ph) [canvas.width, canvas.height] = [pw, ph]
    if (!calm.matches) clock += passed / 1000
    turn += (calm.matches ? 0 : passed / 1000)
    const follow = calm.matches ? 1 : 1 - Math.exp(-passed / 90)
    x += (px - x) * follow
    y += (py - y) * follow
    // Next to the words on a wide page, and below them on a narrow one.
    const wide = w > 860
    const aside = Math.max(0.42, Math.min(0.56, 1.1 - (w / h) * 0.4))
    const outer = columns(mul(corner, mul(ry(turn * 0.11 + x), rx(y * 0.6))))
    const inner = columns(mul(corner, mul(ry(x * 0.6 - turn * 0.19), rx(0.5 + turn * 0.07 + y * 0.3))))
    const core = columns(mul(corner, mul(ry(turn * 0.31 + x * 1.3 + 0.6), rx(1.1 - turn * 0.13))))
    // Each part has its own share of the pixels.
    const part = (most: number, pixels: number) => {
      const size = Math.min(most, Math.sqrt(pixels / (w * h)))
      return [Math.round(w * size), Math.round(h * size)]
    }
    for (const [pass, sheet, [tw, th]] of [[air, soft, part(0.4, AIR)], [floor, shadow, part(0.8, FLOOR)], [scene, null, [pw, ph]]] as const) {
      gl!.useProgram(pass!.program)
      gl!.bindFramebuffer(gl!.FRAMEBUFFER, sheet && sheet.buffer)
      if (sheet && (sheet.width !== tw || sheet.height !== th)) {
        ;[sheet.width, sheet.height] = [tw, th]
        gl!.activeTexture(gl!.TEXTURE0 + sheet.unit)
        gl!.texImage2D(gl!.TEXTURE_2D, 0, gl!.RGBA, tw, th, 0, gl!.RGBA, gl!.UNSIGNED_BYTE, null)
      }
      gl!.viewport(0, 0, tw, th)
      gl!.uniform1i(pass!.V, soft.unit)
      gl!.uniform1i(pass!.U, shadow.unit)
      gl!.uniform2f(pass!.R, tw, th)
      gl!.uniformMatrix3fv(pass!.A, false, outer)
      gl!.uniformMatrix3fv(pass!.B, false, inner)
      gl!.uniformMatrix3fv(pass!.D, false, core)
      gl!.uniform3f(pass!.W, WARM[0], WARM[1], WARM[2])
      gl!.uniform3f(pass!.C, wide ? aside : 0, wide ? 0.06 : 0.3, wide ? Math.min(2.95, 1.15 + w / h) : 1.9 * Math.min(1, w / h / 0.46))
      gl!.uniform1f(pass!.S, calm.matches ? 0 : Math.floor(clock * 60) % 64)
      gl!.drawArrays(gl!.TRIANGLES, 0, 3)
    }
    if (!shown) {
      shown = true
      ready()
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
  const watch = new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting
    wake()
  })
  watch.observe(canvas)
  const size = new ResizeObserver(wake)
  size.observe(canvas)
  canvas.addEventListener('pointerdown', grab)
  canvas.addEventListener('pointermove', move)
  canvas.addEventListener('pointerup', drop)
  canvas.addEventListener('pointercancel', drop)
  document.addEventListener('visibilitychange', wake)
  return () => {
    cancelAnimationFrame(frame)
    watch.disconnect()
    size.disconnect()
    document.removeEventListener('visibilitychange', wake)
    gl.getExtension('WEBGL_lose_context')?.loseContext()
  }
}
