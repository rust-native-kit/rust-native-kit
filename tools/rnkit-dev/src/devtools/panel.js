const $=id=>document.getElementById(id);
const el=(tag,cls,text)=>{const x=document.createElement(tag);if(cls)x.className=cls;if(text!=null)x.textContent=text;return x;};
const icon=name=>{const ns='http://www.w3.org/2000/svg',s=document.createElementNS(ns,'svg'),u=document.createElementNS(ns,'use');u.setAttribute('href','#i-'+name);s.setAttribute('aria-hidden','true');s.append(u);return s;};
const stage=$('stage'),screen=$('screen'),rows=$('rows');
// The current screen. `show` replaces all of it.
const M={w:390,h:800,image:null};
let all=new Map();
const LAYOUT=new Set(['col','row','stack','page','component','screen']);
const NAMES={col:'Column',row:'Row',stack:'Stack',scroll_view:'Scroll view',page:'Page',text:'Text',button:'Button',icon:'Icon',image:'Image',component:'Component',screen:'Screen',slider:'Slider',switch:'Switch',native:'Native view',list:'List',text_field:'Text field',text_area:'Text area',select:'Select',checkbox:'Checkbox',radio:'Radio button',progress:'Progress',date_picker:'Date',time_picker:'Time',presentation:'Dialog'};
const short=(t,n)=>{t=t.replace(/\s+/g,' ');return t.length>n?t.slice(0,n-1).trimEnd()+'…':t;};
const round=v=>Math.round(v*10)/10;

// ---------- the views worth showing
const shown=n=>n.r&&n.vis&&n.r[2]>0&&n.r[3]>0&&n.r[1]<M.h;
const paints=n=>n.bg||n.grad||n.bw;
function link(){
for(const n of all.values())n.kids=[];
for(const n of all.values())all.get(n.p)?.kids.push(n);
// A button draws on a surface of its own inside. Read both as one.
for(const n of all.values())if(n.k==='button'){
  const s=n.kids.find(k=>k.k==='stack'&&k.r&&k.r.every((v,i)=>Math.abs(v-n.r[i])<1));
  if(s&&!paints(n)){for(const k of ['bg','grad','bw','bc','rad','pad','sh'])n[k]=s[k];n.b=[...(n.b||[]),...(s.b||[])];s.merged=true;const inner=s.kids[0];if(inner&&LAYOUT.has(inner.k))n.gap=inner.gap;}
}
}
let every=false,view;
function build(){
  const map=new Map();
  const visit=(n,parent,depth)=>{
    const kids=n.kids;const seen=n.r?shown(n):true;
    const drop=!every&&(n.merged||(n.k==='page')||(LAYOUT.has(n.k)&&!n.c&&!paints(n)&&!((n.gap||n.pad?.some(Boolean))&&kids.filter(k=>k.r?shown(k):true).length>1)));
    let me=parent,d=depth;
    if(seen&&!drop&&(n.r||n.c)){const item={n,p:parent,d:depth,kids:[]};map.set(n.id,item);if(parent)map.get(parent).kids.push(n.id);me=n.id;d=depth+1;}
    if(seen)for(const k of kids)visit(k,me,d);
  };
  for(const n of all.values())if(!all.has(n.p))visit(n,null,0);
  // A component without a visible part of this screen says nothing.
  for(const [id,v] of [...map].reverse())if(!v.n.r){if(!v.kids.length){map.delete(id);const p=map.get(v.p);if(p)p.kids=p.kids.filter(k=>k!==id);}else v.r=union(v.kids.map(k=>map.get(k).r||map.get(k).n.r));}
  view=map;
}
const union=rs=>{const a=Math.min(...rs.map(r=>r[0])),b=Math.min(...rs.map(r=>r[1]));return[a,b,Math.max(...rs.map(r=>r[0]+r[2]))-a,Math.max(...rs.map(r=>r[1]+r[3]))-b];};
const rect=id=>view.get(id)?.r||view.get(id)?.n.r||all.get(id)?.r;
const label=n=>n.c?n.c:n.t&&(n.k==='text'||n.k==='button')?n.t:NAMES[n.k]||n.k;
const glyph=n=>n.c?'component':['col','row','stack','text','button','icon','scroll_view','page','image'].includes(n.k)?n.k:'control';

// ---------- tree
const folded=new Set();let sel=null,hot=null;
function draw(){
  const q=$('search').value.trim().toLowerCase();let keep=null;
  if(q){keep=new Set();for(const [id,v] of view)if((label(v.n)+' '+(NAMES[v.n.k]||'')+' '+(v.n.src?.file||'')).toLowerCase().includes(q))for(let i=id;i;i=view.get(i).p)keep.add(i);}
  const list=[];const walk=id=>{const v=view.get(id);if(keep&&!keep.has(id))return;list.push(id);if(keep||!folded.has(id))v.kids.forEach(walk);};
  for(const [id,v] of view)if(!v.p)walk(id);
  rows.querySelectorAll('.vrow,.none').forEach(x=>x.remove());
  list.forEach((id,i)=>{
    const {n,d,kids}=view.get(id),r=el('div','vrow'+(n.c?' c':LAYOUT.has(n.k)?' lay':''));
    r.dataset.id=id;r.style.paddingLeft=4+Math.min(d,12)*12+'px';r.style.animationDelay=Math.min(i*9,260)+'ms';
    r.setAttribute('role','treeitem');r.setAttribute('aria-level',d+1);
    const f=el('button','fold'+(folded.has(id)?'':' open'));f.type='button';f.tabIndex=-1;
    if(kids.length){f.append(icon('fold'));f.setAttribute('aria-label','Fold');f.onclick=e=>{e.stopPropagation();folded.has(id)?folded.delete(id):folded.add(id);rows.classList.add('still');draw();};}
    else f.style.visibility='hidden';
    const name=el('span','n'+(n.t?' q':''));const text=label(n),at=q?text.toLowerCase().indexOf(q):-1;
    if(at>=0){name.append(text.slice(0,at),el('mark','',text.slice(at,at+q.length)),text.slice(at+q.length));}else name.textContent=text;
    r.append(f,icon(glyph(n)),name);
    if(n.b?.some(b=>b.reads.some(x=>x.name)))r.append(Object.assign(el('i','s'),{title:'Follows state'}));
    r.onmouseenter=()=>hover(id);r.onmouseleave=()=>hover(null);r.onclick=()=>choose(id);r.ondblclick=()=>focus(id);
    rows.append(r);
  });
  if(!list.length)rows.append(el('p','none','Nothing on this screen has that name.'));
  $('count').textContent=view.size;mark();
}
function mark(){
  const pill=rows.querySelector('.pill');let row=null;
  rows.querySelectorAll('.vrow').forEach(r=>{const on=+r.dataset.id===sel;r.classList.toggle('on',on);r.setAttribute('aria-selected',on);if(on)row=r;});
  pill.classList.toggle('on',!!row);if(!row)return;
  pill.style.setProperty('--y',row.offsetTop+'px');
  const top=row.offsetTop,h=rows.clientHeight;if(top<rows.scrollTop+30||top>rows.scrollTop+h-60)rows.scrollTo({top:top-h/2,behavior:'smooth'});
}

// ---------- the screen
let cam={k:1,x:0,y:0},fitK=1,turn={x:0,y:0},mode='pick',picked=0;
function fit(){const c=$('camera').getBoundingClientRect();fitK=Math.max(.3,Math.min((c.height-44)/M.h,(c.width-60)/M.w));cam={k:fitK,x:0,y:0};screen.style.width=M.w+'px';screen.style.height=M.h+'px';pose();}
function pose(){
  screen.style.setProperty('--k',cam.k);
  // The box keeps its full size in the layout, so center it by hand.
  const c=$('camera');screen.style.position='absolute';screen.style.left=(c.clientWidth-M.w)/2+'px';screen.style.top=(c.clientHeight-M.h)/2+'px';
  screen.style.transform=`translate3d(${cam.x}px,${cam.y}px,0) scale3d(${cam.k},${cam.k},${cam.k}) rotateX(${turn.x}deg) rotateY(${turn.y}deg)`;
}
function focus(id){const r=rect(id);if(!r||mode!=='pick')return;const c=$('camera');const k=Math.min(4,Math.max(fitK,Math.min(c.clientWidth*.55/r[2],c.clientHeight*.5/r[3])));cam={k,x:-(r[0]+r[2]/2-M.w/2)*k,y:-(r[1]+r[3]/2-M.h/2)*k};pose();}
const clip=r=>{const x=Math.max(0,r[0]),y=Math.max(0,r[1]);return[x,y,Math.min(M.w,r[0]+r[2])-x,Math.min(M.h,r[1]+r[3])-y];};
const place=(x,r,rad=0,out=0)=>{x.style.transform=`translate(${r[0]-out}px,${r[1]-out}px)`;x.style.width=r[2]+out*2+'px';x.style.height=r[3]+out*2+'px';x.style.setProperty('--r',rad+out+'px');};
const put=(cls,r,rad=0)=>{const x=el('i',cls);x.style.cssText=`left:${r[0]}px;top:${r[1]}px;width:${Math.max(0,r[2])}px;height:${Math.max(0,r[3])}px`;x.style.setProperty('--r',rad+'px');return x;};
function hover(id,from){
  hot=id;const h=$('hover');const n=id&&view.get(id)?.n;
  h.classList.toggle('on',!!id&&id!==sel);
  if(id){const was=h.dataset.on;if(!was){h.style.transition='none';}place(h,clip(rect(id)),n.rad||0);if(!was){h.offsetWidth;h.style.transition='';}h.dataset.on=1;}else delete h.dataset.on;
  rows.querySelectorAll('.vrow').forEach(r=>r.classList.toggle('hot',+r.dataset.id===id));
  document.querySelectorAll('.plane').forEach(p=>p.classList.toggle('hot',+p.dataset.id===id));
  const tip=$('tip');tip.classList.toggle('on',!!(id&&from&&id!==sel));
  if(id&&from){const r=rect(id);tip.replaceChildren(short(label(n),34),el('small','',`${Math.round(r[2])} × ${Math.round(r[3])}`));const b=stage.getBoundingClientRect();tip.style.transform=`translate(${Math.min(from.clientX-b.left+14,b.width-tip.offsetWidth-10)}px,${from.clientY-b.top+18}px)`;}
}
const within=id=>{const p=[];for(let i=id;i;i=view.get(i)?.p)p.push(i);return p;};
function under(x,y){let best=null,size=1e12;for(const [id,v] of view){const r=clip(v.r||v.n.r);if(x<r[0]||y<r[1]||x>r[0]+r[2]||y>r[1]+r[3])continue;const a=r[2]*r[3];if(a<=size){size=a;best=id;}}return best;}
const at=e=>{const b=$('shot').getBoundingClientRect();return[(e.clientX-b.left)/b.width*M.w,(e.clientY-b.top)/b.height*M.h];};

function choose(id,{keepStep}={}){
  if(!view.has(id)){const up=all.get(id)?.p;if(up)return choose(up);return;}
  sel=id;for(let i=view.get(id).p;i;i=view.get(i).p)if(folded.delete(i))var redraw=true;
  if(redraw)draw();else mark();
  if(!keepStep)setStep(null,true);
  const n=view.get(id).n,r=rect(id),s=$('sel');
  s.classList.add('on');place(s,clip(r),n.rad||0);s.classList.toggle('low',r[1]+r[3]>M.h-40);
  tween($('size'),id,r);pads(n,r);measure(id,r);
  document.querySelectorAll('.plane').forEach(p=>p.classList.toggle('on',+p.dataset.id===id));
  if(hot===id)$('hover').classList.remove('on');
  inspect(id);
}
let last=[0,0];function tween(x,id,r){const a=last,b=[r[2],r[3]],t0=performance.now();last=b;(function f(t){const p=Math.min(1,(t-t0)/320),e=1-(1-p)**4;x.textContent=b.map((v,i)=>round(a[i]+(v-a[i])*e).toFixed(p<1?0:v%1?1:0)).join(' × ');if(p<1&&sel===id)requestAnimationFrame(f);})(t0);}
function pads(n,r){
  const box=$('pads');box.replaceChildren();if(!n.pad)return;const [t,e,b,s]=n.pad,[x,y,w,h]=r;
  for(const [v,q] of [[t,[x,y,w,t]],[b,[x,y+h-b,w,b]],[s,[x,y+t,s,h-t-b]],[e,[x+w-e,y+t,e,h-t-b]]])if(v)box.append(put('pd',clip(q)));
  if(n.gap){const inner=n.k==='button'?n.kids.flatMap(k=>k.kids).flatMap(k=>k.kids):n.kids;const k=inner.filter(shown).map(k=>k.r);const side=n.k==='button'?inner.length&&Math.abs(k[0]?.[1]-k[1]?.[1])<20:n.dir==='row';
    for(let i=1;i<k.length;i++){const a=k[i-1],c=k[i];box.append(put('pd g',clip(side?[a[0]+a[2],y+t,c[0]-a[0]-a[2],h-t-b]:[x+s,a[1]+a[3],w-s-e,c[1]-a[1]-a[3]])));}}
}
// The distance to the box around it, on each side.
function measure(id,r){
  const box=$('lines');box.replaceChildren();let p=view.get(id).p;while(p&&rect(p).every((v,i)=>Math.abs(v-r[i])<1))p=view.get(p).p;if(!p)return;
  const o=clip(rect(p)),k=cam.k,ns='http://www.w3.org/2000/svg',cx=r[0]+r[2]/2,cy=r[1]+r[3]/2;
  for(const [v,x1,y1,x2,y2] of [[r[0]-o[0],o[0],cy,r[0],cy],[o[0]+o[2]-r[0]-r[2],r[0]+r[2],cy,o[0]+o[2],cy],[r[1]-o[1],cx,o[1],cx,r[1]],[o[1]+o[3]-r[1]-r[3],cx,r[1]+r[3],cx,o[1]+o[3]]]){
    if(v*k<14)continue;const g=document.createElementNS(ns,'g'),l=document.createElementNS(ns,'path'),t=document.createElementNS(ns,'text');
    l.setAttribute('d',`M${x1} ${y1}L${x2} ${y2}`);const down=x1===x2;const below=down&&y1===r[1]+r[3];
    t.setAttribute('x',down?x1+6/k:(x1+x2)/2);t.setAttribute('y',down?(y1+y2)/2+(below?14/k:4/k):y1-6/k);t.setAttribute('text-anchor',down?'start':'middle');t.textContent=Math.round(v);g.append(l,t);box.append(g);}
}

// ---------- layers
function planes(){
  const box=$('planes');box.replaceChildren();const shot=stage.classList.contains('drawn')?null:$('shot').src;
  for(const [id,v] of view){const n=v.n;if(!n.r)continue;const r=clip(n.r);if(r[2]<1||r[3]<1)continue;
    const leaf=n.k==='text'||n.k==='icon'||n.k==='image'||!LAYOUT.has(n.k)&&!['button','scroll_view'].includes(n.k);
    const x=el('div','plane');x.dataset.id=id;x.style.cssText=`left:${r[0]}px;top:${r[1]}px;width:${r[2]}px;height:${r[3]}px`;
    if(n.rad)x.style.borderRadius=n.rad+'px';
    if(leaf&&!shot){x.textContent=n.t||'';if(n.fg)x.style.color=css(n.fg);if(n.bg)x.style.backgroundColor=css(n.bg);if(n.font)x.style.fontSize=n.font[0]+'px';}
    else if(leaf){x.style.backgroundImage=`url(${shot})`;x.style.backgroundSize=`${M.w}px ${M.h}px`;x.style.backgroundPosition=`${-r[0]}px ${-r[1]}px`;x.style.borderRadius='4px';}
    else if(n.grad)x.style.background=n.grad;else if(n.bg)x.style.backgroundColor=css(n.bg);else x.classList.add('empty');
    if(n.bw)x.style.border=`${n.bw}px solid ${css(n.bc)}`;
    x.onmouseenter=e=>hover(id,e);x.onmousemove=e=>hover(id,e);x.onmouseleave=()=>hover(null);x.onclick=()=>{if(!dragged)choose(id);};
    if(id===sel)x.classList.add('on');box.append(x);}
}
const css=c=>`rgba(${c.join(',')})`;
function lift(on){const gap=on?+$('spread').querySelector('input').value:0;const deepest=Math.max(0,...[...view.values()].map(v=>v.d));$('planes').style.transform=`translateZ(${-deepest*gap/2}px)`;document.querySelectorAll('.plane').forEach(p=>{const d=view.get(+p.dataset.id)?.d||0;p.style.transform=`translateZ(${d*gap}px)`;p.style.transitionDelay=on===2?'0s':d*22+'ms';});}
function setMode(m){
  if(m===mode)return;mode=m;document.querySelectorAll('[data-mode]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.mode===m));thumb();hover(null);
  clearTimeout(picked);$('spread').hidden=m!=='layers';
  if(m==='layers'){planes();stage.classList.add('layers');document.body.offsetWidth;turn={x:14,y:-36};cam={k:fitK*.82,x:0,y:14};pose();requestAnimationFrame(()=>lift(1));}
  else{turn={x:0,y:0};cam={k:fitK,x:0,y:0};pose();lift(0);picked=setTimeout(()=>{stage.classList.remove('layers');if(!stage.classList.contains('drawn'))$('planes').replaceChildren();if(sel)choose(sel);},820);}
}
function thumb(){const b=document.querySelector('[data-mode][aria-pressed=true]'),t=document.querySelector('.thumb');t.style.setProperty('--x',b.offsetLeft+'px');t.style.setProperty('--w',b.offsetWidth+'px');}
let drag=null,dragged=false;
stage.addEventListener('pointerdown',e=>{if(e.target.closest('#replay,#spread,.pin'))return;dragged=false;drag={x:e.clientX,y:e.clientY,tx:turn.x,ty:turn.y,cx:cam.x,cy:cam.y};});
addEventListener('pointermove',e=>{
  if(drag&&e.buttons){const dx=e.clientX-drag.x,dy=e.clientY-drag.y;if(Math.hypot(dx,dy)>4)dragged=true;if(!dragged)return;screen.classList.add('turning');
    if(mode==='layers')turn={x:Math.max(-80,Math.min(80,drag.tx-dy*.35)),y:drag.ty+dx*.35};else if(cam.k>fitK*1.02){cam.x=drag.cx+dx;cam.y=drag.cy+dy;}pose();return;}
  if(mode==='pick'&&stage.contains(e.target)&&!e.target.closest('#replay,.pin')){const [x,y]=at(e);hover(x>=0&&y>=0&&x<=M.w&&y<=M.h?under(x,y):null,e);}
});
addEventListener('pointerup',()=>{drag=null;screen.classList.remove('turning');});
stage.addEventListener('mouseleave',()=>hover(null));
stage.addEventListener('click',e=>{if(mode!=='pick'||dragged||e.target.closest('#replay,.pin'))return;const [x,y]=at(e);if(x<0||y<0||x>M.w||y>M.h)return;const id=under(x,y);if(id)choose(id);});
stage.addEventListener('dblclick',e=>{if(mode==='pick'&&sel&&!e.target.closest('#replay'))focus(sel);});
stage.addEventListener('wheel',e=>{if(e.target.closest('#replay'))return;e.preventDefault();screen.classList.add('zooming');clearTimeout(stage.z);stage.z=setTimeout(()=>{screen.classList.remove('zooming');if(sel&&mode==='pick')measure(sel,rect(sel));},160);
  if(e.ctrlKey||e.metaKey){const c=$('camera').getBoundingClientRect(),k=Math.max(fitK*.6,Math.min(6,cam.k*Math.exp(-e.deltaY*.01))),f=k/cam.k,mx=e.clientX-c.left-c.width/2,my=e.clientY-c.top-c.height/2;cam={k,x:mx-(mx-cam.x)*f,y:my-(my-cam.y)*f};}else if(cam.k>fitK*1.02||mode==='layers'){cam.x-=e.deltaX;cam.y-=e.deltaY;}pose();},{passive:false});

// ---------- the selected view
const rgb=c=>c[3]<1?`Color::rgba(${c[0]}, ${c[1]}, ${c[2]}, ${Math.round(c[3]*255)})`:c[0]===255&&c[1]===255&&c[2]===255?'Color::WHITE':`Color::rgb(${c[0]}, ${c[1]}, ${c[2]})`;
const hex=c=>'#'+c.slice(0,3).map(v=>v.toString(16).padStart(2,'0')).join('');
const part=(title,...body)=>{const s=el('section','b');s.append(el('h2','',title),...body);return s;};
async function copy(text){try{await navigator.clipboard.writeText(text);}catch{const t=el('textarea');t.value=text;document.body.append(t);t.select();document.execCommand('copy');t.remove();}}
function copied(b,text){b.onclick=async()=>{await copy(text);const u=b.querySelector('use');if(u){u.setAttribute('href','#i-check');setTimeout(()=>u.setAttribute('href','#i-copy'),1100);}};return b;}
const states=n=>{const m=new Map();for(const b of n.b||[])for(const r of b.reads)if(r.name)m.set(r.id,r);return[...m.values()];};
const readers=id=>[...view].filter(([,v])=>v.n.b?.some(b=>b.reads.some(r=>r.id===id))).map(([i])=>i);
function paintCode(line){const f=document.createDocumentFragment();for(const m of line.matchAll(/("(?:\\.|[^"\\])*")|(\b\d[\d_.]*(?:_?[iuf]\d+)?\b)|([a-z_]\w*!?)(?=\()|([\s\S])/g))f.append(m[1]?el('span','str',m[1]):m[2]?el('span','num',m[2]):m[3]?el('span','fnn',m[3]):m[4]);return f;}
function inspect(id){
  const v=view.get(id),n=v.n,r=rect(id),box=$('info');box.replaceChildren();box.scrollTop=0;
  const t=el('div','title'),w=el('div');w.style.minWidth=0;w.append(el('h1','',n.c?n.c+'()':label(n)),el('p','',n.c?'Component':n.t&&label(n)===n.t?NAMES[n.k]:`${v.kids.length} inside`));t.append(icon(glyph(n)),w);if(n.k==='button'&&n.on!==false){const b=el('button','try','Press');b.type='button';b.title='Press it in the app';b.onclick=()=>onPress(id);t.append(b);}box.append(t);
  const path=el('nav','path');path.setAttribute('aria-label','Inside of');within(id).slice(1,5).reverse().forEach((p,i)=>{if(i)path.append(icon('fold'));const b=el('button','',short(label(view.get(p).n),18));b.type='button';b.onclick=()=>choose(p);b.onmouseenter=()=>hover(p);b.onmouseleave=()=>hover(null);path.append(b);});if(path.childElementCount)box.append(path);
  if(n.r){
    const flat=!n.pad.some(Boolean);const b=el('div','box'+(flat?' flat':'')),p=el('div','bp'),c=el('div','bc',`${round(r[2]-n.pad[1]-n.pad[3])} × ${round(r[3]-n.pad[0]-n.pad[2])}`);const s=x=>x?Math.min(38,17+x*.5):9;const [pt,pe,pb,ps]=n.pad;
    const inset=`${22+s(pt)*.85}px ${34+s(pe)*1.15}px ${22+s(pb)*.85}px ${34+s(ps)*1.15}px`;c.style.inset='62px 120px';requestAnimationFrame(()=>requestAnimationFrame(()=>c.style.inset=flat?'40px 60px':inset));b.append(p,c);
    const tag=(val,st)=>{if(flat)return;const x=el('span','pv'+(val?'':' zero'),round(val));Object.assign(x.style,st);b.append(x);};
    tag(pt,{top:22+s(pt)*.42-8+'px',left:'50%',translate:'-50% 0'});tag(pb,{bottom:22+s(pb)*.42-8+'px',left:'50%',translate:'-50% 0'});tag(ps,{left:34+s(ps)*.57+'px',top:'50%',translate:'-50% -50%'});tag(pe,{right:34+s(pe)*.57+'px',top:'50%',translate:'50% -50%'});
    if(flat)b.append(el('span','np','No padding'));box.append(part('Size and padding',b));
    const d=el('dl','facts');const row=(k,...x)=>{const dd=el('dd');dd.append(...x);d.append(el('dt','',k),dd);};
    const color=(k,c)=>{const s=el('i','sw');s.style.background=css(c);const q=el('button','col');q.type='button';q.title='Copy '+rgb(c);q.append(s,hex(c),icon('copy'));row(k,copied(q,rgb(c)));};
    if(n.grad){const s=el('i','sw');s.style.background=n.grad;s.style.width='64px';row('Background',s);}else if(n.bg)color('Background',n.bg);
    {const ink=n.k==='button'?deep(n)?.fg||n.fg:n.fg;if(ink)color(n.k==='icon'?'Color':n.k==='text'||n.k==='button'?'Text color':'Tint',ink);}
    if(n.img)row('Picture',n.img.split('/').pop());if(n.v!=null)row('Value',String(n.v));if(n.on===false)row('Enabled','No');if(n.tag)row('Native class',el('code','',n.tag));
    if(n.k==='text'&&n.font)row('Font',`${n.font[0]} · ${({400:'Regular',500:'Medium',600:'Semibold',700:'Bold'})[n.font[1]]||n.font[1]}`);
    if(n.bw)color('Border',n.bc);if(n.rad)row('Corner radius',String(round(n.rad)));if(n.gap)row('Gap',String(n.gap));if(n.sh)row('Shadow','On');row('Position',`${round(r[0])}, ${round(r[1])}`);
    box.append(part('Look',d));
  }
  const st=states(n);
  if(st.length){const list=el('div');for(const s of st){const who=readers(s.id),b=el('button','st');b.type='button';b.append(el('b','',s.name),el('span','',`${who.length} ${who.length===1?'view follows':'views follow'}`));const show=()=>{$('glow').replaceChildren(...who.map((i,k)=>{const x=put('rd',clip(rect(i)),view.get(i).n.rad||4);x.style.animationDelay=k*16+'ms';return x;}));};b.onmouseenter=b.onfocus=show;b.onmouseleave=b.onblur=()=>$('glow').replaceChildren();b.title=s.at?`${s.at.file}:${s.at.line}`:'';list.append(b);}box.append(part('State it follows',list));}
  if(n.code){const c=el('div','code'),where=`${n.src.file}:${n.code.at}`,b=el('button');b.type='button';b.title='Copy the location';b.append(where,icon('copy'));const pre=el('pre');n.code.lines.forEach((l,i)=>{const k=n.code.from+i,x=el('div',k===n.code.at?'at':'');x.append(el('i','',k),paintCode(l||' '));pre.append(x);});c.append(copied(b,where),pre);box.append(part('Code',c));}
  else box.append(part('Code',el('p','soft','Made by Rust Native Kit itself.')));
  $('note').placeholder=`Change ${n.t&&label(n)===n.t?'“'+short(n.t,14)+'”':n.c?n.c+'()':'this '+label(n).toLowerCase()} to…`;
}
const deep=n=>{for(const k of n.kids){if(k.k==='text')return k;const d=deep(k);if(d)return d;}};

// ---------- notes for the AI
const notes=[];
function showNotes(){
  $('notes').replaceChildren(...notes.map((q,i)=>{const r=el('div','nt'),b=el('button'),x=el('button','x');b.type=x.type='button';b.append(q.text,el('small','',short(label(all.get(q.id)||q.was),34)));b.onclick=()=>choose(q.id);x.append(icon('close'));x.setAttribute('aria-label','Remove note');x.onclick=()=>{notes.splice(i,1);showNotes();saved();};r.append(el('b','',i+1),b,x);return r;}));
  $('pins').replaceChildren(...notes.map((q,i)=>{const at=rect(q.id),r=clip(at||[0,0,0,0]),p=el('button','pin',i+1);p.hidden=!at;p.style.left=r[0]+r[2]+'px';p.style.top=r[1]+'px';if(i<notes.length-1)p.style.animation='none';p.title=q.text;p.onclick=()=>choose(q.id);return p;}));
  document.querySelector('#hand .a').textContent=notes.length>1?`Copy ${notes.length} notes for AI`:'Copy for AI';
  $('linked').hidden=!notes.length;
}
function describe(id,note,i){
  const n=all.get(id)||notes.find(q=>q.id===id)?.was,r=rect(id)||n.r,out=[`${i}. ${n.c?`Component \`${n.c}\``:`${NAMES[n.k]||n.k}${n.t?` "${short(n.t,60)}"`:''}`}${n.src?` at ${n.src.file}:${n.src.line}`:''}`];let c=n;while(c&&!c.c)c=all.get(c.p);
  if(note)out.push(`   Change: ${note}`);if(c&&c!==n)out.push(`   Inside: ${c.c}()`);
  if(n.r){const f=[`${round(r[2])} × ${round(r[3])}`];if(n.pad.some(Boolean))f.push(`padding ${n.pad.map(round).join(' ')} (top right bottom left)`);if(n.gap)f.push(`gap ${n.gap}`);if(n.bg)f.push(`background ${rgb(n.bg)}`);if(n.rad)f.push(`radius ${round(n.rad)}`);if(n.k==='text'&&n.font)f.push(`font size ${n.font[0]}`);if(n.k==='text'&&n.fg)f.push(`color ${rgb(n.fg)}`);out.push(`   Now: ${f.join(', ')}`);}
  const s=states(n);if(s.length)out.push(`   Follows state: ${s.map(x=>x.name+(x.at?` (${x.at.file}:${x.at.line})`:'')).join(', ')}`);return out.join('\n');
}
const prompt=()=>{const list=notes.length?notes:[{id:sel,text:$('note').value.trim()}];return`This is a Rust Native Kit app. ${list.some(x=>x.text)?'Make the changes below.':'Look at the view below.'}\n\n${list.map((q,i)=>describe(q.id,q.text,i+1)).join('\n\n')}\n\nEdit only what the notes ask for. Find exact function signatures with \`rnkit api <name> --common\`. Run \`rnkit check\` when you are done.`;};
const saved=()=>onNotes(notes.map((q,i)=>({number:i+1,text:q.text,about:describe(q.id,q.text,i+1)})));
let onNotes=()=>{};export const whenNotes=f=>{onNotes=f;};
let onPress=()=>{};export const whenPressed=f=>{onPress=f;};
$('note').oninput=()=>$('add').disabled=!$('note').value.trim();
$('note').onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();$('ask').requestSubmit();}e.stopPropagation();};
$('ask').onsubmit=e=>{e.preventDefault();const text=$('note').value.trim();if(!text||!sel)return;notes.push({id:sel,text,was:all.get(sel)});$('note').value='';$('add').disabled=true;showNotes();saved();$('notes').scrollTop=1e5;};
$('hand').onclick=async()=>{if($('note').value.trim())$('ask').requestSubmit();await copy(prompt());$('hand').classList.add('ok');clearTimeout($('hand').t);$('hand').t=setTimeout(()=>$('hand').classList.remove('ok'),1900);};

// ---------- recent presses
let step=null;const steps=[];
const count=(s,...k)=>s.events.filter(e=>k.includes(e.stage)).length;
const ms=us=>us==null?'':us<100?'under 0.1 ms':(us/1000).toFixed(1)+' ms';
const stateName=id=>{for(const n of all.values())for(const b of n.b||[])for(const r of b.reads)if(r.id===id&&r.name)return r.name;};
function record(s){
  steps.push(s);if(steps.length>20){steps.shift();$('steps').firstElementChild.remove();if(step!==null)setStep(null);}
  $('steps').querySelector('.quiet')?.remove();
  const b=el('button','step');b.type='button';b.setAttribute('aria-pressed','false');
  const th=el('i','th'),t=el('span'),w=el('span','wave');
  if(s.after&&s.rect){const [x,y,rw,rh]=s.rect,z=.5;th.style.backgroundImage=`url(${s.after})`;th.style.backgroundSize=`${s.w*z}px`;th.style.backgroundPosition=`${29-(x+rw/2)*z}px ${31-(y+rh/2)*z}px`;}
  t.append(el('b','',s.name),el('small','',[`${count(s,'apply')} updated`,ms(s.us)].filter(Boolean).join(' · ')),w);
  const seen=s.events.filter(e=>['write','apply','create','remove','calculate'].includes(e.stage));
  seen.forEach((e,i)=>{const x=el('i',e.stage);x.style.left=`calc(${i/Math.max(1,seen.length-1)*96}% + 2px)`;w.append(x);});w.append(el('u'));
  b.append(th,t);b.onclick=()=>play(steps.indexOf(s));$('steps').append(b);$('steps').scrollTo({left:1e6,behavior:'smooth'});
}
function setStep(i,quiet){step=i;stage.classList.toggle('past',i!==null);document.querySelectorAll('.step').forEach((x,k)=>x.setAttribute('aria-pressed',k===i));if(i===null){$('next').style.opacity=0;$('glow').replaceChildren();}}
function play(i){
  if(mode!=='pick')setMode('pick');const s=steps[i],card=document.querySelectorAll('.step')[i];
  cam={k:fitK,x:0,y:0};pose();setStep(i);$('sel').classList.remove('on');$('pads').replaceChildren();$('lines').replaceChildren();$('glow').replaceChildren();
  const nx=$('next');if(s.before){nx.style.transition='none';nx.src=s.before;nx.style.opacity=1;nx.offsetWidth;nx.style.transition='';}
  if(s.rect){const tap=el('i','tap');tap.style.left=s.rect[0]+s.rect[2]/2+'px';tap.style.top=s.rect[1]+s.rect[3]/2+'px';$('glow').append(tap);}
  card.classList.remove('playing');card.offsetWidth;card.classList.add('playing');
  clearTimeout(play.t);play.t=setTimeout(()=>{if(step!==i)return;if(s.after)nx.src=s.after;s.touched.forEach((r,k)=>{const x=put('fl',clip(r),4);x.style.animationDelay=k*45+'ms';$('glow').append(x);});},430);
  report(s);
}
function report(s){
  const box=$('info');box.replaceChildren();box.scrollTop=0;const t=el('div','title'),w=el('div');w.append(el('h1','',`${s.verb} “${short(s.name,40)}”`),el('p','',s.us==null?'Recorded':`Everything ran in ${ms(s.us)}`));t.append(icon(s.k==='button'?'button':'control'),w);box.append(t);
  const changed=[...new Set(s.events.filter(e=>e.stage==='write').map(e=>e.state))].map(id=>stateName(id)||'a value');
  const ul=el('ul','done');for(const [k,txt] of [[changed.length,`state changed: ${changed.join(', ')}`],[count(s,'apply'),'properties updated on the screen'],[count(s,'unchanged'),'checked and already right'],[count(s,'create'),'views made'],[count(s,'remove'),'views removed']])if(k){const li=el('li');li.append(el('b','',k),txt);ul.append(li);}
  if(!ul.childElementCount)ul.append(el('li','','Nothing on the screen depended on this press.'));
  box.append(part('What happened',ul));
  const made=count(s,'create');if(made>2&&count(s,'remove')>2)box.append(part('Worth a look',el('p','',`This press made ${made} views again. That happens when the key of a keyed() view changes. Keep the key the same if only a color or a size changes.`)));
  if(all.has(s.view)){const b=el('button','st');b.type='button';b.append(el('b','',short(s.name,24)),el('span','','Show it'));b.onclick=()=>choose(s.view);box.append(part('Where',b));}
}
$('now').onclick=()=>{const id=view.has(sel)?sel:[...view.keys()][0];if(id)choose(id);else setStep(null);};

// ---------- keys and start
document.querySelectorAll('[data-mode]').forEach(b=>b.onclick=()=>setMode(b.dataset.mode));
$('spread').querySelector('input').oninput=()=>lift(2);
$('fit').onclick=()=>{if(mode==='layers'){turn={x:14,y:-36};cam={k:fitK*.82,x:0,y:14};pose();}else{fit();if(sel)choose(sel);}};
$('theme').onclick=()=>{const dark=document.documentElement.dataset.theme?document.documentElement.dataset.theme==='dark':matchMedia('(prefers-color-scheme:dark)').matches;const go=()=>document.documentElement.dataset.theme=dark?'light':'dark';document.startViewTransition?document.startViewTransition(go):go();};
$('search').oninput=draw;$('all').onchange=e=>{every=e.target.checked;build();draw();if(!view.has(sel))choose(sel);};
addEventListener('keydown',e=>{
  if(e.target.matches('input[type=search],textarea')){if(e.key==='Escape'){e.target.value='';e.target.blur();draw();}if(e.key==='Enter'&&e.target.id==='search'){const m=rows.querySelector('mark')?.closest('.vrow');if(m)choose(+m.dataset.id);}return;}
  if(e.metaKey||e.ctrlKey||e.altKey)return;const list=[...rows.querySelectorAll('.vrow')].map(r=>+r.dataset.id),i=list.indexOf(sel);
  const run={'/':()=>$('search').focus(),v:()=>setMode('pick'),l:()=>setMode(mode==='layers'?'pick':'layers'),0:()=>$('fit').click(),f:()=>focus(sel),n:()=>$('note').focus(),
    ArrowDown:()=>choose(list[Math.min(list.length-1,i+1)]),ArrowUp:()=>choose(list[Math.max(0,i-1)]),ArrowLeft:()=>{const v=view.get(sel);if(v.kids.length&&!folded.has(sel)){folded.add(sel);draw();}else if(v.p)choose(v.p);},ArrowRight:()=>{const v=view.get(sel);if(folded.delete(sel))draw();else if(v.kids[0])choose(v.kids[0]);},Escape:()=>{const p=view.get(sel)?.p;if(p)choose(p);}}[e.key];
  if(run&&!e.target.matches('input[type=range]')){e.preventDefault();run();}
});
addEventListener('resize',()=>{thumb();if(mode==='pick'){fit();if(sel)measure(sel,rect(sel));}});
build();fit();thumb();stage.classList.add('enter');setTimeout(()=>stage.classList.remove('enter'),1000);
/** Put a new screen on the stage and keep what is selected. */
export function show(next){
  const first=!all.size,old=all.get(sel);
  const size=next.w!==M.w||next.h!==M.h;
  M.w=next.w||M.w;M.h=next.h||M.h;all=new Map(next.nodes.map(n=>[n.id,n]));link();build();
  if(next.image)$('shot').src=next.image;
  stage.classList.toggle('drawn',!next.image);
  if(size||first){fit();$('shot').style.visibility='visible';}
  if(!view.has(sel)&&old){
    // A rebuilt view gets a new number. Find it again by its place in the code.
    const same=[...view].filter(([,v])=>v.n.src&&old.src&&v.n.src.file===old.src.file&&v.n.src.line===old.src.line&&v.n.k===old.k);
    sel=(same.find(([,v])=>v.n.t===old.t)||same[0])?.[0]??null;
  }
  for(const q of notes)if(!all.has(q.id)){const n=q.was,same=[...all.values()].find(x=>x.src&&n.src&&x.src.file===n.src.file&&x.src.line===n.src.line&&x.k===n.k);if(same){q.id=same.id;q.was=same;}}
  draw();showNotes();
  if(mode==='layers'||!next.image){planes();if(mode==='layers')lift(2);}
  if(!view.has(sel)){sel=null;$('sel').classList.remove('on');$('pads').replaceChildren();$('lines').replaceChildren();const pick=[...view].find(([,v])=>v.n.k==='button'&&v.n.src)||[...view].find(([,v])=>v.n.k==='text')||[...view][0];if(pick&&step===null)choose(pick[0]);}
  else if(step===null){if(document.activeElement!==$('note')&&!$('info').matches(':hover'))refreshed();else place($('sel'),clip(rect(sel)),view.get(sel).n.rad||0);}
}
function refreshed(){const top=$('info').scrollTop;const box=$('info');box.classList.add('still');choose(sel);box.scrollTop=top;requestAnimationFrame(()=>box.classList.remove('still'));}
export {record,all as nodes,label,rect,shown,short};
