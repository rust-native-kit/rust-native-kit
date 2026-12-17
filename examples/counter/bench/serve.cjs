// Serve only the release files. Compress once so request timing excludes compression.
const {createServer} = require('node:http');
const {once} = require('node:events');
const fs = require('node:fs');
const {join} = require('node:path');
const {gzipSync} = require('node:zlib');
const {chromium} = require('playwright');

async function serve() {
    const assets = new Map();
    for (const [url,mime] of Object.entries({
        '/':'text/html; charset=utf-8','/main.js':'text/javascript',
        '/pkg/counter.js':'text/javascript','/pkg/counter_bg.wasm':'application/wasm',
    })) {
        let raw = fs.readFileSync(join(__dirname,'../../../target/counter-web',url==='/'?'index.html':url));
        if (url==='/' && process.env.RNKIT_PRELOAD==='1') {
            raw = Buffer.from(raw.toString().replace('</head>',
                '<link rel="modulepreload" href="./pkg/counter.js">'+
                '<link rel="preload" href="./pkg/counter_bg.wasm" as="fetch" crossorigin></head>'));
        }
        if (process.env.RNKIT_HTML==='1') {
            if (url==='/') {
                const row=i=>'<div style="display:flex;align-items:center;justify-content:center;gap:10px;height:84px">'+
                    '<img width="84" height="64" style="object-fit:cover" alt="" src="http://127.0.0.1:18637/photo/'+Math.floor(i/2)+'.png">'+
                    '<div style="width:108px;text-align:center">Photo '+i+'<br>Album</div>'+
                    '<button style="border:0;font:inherit;background:#2f55e6;color:white;border-radius:14px;width:64px;height:48px">Pick</button></div>';
                raw=Buffer.from(raw.toString().replace('<script type="module" src="./main.js"></script>','')
                    .replace('</main>','<div style="width:300px">'+[0,1,2,3].map(row).join('')+
                    '<div style="text-align:center;margin-top:10px">Swap　Mid　End　Back<br>100,000 photos</div></div></main>'));
            } else continue;
        }
        assets.set(url,{mime,raw,body:gzipSync(raw,{level:9})});
    }
    const server = createServer((req,res)=>{
        const path = new URL(req.url,'http://127.0.0.1').pathname;
        const asset = assets.get(path);
        if (!asset) return res.writeHead(404).end();
        const html = path==='/';
        res.writeHead(200,{'Content-Type':asset.mime,'Content-Encoding':'gzip',
            'Content-Length':asset.body.length,
            'Cache-Control':html?'no-store':'public, max-age=3600'}).end(asset.body);
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    return {server, url:'http://127.0.0.1:'+server.address().port+'/', assets};
}
module.exports={serve,chromium};
