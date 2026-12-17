// Plain DOM reference. Retain and rebind the same controls as rows move.
function mountDOM(root, urls) {
    const cache=new Map(), slots=[];
    const scale=devicePixelRatio, width=Math.round(84*scale), height=Math.round(64*scale);
    const get=url=>{
        if(!cache.has(url))cache.set(url,fetch(url,{credentials:'omit'}).then(r=>r.blob())
            .then(blob=>createImageBitmap(blob)).then(bitmap=>{
                const thumb=document.createElement('canvas');
                thumb.width=width;thumb.height=height;
                const k=Math.max(width/bitmap.width,height/bitmap.height);
                const w=bitmap.width*k,h=bitmap.height*k;
                thumb.getContext('2d').drawImage(bitmap,(width-w)/2,(height-h)/2,w,h);
                bitmap.close();
                return thumb;
            }));
        return cache.get(url);
    };
    let selected=-1, swapped=false;
    const outer=document.createElement('div');
    outer.style='display:flex;flex-direction:column;align-items:center;gap:10px';
    const list=document.createElement('div'), body=document.createElement('div');
    list.style='width:300px;height:336px;overflow:auto;overflow-anchor:none';
    list.setAttribute('role','list');
    list.tabIndex=0;
    body.style='position:relative;height:8400000px';
    list.append(body);
    const toolbar=document.createElement('div'), status=document.createElement('span');
    toolbar.style='display:flex;gap:8px';
    status.textContent='100,000 photos';
    function bind(slot,id){
        slot.style.top=(id*84)+'px';
        slot.dataset.key=id;
        slot.querySelector('span').textContent='Photo '+id;
        slot.querySelector('small').textContent=id===selected?'Selected':'Album';
        const dst=slot.querySelector('canvas');
        dst.setAttribute('aria-label','Photo '+id);
        const url=urls[swapped&&id===0?3:Math.floor(id/2)%16];
        if(dst.srcKey===url)return;
        dst.srcKey=url;dst.width=width;dst.height=height;dst.dataset.image='loading';
        get(url).then(image=>{
            if(dst.srcKey===url&&dst.isConnected){
                dst.getContext('2d').drawImage(image,0,0);dst.dataset.image='ready';
            }
        });
    }
    function create(){
        const slot=document.createElement('div');
        slot.setAttribute('role','listitem');
        slot.style='display:flex;position:absolute;inset-inline:0;height:84px;gap:10px;align-items:center;justify-content:center';
        slot.innerHTML='<canvas role="img" style="width:84px;height:64px"></canvas><div style="min-width:108px;display:grid;text-align:center;gap:4px"><span></span><small style="font:inherit"></small></div><button style="border:0;font:inherit;background:#2f55e6;color:white;border-radius:14px;min-width:64px;min-height:48px">Pick</button>';
        slot.querySelector('button').onclick=()=>{
            selected=Number(slot.dataset.key);
            status.textContent='Selected '+selected;
            show();
        };
        body.append(slot);
        return slot;
    }
    function show(){
        const first=Math.max(0,Math.floor(list.scrollTop/84)-2);
        const end=Math.min(100000,Math.floor((list.scrollTop+336)/84)+3);
        const spare=slots.filter(s=>+s.dataset.key<first||+s.dataset.key>=end);
        const active=new Map(slots.map(s=>[Number(s.dataset.key),s]));
        slots.length=0;
        for(let i=first;i<end;i++){
            const slot=active.get(i)||spare.pop()||create();
            if(+slot.dataset.key!==i||i===0||slot.querySelector('small').textContent!==(i===selected?'Selected':'Album'))bind(slot,i);
            slots.push(slot);
        }
        spare.forEach(s=>s.remove());
    }
    for(const [label,fn] of Object.entries({
        Swap:()=>{swapped=!swapped;show()},Mid:()=>list.scrollTop=4200000,
        End:()=>list.scrollTop=8400000,Back:()=>list.scrollTop=0
    })){
        const b=document.createElement('button');
        b.style='font:inherit;min-width:48px;min-height:48px';
        b.textContent=label;b.onclick=fn;toolbar.append(b);
    }
    outer.append(list,toolbar,status);
    root.replaceChildren(outer);
    list.onscroll=show;
    show();
    return {free(){outer.remove();cache.clear();slots.length=0}};
}
