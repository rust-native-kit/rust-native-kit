// Diagnostic run only. Explicit collection is outside all performance trials.
const {serve,chromium}=require('./serve.cjs');
const {join}=require('node:path');
const {execFileSync}=require('node:child_process');
const assert=require('node:assert/strict');

(async()=>{
    const {server,url}=await serve();
    const browser=await chromium.launch({args:['--renderer-process-limit=1']});
    try{
        const cdp=await browser.newBrowserCDPSession();
        const page=await browser.newPage({viewport:{width:400,height:680},deviceScaleFactor:2});
        const dev=await page.context().newCDPSession(page);
        await page.route('**/main.js',r=>r.fulfill({contentType:'text/javascript',body:''}));
        await page.goto(url);
        await page.addScriptTag({path:join(__dirname,'dom.js')});
        await page.evaluate(async()=>{
            const api=await import('/pkg/counter.js');
            window.memory=(await api.default()).memory;
            window.mountPhotos=api.mount_photos;
        });
        async function sample(engine,i) {
            await dev.send('HeapProfiler.collectGarbage');
            const {processInfo}=await cdp.send('SystemInfo.getProcessInfo');
            const ids=processInfo.filter(p=>p.type==='renderer').map(p=>p.id);
            const rss=execFileSync('ps',['-o','rss=','-p',ids.join(',')],{encoding:'utf8'})
                .trim().split(/\s+/).reduce((sum,n)=>sum+Number(n)/1024,0);
            const {usedSize}=await dev.send('Runtime.getHeapUsage');
            const wasm=await page.evaluate(()=>memory.buffer.byteLength/1048576);
            const {nodes,jsEventListeners}=await dev.send('Memory.getDOMCounters');
            assert.equal(await page.locator('canvas').count(),0);
            console.log(JSON.stringify({engine,i,rss,wasm,js:usedSize/1048576,nodes,jsEventListeners}));
        }
        for(const engine of ['native','rnkit']){
            await sample(engine,0);
            for(let i=1;i<=20;i++){
                await page.evaluate(async engine=>{
                    const urls=Array.from({length:16},(_,n)=>'http://127.0.0.1:18637/photo/'+n+'.png?cycles=1');
                    const app=engine==='rnkit'?mountPhotos('counter',urls):mountDOM(document.getElementById('counter'),urls);
                    const list=document.querySelector('[role=list]');
                    for(const top of [0,4200000,8399664,0]){
                        list.scrollTop=top;
                        let attempts=0;
                        do {
                            await new Promise(requestAnimationFrame);
                            if(++attempts>500)throw Error('Image timeout');
                        }while(!list.querySelector('[data-key="'+(top/84)+'"]')||list.querySelector('canvas:not([data-image=ready])'));
                    }
                    app.free();
                },engine);
                await page.waitForTimeout(100);
                await sample(engine,i);
            }
        }
    } finally {await browser.close(); server.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
