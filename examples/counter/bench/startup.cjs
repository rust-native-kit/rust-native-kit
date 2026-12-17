// Run with photos.py listening on loopback. The first four visible rows share
// two images. Row 0 deliberately waits 450 ms at the fixture server.
const {serve,chromium}=require('./serve.cjs');
const assert=require('node:assert/strict');

async function trial(context,url,profile,visit) {
    const page=await context.newPage();
    try {
        const cdp=await context.newCDPSession(page);
        await cdp.send('Network.enable');
        if(profile.mbps) {
            await cdp.send('Network.emulateNetworkConditions',{
                offline:false,latency:profile.latency,
                downloadThroughput:profile.mbps*1e6/8,uploadThroughput:1e6/8
            });
            await cdp.send('Emulation.setCPUThrottlingRate',{rate:profile.cpu});
        }
        const errors=[];
        page.on('pageerror',e=>errors.push(e.message));
        await page.addInitScript(()=>{
            window.timing={};
            const observer=new MutationObserver(()=>{
                if(!window.timing.mounted&&document.querySelector('[role=listitem] button'))
                    window.timing.mounted=performance.now();
                const rows=[0,1,2,3].map(i=>document.querySelector('[data-key="'+i+'"] canvas'));
                const ready=rows.filter(c=>c?.dataset.image==='ready').length;
                if(ready&&!window.timing.any) window.timing.any=performance.now();
                if(ready===4) {
                    window.timing.visible=performance.now();
                    observer.disconnect();
                }
            });
            observer.observe(document,{childList:true,subtree:true,attributes:true,attributeFilter:['data-image']});
        });
        await page.goto(url+'#photos',{waitUntil:'domcontentloaded'});
        if(process.env.RNKIT_HTML==='1'){
            await page.waitForFunction(()=>performance.getEntriesByName('first-contentful-paint').length);
            const result=await page.evaluate(()=>({fcp:performance.getEntriesByName('first-contentful-paint')[0].startTime}));
            assert.deepEqual(errors,[]);
            console.log(JSON.stringify({profile:profile.id,visit,...result}));
            return;
        }
        await page.waitForFunction(()=>window.timing.visible&&performance.getEntriesByName('first-contentful-paint').length);
        const result=await page.evaluate(()=>{
            const assets=performance.getEntriesByType('resource').filter(r=>/\.(js|wasm)$/.test(r.name))
                .map(r=>({file:r.name.split('/').pop(),start:r.startTime,end:r.responseEnd,bytes:r.transferSize}));
            return {...window.timing,fcp:performance.getEntriesByName('first-contentful-paint')[0].startTime,
                assets,dom:document.querySelectorAll('[role=listitem]').length};
        });
        assert.deepEqual(errors,[]);
        assert.equal(result.assets.filter(r=>r.file.endsWith('wasm')).length,1);
        assert.equal(result.assets.length,3);
        console.log(JSON.stringify({profile:profile.id,visit,...result}));
    } finally {await page.close()}
}

(async()=>{
    const {server,url,assets}=await serve();
    const browser=await chromium.launch();
    try {
        console.log(JSON.stringify({version:browser.version(),files:[...assets].map(([file,a])=>({file,raw:a.raw.length,gzip:a.body.length}))}));
        for(const profile of [{id:'local'},{id:'5Mbps',mbps:5,latency:80,cpu:4},{id:'1.5Mbps',mbps:1.5,latency:150,cpu:4}]) {
            for(let i=0;i<Number(process.argv[2]||5);i++) {
                const ctx=await browser.newContext({viewport:{width:400,height:680},deviceScaleFactor:2});
                try {
                    await trial(ctx,url,profile,'cold');
                    await trial(ctx,url,profile,'repeat');
                } finally {await ctx.close()}
            }
        }
    } finally {await browser.close();server.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
