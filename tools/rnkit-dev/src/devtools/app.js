// Read the running app and keep the panel in step with it. Every string from
// the app reaches the page through textContent.
import {show,record,nodes,label,rect,shown,short,whenNotes,whenPressed} from './panel.js';

const $=id=>document.getElementById(id);
const wait=ms=>new Promise(done=>setTimeout(done,ms));
let key=location.hash.slice(1);
if(key)history.replaceState(null,'',location.pathname);
try{if(key)sessionStorage.setItem('panel',key);else key=sessionStorage.getItem('panel');}catch{/* Private mode may disable it. */}

async function post(path,body){
  if(!key)throw Error('PRIVATE_LINK');
  let reply;
  try{reply=await fetch(path,{method:'POST',credentials:'omit',signal:AbortSignal.timeout(9000),headers:{'X-Rnkit-Panel':key,'Content-Type':'application/json'},body:JSON.stringify(body)});}
  catch{throw Error('DISCONNECTED');}
  if(reply.status===403)throw Error('PRIVATE_LINK');
  if(!reply.ok)throw Error('DISCONNECTED');
  return reply.json();
}
let sequence=0,run=null;
async function ask(method,args={}){
  const id=++sequence,reply=await post('/rpc',{jsonrpc:'2.0',id,method,params:method==='session.open'?{}:{run,...args}});
  if(reply.error)throw Error(reply.error.message);
  if(reply.id!==id||!reply.result)throw Error('INVALID_REPLY');
  return reply.result;
}

// ---------- source files
const files=new Map();
async function lines(file){
  if(!files.has(file))files.set(file,post('/source',{file}).then(r=>r.text.split('\n'),()=>[]));
  return files.get(file);
}
async function snippet(at){
  if(!at)return null;const all=await lines(at.file);if(all.length<at.line)return null;
  const from=Math.max(0,at.line-3),part=all.slice(from,at.line+4),indent=Math.min(...part.filter(l=>l.trim()).map(l=>l.length-l.trimStart().length));
  return{from:from+1,at:at.line,lines:part.map(l=>l.slice(indent))};
}
/** The name in `let name = state(...)`, which can start a few lines above. */
async function stateName(at){
  if(!at)return null;const all=await lines(at.file);
  for(let i=at.line-1;i>=Math.max(0,at.line-4);i--){const m=/let (?:mut )?(\w+)/.exec(all[i]||'');if(m)return m[1];}
  return null;
}

// ---------- one screen
const SPAN=2**32,color=v=>v==null?null:[v>>16&255,v>>8&255,v&255,1];
const KINDS={pressable:'button'},SIDES=['bottom','right','bottom right','top right'];
async function model(window){
  const windows=[],pages=[];
  let after;do{const r=await ask('window.list',{after});windows.push(...r.windows);after=r.next;}while(after);
  const main=windows.find(w=>w.window===window)||windows.filter(w=>!w.embedded).sort((a,b)=>b.controls-a.controls)[0]||windows[0];
  if(!main)return{windows,main:null};
  // A row of a long list lives in a small window of its own.
  for(const w of [main,...windows.filter(w=>w.embedded&&w!==main)].slice(0,60)){
    let revision,after;do{const r=await ask('screen.read',{window:w.window,revision,after});revision=r.revision;after=r.next;pages.push([w,r]);}while(after);
  }
  const size=pages[0][1],nodes=[];
  for(const [w,page] of pages)for(const {node:n,rect:r,look:l={},bindings=[]} of page.parts){
    const at=id=>id==null?null:w.window*SPAN+id;
    const k=n.kind==='native'?(l.image||l.foreground!=null?(l.image?'image':'icon'):'native'):KINDS[n.kind]||n.kind;
    const src=n.source||n.callsite||null;
    nodes.push({id:at(n.id),p:at(n.parent),k,c:n.component&&!n.component.startsWith('<')?n.component.split('::').pop():undefined,src,code:null,r:r||null,vis:!!r,tag:n.native,
      t:l.text||l.label||null,bg:color(l.background),grad:l.gradient?`linear-gradient(to ${SIDES[l.gradient[2]]||'bottom'},#${l.gradient[0].toString(16).padStart(6,'0')},#${l.gradient[1].toString(16).padStart(6,'0')})`:null,
      fg:color(l.foreground),bw:l.border?.[0]||0,bc:color(l.border?.[1]),rad:r?Math.min(l.radius||0,r[2]/2,r[3]/2):0,sh:!!l.elevation,pad:(l.padding||[0,0,0,0]).map(v=>Math.max(0,v-(l.border?.[0]||0))),gap:l.gap||0,font:l.font_size?[l.font_size,l.font_weight]:null,dir:k==='row'?'row':'column',img:l.image,v:l.value,on:l.enabled,
      b:bindings.map(b=>({id:b.id,prop:b.property,reads:b.reads.map(x=>({id:x.state,name:null,at:x.source}))}))});
  }
  const ids=new Set(nodes.map(n=>n.id));
  for(const n of nodes)if(n.p==null&&Math.floor(n.id/SPAN)!==main.window){const r=n.r||nodes.find(x=>Math.floor(x.id/SPAN)===Math.floor(n.id/SPAN)&&x.r)?.r;const list=r&&nodes.find(x=>x.k==='native'&&x.r&&Math.floor(x.id/SPAN)===main.window&&r[0]>=x.r[0]-1&&r[0]+r[2]<=x.r[0]+x.r[2]+1);if(list){n.p=list.id;list.k='list';}}
  for(const n of nodes)if(n.p!=null&&!ids.has(n.p))n.p=null;
  await Promise.all(nodes.map(async n=>{n.code=await snippet(n.src);await Promise.all(n.b.flatMap(b=>b.reads).map(async r=>{r.name=await stateName(r.at);}));}));
  return{windows,main,w:size.width,h:size.height,nodes};
}
async function picture(window){
  for(let i=0;i<40;i++){
    try{const r=await ask('screen.image',{window});return`data:image/${r.format};base64,${r.data}`;}
    catch(e){if(e.message!=='IMAGE_PENDING')return null;await wait(50);}
  }
  return null;
}

// ---------- presses, as they happen
const VERBS={press:'Pressed',adjust:'Moved',edit:'Typed in'};
let cursor=null,image=null;
async function listen(){
  let read;
  try{read=await ask('trace.since',cursor==null?{}:{after:cursor});}catch(e){if(e.message!=='INVALID_CURSOR')throw e;cursor=null;return[];}
  if(!read.profile.active){try{await ask('profile.start',{duration_ms:60000,capacity:8192});}catch(e){if(e.message!=='PROFILE_RUNNING')throw e;}}
  const events=[...read.events];while(read.next){read=await ask('trace.since',{after:read.next});events.push(...read.events);}
  if(events.length)cursor=events.at(-1).seq;
  const actions=new Map();for(const e of events)if(e.action){if(!actions.has(e.action))actions.set(e.action,[]);actions.get(e.action).push(e);}
  return[...actions.values()].filter(a=>a[0].stage==='input'&&VERBS[a[0].input]);
}

const NAMES={ios:'iOS',macos:'macOS',windows:'Windows',android:'Android',web:'Web'};
const TROUBLE={HOST_UNAVAILABLE:'The app does not answer. Bring it to the front.',NO_ACTIVE_BUILD:'Waiting for the app to finish building.',HOST_BUSY:'The app is busy.',DISCONNECTED:'rnkit dev has stopped. Start it again and press d.',PRIVATE_LINK:'Open DevTools with d in the terminal of rnkit dev.'};
function state(problem){$('notice').hidden=!problem;if(problem)$('notice').textContent=problem;document.body.classList.toggle('lost',!!problem);}
// ---------- network. Read from the host, including when a guest drives the UI.
const traffic=$('traffic'), protocols={http:'HTTP',web_socket:'WebSocket',grpc:'gRPC'};
let networkRows=[],networkCursor=0,evicted=0,paused=false,available=false;
let clearEpoch=0;
function resetTraffic(supported){
  clearEpoch++; networkCursor=0; networkRows=[]; evicted=0;available=supported;
  renderTraffic();
}
function renderTraffic(){
  const body=$('net-rows'),filter=$('net-protocol').value,errors=$('net-errors').checked;
  const rows=networkRows.filter(r=>(!filter||filter===r.protocol)&&(!errors||r.outcome!=='ok'));
  const nodes=rows.slice().reverse().map(r=>{
    const tr=document.createElement('tr');
    tr.classList.toggle('issue',r.outcome!=='ok');
    const description=[r.operation.toUpperCase(),r.label].filter(Boolean).join(' ');
    const result=[r.status,r.outcome.replaceAll('_',' ')].filter(x=>x!=null).join(' ');
    for(const text of ['#'+r.id,protocols[r.protocol],description,result,r.sent+' B',r.received+' B',r.elapsed_ms+' ms']){
      const cell=document.createElement('td');cell.textContent=text;tr.append(cell);
    }
    return tr;
  });
  body.replaceChildren(...nodes);
  $('net-info').textContent=[rows.length+' events',evicted?evicted+' evicted':'',paused?'Paused':''].filter(Boolean).join(' · ');
  $('net-empty').hidden=rows.length>0;
  $('net-empty').textContent=!available?'Network recording requires a current debug host.':networkRows.length?'No events match this filter.':'Waiting for an RNKit HTTP, gRPC or WebSocket request…';
}
async function readTraffic(){
  if(paused||!available)return;
  const epoch=clearEpoch;
  for(let batch=0;batch<2;batch++){
    const {page}=await ask('network.since',{after:networkCursor});
    if(paused||epoch!==clearEpoch)return;
    if(!page.enabled){resetTraffic(false);return;}
    const changed=page.events.length||evicted!==page.dropped;
    evicted=page.dropped;
    networkCursor=page.next??page.cursor;
    if(changed){networkRows=networkRows.concat(page.events).slice(-256);renderTraffic();}
    if(!page.next)return;
  }
}
$('network').onclick=()=>{renderTraffic();traffic.showModal();};
traffic.onkeydown=e=>e.stopPropagation();
$('net-close').onclick=()=>traffic.close();
$('net-clear').onclick=()=>{clearEpoch++;networkRows=[];renderTraffic();};
$('net-protocol').onchange=$('net-errors').onchange=renderTraffic;
$('net-pause').onclick=()=>{
  paused=!paused;clearEpoch++;
  $('net-pause').textContent=paused?'Resume':'Pause';
  $('net-pause').setAttribute('aria-pressed',String(paused));
  renderTraffic();
};
let seen='',chosen=null,fresh=false;
async function open(){const s=await ask('session.open');if(run!==s.run){resetTraffic(s.methods?.includes('network.since')??false);run=s.run;cursor=null;seen='';files.clear();}$('platform').textContent=NAMES[s.platform]||s.platform;}
async function round(){
  if(!run)await open();
  if(traffic.open)await readTraffic();
  const pressed=await listen();
  const list=await ask('window.list');
  const now=JSON.stringify(list.windows.map(w=>[w.window,w.revision,w.changes]));
  if(now!==seen||pressed.length||fresh){
    // An edit of a literal keeps the run and changes the source.
    fresh=false;files.clear();const before=image,places=new Map([...nodes.values()].map(n=>[n.id,n]));
    const next=await model(chosen);
    if(next.main){
      const picker=$('window'),tops=next.windows.filter(w=>!w.embedded);picker.hidden=tops.length<2;
      if(picker.length!==tops.length)picker.replaceChildren(...tops.map((w,i)=>new Option('Window '+(i+1),w.window)));picker.value=next.main.window;
      image=await picture(next.main.window);show({...next,image});
      for(const events of pressed){
        const e=events[0],id=e.window*SPAN+e.view,n=nodes.get(id)||places.get(id);if(!n||!shown(n)&&!n.r)continue;
        const touched=[...new Set(events.filter(x=>x.stage==='apply').map(x=>x.window*SPAN+x.view))].map(id=>rect(id)).filter(Boolean);
        record({view:id,k:n.k,name:short(label(n),40),verb:VERBS[e.input],events,us:e.duration_us,rect:n.r,touched,before,after:image,w:next.w});
      }
    }
    seen=now;
  }
}
$('window').onchange=()=>{chosen=+$('window').value;fresh=true;};
whenNotes(notes=>post('/notes',{notes}).catch(()=>{}));
whenPressed(async id=>{try{await ask('input.press',{window:Math.floor(id/SPAN),view:id%SPAN});fresh=true;}catch{fresh=true;}});
post('/about',{}).then(a=>{$('appName').textContent=a.name;document.title=a.name+' · DevTools';},()=>{});
for(let failed=0;;){
  if(document.hidden){await wait(400);continue;}
  try{await round();failed=0;state('');}
  catch(e){
    if(e.message==='STALE_RUN'){run=null;files.clear();}
    else if(!e.message.startsWith('STALE')&&++failed>2)state(TROUBLE[e.message]||'Could not read the app. Trying again.');
    if(!(e.message in TROUBLE)&&!e.message.startsWith('STALE'))console.error(e);
  }
  await wait(failed?900:350);
}
