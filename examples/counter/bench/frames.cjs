// Renderer metrics require a Unix host with ps. One page per fresh browser.
const {serve,chromium}=require('./serve.cjs');
const {execFileSync}=require('node:child_process');
const {join}=require('node:path');
const assert=require('node:assert/strict');

async function measure(url,engine) {
    const browser=await chromium.launch({args:['--renderer-process-limit=1']});
    try {
        const cdp=await browser.newBrowserCDPSession();
        const page=await browser.newPage({viewport:{width:400,height:680},deviceScaleFactor:2});
        const errors=[];
        page.on('pageerror',e=>errors.push(e.message));
        await page.route('**/main.js',r=>r.fulfill({contentType:'text/javascript',body:''}));
        await page.goto(url);
        await page.addScriptTag({path:join(__dirname,'dom.js')});
        await page.evaluate(async()=>{
            const api=await import('/pkg/counter.js');
            await api.default();
            window.mountPhotos=api.mount_photos;
        });
        const proc=async()=>{
            const {processInfo}=await cdp.send('SystemInfo.getProcessInfo');
            const rows=processInfo.filter(p=>p.type==='renderer');
            assert.ok(rows.length>0);
            return rows;
        };
        const renderers=await proc();
        const ids=renderers.map(p=>p.id).sort();
        const rss=()=>execFileSync('ps',['-o','rss=','-p',ids.join(',')],{encoding:'utf8'})
            .trim().split(/\s+/).reduce((sum,n)=>sum+Number(n)/1024,0);
        let peak=0,timer;
        await page.exposeFunction('sample',async start=>{
            clearInterval(timer);
            const memory=rss();
            const rows=await proc();
            assert.deepEqual(rows.map(p=>p.id).sort(),ids);
            if(start) {
                peak=memory;
                timer=setInterval(()=>{peak=Math.max(peak,rss())},160);
            }
            return {memory,peak:Math.max(peak,memory),cpu:1000*rows.reduce((n,p)=>n+p.cpuTime,0)};
        });
        try {
            const data=await page.evaluate(async engine=>{
                const frame=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve(performance.now())));
                const el=document.getElementById('counter');
                const wait=ms=>new Promise(r=>setTimeout(r,ms));
                const id=crypto.randomUUID();
                const urls=Array.from({length:16},(_,n)=>'http://127.0.0.1:18637/photo/'+n+'.png?'+engine+'='+id);
                const startMiB=(await sample()).memory;
                const t=performance.now();
                let app=engine==='rnkit'?mountPhotos('counter',urls):mountDOM(el,urls);
                let list=el.querySelector('[role=list]');
                const mountMs=performance.now()-t;
                const ready=async first=>{
                    for(let n=0;n<360;n++){
                        await frame();
                        if([0,1,2,3].every(i=>list.querySelector('[data-key="'+(first+i)+'"] canvas[data-image="ready"]')))return;
                    }
                    throw Error('Images not ready at '+first);
                };
                if(list.scrollHeight!==8400000||list.clientHeight!==336) throw Error('Incorrect viewport');
                await ready(0);
                const firstMs=performance.now()-t;
                const readyMiB=(await sample()).memory;
                async function sweep(back){
                    const frames=[];
                    const a=await sample(true);
                    let prev=await frame();
                    for(let i=1;i<=96;i++){
                        list.scrollTop=(back?96-i:i)*28;
                        const time=await frame();
                        frames.push(time-prev);
                        prev=time;
                    }
                    const b=await sample(false);
                    if(list.scrollTop!==(back?0:2688))throw Error('Incorrect offset');
                    await ready(back?0:32);
                    return {frames,cpuMs:b.cpu-a.cpu,peakMiB:b.peak};
                }
                const down=await sweep(false);
                await wait(250);
                const up=await sweep(true);
                const end=performance.now();
                app.free();app=null;list=null;
                const closeMs=performance.now()-end;
                if(el.querySelector('canvas'))throw Error('Image left behind');
                await wait(500);
                return {engine,startMiB,mountMs,firstMs,readyMiB,down,up,closeMs,afterMiB:(await sample()).memory};
            },engine);
            assert.deepEqual(errors,[]);
            console.log(JSON.stringify(data));
        } finally {clearInterval(timer)}
    } finally {await browser.close()}
}
(async()=>{
    const {server,url}=await serve();
    try {
        for(let i=0;i<Number(process.argv[2]||4);i++)
            for(const e of i%2?['rnkit','native']:['native','rnkit'])await measure(url,e);
    } finally {server.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
