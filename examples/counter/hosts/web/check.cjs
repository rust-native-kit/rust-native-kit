// Launch an isolated browser against the release Wasm output on loopback.
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { createServer } = require("node:http");
const { once } = require("node:events");
const { join } = require("node:path");
const { chromium } = require("playwright");

const site = join(__dirname, "../../../../target/counter-web");
const files = new Map([
  ["/app.webmanifest", ["app.webmanifest", "application/manifest+json"]],
  ["/", ["index.html", "text/html"]],
  ["/rnkit-worker.js", ["rnkit-worker.js", "text/javascript"]],
  ["/main.js", ["main.js", "text/javascript"]],
  ["/pkg/counter.js", ["pkg/counter.js", "text/javascript"]],
  ["/pkg/counter_bg.wasm", ["pkg/counter_bg.wasm", "application/wasm"]],
]);

async function serve(req, res) {
  const route = files.get(req.url);
  if (!route) return res.writeHead(404).end();
  try {
    const data = await readFile(join(site, route[0]));
    res.writeHead(200, { "Content-Type": route[1] }).end(data);
  } catch {
    res.writeHead(500).end("Build the Wasm package before running the test.");
  }
}

async function layout(page) {
  const result = await page.evaluate(() => {
    const rows = [...document.querySelectorAll("#counter > div > div")];
    const rect = el => el.getBoundingClientRect();
    return rows.map(row => {
      const [minus, label, plus] = row.children;
      const box = rect(row);
      return {
        centered: Math.abs(box.x + box.width / 2 - innerWidth / 2) < 1,
        visible: box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight,
        ordered: rect(minus).right < rect(label).left && rect(label).right < rect(plus).left,
        fits: label.scrollWidth <= label.clientWidth,
      };
    });
  });
  assert.equal(result.length, 3);
  for (const row of result) {
    assert.deepEqual(row, { centered: true, visible: true, ordered: true, fits: true });
  }
}

test("Counter in Chromium", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const url = "http://127.0.0.1:" + server.address().port;

  await t.test("multiline edits keep composition, focus and selection", async () => {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#notes");
    const area = page.getByPlaceholder("오늘의 메모");
    const state = value => page.getByText(value,{exact:true}).waitFor();
    await area.fill("가\n🙂");
    await state("2줄 · 3자");
    await area.evaluate(el=>{
      el.dispatchEvent(new CompositionEvent("compositionstart",{bubbles:true}));
      el.value="가\n🙂ㅎ";
      el.dispatchEvent(new InputEvent("input",{isComposing:true,bubbles:true}));
    });
    await state("2줄 · 3자");
    await area.evaluate(el=>{
      el.value="가\n🙂한";
      el.dispatchEvent(new CompositionEvent("compositionend",{bubbles:true}));
      el.dispatchEvent(new InputEvent("input",{bubbles:true}));
    });
    await state("2줄 · 4자");
    await area.fill("오늘\n🙂");
    await area.evaluate(el=>el.setSelectionRange(0,1));
    await page.getByRole("button",{name:"예시"}).evaluate(el=>el.click());
    assert.equal(await area.inputValue(),"오늘\n안녕🙂");
    assert.deepEqual(await area.evaluate(el=>[el===document.activeElement,el.selectionStart,el.selectionEnd]),[true,0,1]);
    await page.getByRole("button",{name:"비우기"}).click();
    await state("1줄 · 0자");
    await page.close();
  });
  await t.test("native level controls accept range input, disabled state and model reset", async () => {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#levels");
    const toggle = page.getByRole("switch",{name:"효과음 사용"});
    const range = page.getByRole("slider",{name:"음량"});
    const bar = page.getByRole("progressbar",{name:"현재 음량"});
    const value = () => bar.evaluate(el => el.value);
    await page.getByText("음량 35%",{exact:true}).waitFor();
    assert.equal(await value(),35);
    await range.press("ArrowRight");
    assert.equal(await value(),36);
    await range.press("Home");
    assert.equal(await value(),5);
    await toggle.click();
    assert.equal(await range.isDisabled(),true);
    assert.equal(await value(),0);
    await page.getByRole("button",{name:"초기화"}).click();
    assert.equal(await range.inputValue(),"35");
    assert.equal(await toggle.isChecked(),true);
    assert.equal(await value(),35);
    await page.close();
  });
  await t.test("Shares", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#shares");
    const box = name => (["시작","끝"].includes(name)?page.getByText(name, {exact:true}):page.getByRole("button", {name,exact:true})).boundingBox();
    for (const dir of ["ltr","rtl"]) {
      await page.evaluate(d=>document.documentElement.dir=d,dir);
      const [start,end,a,b,c,d] = await Promise.all(["시작","끝","하나","둘","상단","하단"].map(box));
      assert.equal(end.x-start.x,dir === "ltr"?212:-212);
      assert.deepEqual([a.width,b.width,c.height,d.height],[86,172,48,96]);
    }
    await page.close();
  });
  await t.test("Dialogs", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#dialogs");
    const button = name => page.getByRole("button",{name,exact:true});
    const panel = page.getByRole("dialog",{name:"표지 선택"});
    const open=button("대화상자");
    await open.click();
    await panel.waitFor();
    assert.equal(await panel.getAttribute("data-rnkit-presentation"),"modal");
    assert.ok(await panel.evaluate(n=>n.contains(document.activeElement)));
    await button("민트").click();
    await page.getByText("표지 · 민트",{exact:true}).waitFor();
    assert.ok(await open.evaluate(n=>document.activeElement===n));
    await button("시트").click();
    const box = await panel.boundingBox();
    assert.ok(Math.abs(box.y+box.height-568)<1);
    await page.keyboard.press("Escape");
    await page.getByText("닫은 횟수 2",{exact:true}).waitFor();
    await page.getByText("표지 · 민트",{exact:true}).waitFor();
    await open.click();
    await button("취소").click();
    await page.getByText("닫은 횟수 3",{exact:true}).waitFor();
    assert.equal(await page.locator("dialog").count(),0);
    await page.close();
  });
  await t.test("Ink", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#ink");
    const errors = [];
    page.on("pageerror", e => errors.push(String(e)));
    const pad = page.getByRole("img",{name:"밤하늘 엽서"});
    await pad.waitFor();
    const rect=await pad.boundingBox();
    assert.equal(rect.width,264);assert.equal(rect.height,174);
    const color=async(x,y)=>pad.evaluate((node,[x,y])=>[...node.getContext("2d")
      .getImageData(Math.floor(x*node.width/264),Math.floor(y*node.height/174),1,1).data],[x,y]);
    assert.deepEqual(await color(200,42),[252,210,135,255]);
    const translucent = await color(132,161);
    await pad.evaluate(node => {
      const ctx=node.getContext("2d");
      node.clears=0;
      const clear=ctx.clearRect.bind(ctx);
      ctx.clearRect=(...args)=>{ node.clears++; clear(...args); };
    });
    const add=page.getByRole("button",{name:"별 추가"});
    await add.click();
    await add.click();
    assert.equal(await pad.evaluate(node => node.clears),0);
    assert.deepEqual(await color(132,161),translucent);
    await page.getByRole("button",{name:"모두 지우기"}).click();
    assert.equal(await pad.evaluate(node => node.clears),1);
    assert.deepEqual(await color(132,161),translucent);
    await page.mouse.move(rect.x+40,rect.y+80);
    await page.mouse.down();
    await page.mouse.move(rect.x+285,rect.y+80,{steps:12});
    await page.mouse.up();
    await page.getByText("1획",{exact:true}).waitFor();
    assert.deepEqual(await color(84,80),[255,246,214,255]);
    await pad.evaluate(node=>{ node.style.width="132px"; node.style.height="87px"; });
    await page.waitForFunction(()=>document.querySelector("canvas").width===132);
    assert.deepEqual(await color(84,80),[255,246,214,255]);
    await page.getByRole("button",{name:"한 획 취소"}).click();
    await page.getByText("0획",{exact:true}).waitFor();
    assert.equal((await color(84,80))[3],0);
    await pad.evaluate(node=>{
      const r=node.getBoundingClientRect();
      const emit=(type,id,x,y,buttons=1)=>node.dispatchEvent(new PointerEvent(type,{pointerId:id,pointerType:"pen",
        clientX:r.left+x/2,clientY:r.top+y/2,pressure:.9,buttons}));
      emit("pointerdown",1,20.5,60);emit("pointerdown",2,40,88);
      emit("pointercancel",1,24,65,0);
      emit("pointermove",2,204,88);
      emit("pointerup",2,204,88,0);
    });
    await page.getByText("1획",{exact:true}).waitFor();
    assert.ok((await color(100,88))[3] > 150);
    assert.equal((await color(20,60))[3],0);
    await page.getByRole("button",{name:"모두 지우기"}).click();
    assert.equal(await page.getByRole("button",{name:"한 획 취소"}).isDisabled(),true);
    assert.deepEqual(errors,[]);
    await page.close();
  });
  await t.test("Orbit", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#orbit");
    const pad = page.getByRole("img",{name:"별자리"});
    const state = text => page.getByText(text,{exact:true}).waitFor();
    await pad.waitFor();
    await pad.click();
    await state("색 변경");
    await pad.dblclick();
    await state("위치 복원");
    const rect=await pad.boundingBox();
    await page.mouse.move(rect.x+132,rect.y+85);
    await page.mouse.down();
    await state("빛 전환");
    await page.mouse.up();
    await page.mouse.down();
    await page.mouse.move(rect.x+194,rect.y+57,{steps:8});
    await page.mouse.up();
    await state("별 이동");
    await page.getByRole("button",{name:"처음으로"}).click();
    await pad.evaluate(node=>{
      const r=node.getBoundingClientRect();
      const emit=(type,id,x,y)=>node.dispatchEvent(new PointerEvent(type,{pointerId:id,pointerType:"touch",
        bubbles:true,clientX:r.left+x,clientY:r.top+y,buttons:type==="pointerup"?0:1}));
      emit("pointerdown",1,102,85);emit("pointerdown",2,162,85);
      emit("pointermove",2,102,175);
      emit("pointerup",2,102,175);emit("pointerup",1,102,85);
    });
    await state("두 손가락");
    await page.getByText(/150%.*90°/).waitFor();
    await page.getByRole("button",{name:"처음으로"}).click();
    await page.getByText(/100%.*0°/).waitFor();
    await page.close();
  });
  await t.test("Chapters", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#chapters");
    const button=name=>page.getByRole("button",{name,exact:true});
    const hit=name=>button(name).click();
    const visible=name=>button(name).waitFor();
    await visible("한 줄 쓰기");
    const start = await page.evaluate(()=>history.length);
    await hit("한 줄 쓰기");
    const input=page.getByRole("textbox");
    await input.fill("Mira");
    const draft=await input.elementHandle();
    await hit("대화");
    assert.equal(await input.count(),0);
    await hit("대화 열기");
    await hit("책갈피");
    assert.equal(await button("대화 닫기").count(),0);
    await hit("일기");
    assert.equal(await input.inputValue(),"Mira");
    assert.ok(await input.evaluate((node,was)=>node===was,draft));
    await hit("저장");
    await page.getByText("Mira",{exact:true}).waitFor();
    assert.ok(await button("한 줄 쓰기").evaluate(node=>node===document.activeElement));
    await page.keyboard.press("Escape");
    await visible("한 줄 쓰기");
    await hit("대화");
    await visible("대화 닫기");
    await page.keyboard.press("Escape");
    await visible("대화 열기");
    assert.ok(await button("대화").isDisabled());
    assert.equal(await page.evaluate(()=>history.length),start);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),320);
    await page.close();
  });
  await t.test("Tints", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#tints");
    const button=name=>page.getByRole("button",{name,exact:true});
    const save=button("기록 남기기");
    await save.waitFor();
    const original=await save.boundingBox();
    assert.equal(original.width,230);
    assert.equal(original.height,52);
    const color=()=>save.evaluate(n=>getComputedStyle(n).backgroundColor);
    assert.equal(await color(),"rgb(47, 85, 230)");
    await save.hover();
    assert.equal(await color(),"rgb(35, 67, 207)");
    await page.mouse.down();
    assert.equal(await color(),"rgb(24, 44, 133)");
    await page.mouse.up();
    await page.getByText("기록 1개",{exact:true}).waitFor();
    await button("잠그기").click();
    assert.ok(await save.isDisabled());
    assert.equal(await color(),"rgb(219, 225, 242)");
    await button("색 바꾸기").click();
    assert.equal(await color(),"rgb(219, 225, 242)");
    await button("풀기").click();
    assert.equal(await color(),"rgb(15, 119, 108)");
    await save.focus();
    assert.equal(await save.evaluate(n=>getComputedStyle(n).color),"rgb(252, 217, 139)");
    await page.keyboard.press("Space");
    await page.getByText("기록 2개",{exact:true}).waitFor();
    assert.deepEqual(await save.boundingBox(),original);
    await page.close();
  });
  await t.test("Adaptive", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#adaptive");
    const text=name=>page.getByText(name,{exact:true}).waitFor();
    const button=name=>page.getByRole("button",{name,exact:true});
    await text("세로 · 좁게");
    await text("라이트 모드");
    await button("기록 0개").click();
    const main=button("기록 1개");
    const ref=await main.elementHandle();
    const fill=()=>main.evaluate(n=>getComputedStyle(n).backgroundColor);
    assert.equal(await fill(),"rgb(47, 85, 230)");
    await page.setViewportSize({width:770,height:490});
    await text("가로 · 보통");
    await page.emulateMedia({colorScheme:"dark",reducedMotion:"reduce"});
    await text("다크 모드");
    await text("동작 줄이기 · 기본 대비");
    assert.equal(await fill(),"rgb(177, 197, 255)");
    await button("반전").click();
    await text("라이트 모드");
    await page.emulateMedia({colorScheme:"dark",contrast:"more",reducedMotion:"no-preference"});
    await text("기본 동작 · 고대비");
    assert.equal(await fill(),"rgb(47, 85, 230)");
    await button("시스템").click();
    await text("다크 모드");
    assert.equal(await fill(),"rgb(255, 255, 255)");
    await page.setViewportSize({width:1050,height:600});
    await text("가로 · 넓게");
    assert.ok(await main.evaluate((n,original)=>n===original,ref));
    await page.close();
  });
  await t.test("Regions", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#regions");
    const btn=name=>page.getByRole("button",{name,exact:true});
    const edit=await btn("편집").elementHandle();
    const morning=await btn("아침 · 공감 0").elementHandle();
    await morning.click(); await edit.click();
    const input=page.getByRole("textbox");
    await input.fill("한낮의 산책");
    const oldInput=await input.elementHandle();
    await btn("다른 장면").click();
    assert.equal(await morning.evaluate(el=>el.isConnected),false);
    assert.equal(await input.evaluate((el,old)=>el===old,oldInput),true);
    await btn("저녁 · 공감 0").click();
    await edit.click();
    await page.getByText("한낮의 산책",{exact:true}).waitFor();
    assert.equal(await input.count(),0);
    assert.equal(await edit.evaluate(el=>el.isConnected),true);
    await edit.click();
    assert.equal(await input.inputValue(),"한낮의 산책");
    assert.equal(await oldInput.evaluate(el=>el.isConnected),false);
    await btn("다른 장면").click();
    await btn("아침 · 공감 0").waitFor();
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    await page.close();
  });
  await t.test("Motion", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#motion");
    const press=label=>page.getByRole("button",{name:label,exact:true}).click();
    const card=page.getByRole("button",{name:/추억/});
    const read=()=>card.evaluate(n=>{
      const s=getComputedStyle(n), r=n.getBoundingClientRect();
      return {x:r.x+r.width/2,alpha:Number(s.opacity),scale:parseFloat(s.scale),angle:parseFloat(s.rotate),animations:n.getAnimations().length};
    });
    const finish=()=>card.evaluate(async n=>{await Promise.all(n.getAnimations().map(a=>a.finished))});
    const start=await read();
    assert.equal(start.animations,0);
    await press("이동");
    await page.waitForTimeout(160);
    const sample=await read();
    assert.ok(sample.animations>=3 && sample.x>start.x+1 && sample.x<start.x+66,JSON.stringify(sample));
    assert.ok(sample.alpha<1 && sample.alpha>0.62 && sample.angle>0 && sample.angle<9);
    await press("돌아오기");
    await finish();
    const back=await read();
    assert.ok(Math.abs(back.x-start.x)<0.5 && back.scale===1);
    await press("이동");
    await finish();
    const end=await read();
    assert.ok(Math.abs(end.x-start.x-68)<0.5 && end.alpha===0.62 && end.angle===9);
    await card.click(); await page.getByRole("button",{name:"추억 1"}).waitFor();
    await press("처음");
    assert.ok(Math.abs((await read()).x-start.x)<0.5);
    await page.emulateMedia({reducedMotion:"reduce"});
    await press("이동");
    const reduced=await read();
    assert.ok(Math.abs(reduced.x-end.x)<0.5 && reduced.animations===0);
    await page.close();
  });
  await t.test("Dock", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#dock");
    const press=label=>page.getByRole("button",{name:label,exact:true}).click();
    const mark=page.getByText("책갈피",{exact:true});
    const center=()=>mark.evaluate(el=>{const r=el.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}});
    const start=await center();
    await press("자동 이동");
    await page.waitForTimeout(80);
    assert.ok(Math.abs((await center()).x-start.x)<1);
    await page.waitForTimeout(660);
    await press("멈춤");
    const value=Number((await page.getByText(/^멈춤 ·/).innerText()).split(" · ")[1]);
    const saved=await center();
    assert.ok(Math.abs(value)<65 && Math.abs(saved.x-start.x-74-value)<1, JSON.stringify({value,saved,start}));
    await page.waitForTimeout(240);
    assert.ok(Math.abs(saved.x-(await center()).x)<0.2);
    await page.mouse.move(saved.x,saved.y);await page.mouse.down();
    await page.mouse.move(saved.x+14,saved.y,{steps:3});
    assert.ok(Math.abs((await center()).x-saved.x-14)<1);
    await page.mouse.move(start.x+134,start.y,{steps:6});await page.mouse.up();
    await page.getByText("오른쪽 고정").waitFor();
    await page.waitForTimeout(520);
    assert.ok(Math.abs((await center()).x-start.x-148)<1);
    await press("처음");
    await press("자동 이동");
    await page.waitForTimeout(70);
    await press("처음");
    await page.waitForTimeout(340);
    assert.ok(Math.abs((await center()).x-start.x)<1);
    await page.close();
  });
  await t.test("Reveal", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#reveal");
    const press=label=>page.getByRole('button',{name:label,exact:true}).click();
    const faded=label=>page.getByText(label,{exact:true}).evaluate(el=>Number(getComputedStyle(el.parentElement).opacity));
    const bar=()=>faded("오늘의 도구");
    const tools=()=>faded("연필");
    const done=n=>page.getByText("완료 "+n,{exact:true}).waitFor();
    assert.equal(await bar(),0.28);assert.equal(await tools(),0.16);
    await press('재생');await page.waitForTimeout(310);
    await press('멈춤');
    const at=await bar();
    assert.ok(at>0.36 && at<0.91,"paused at "+at);
    await page.waitForTimeout(200);
    assert.ok(Math.abs(await bar()-at)<0.01);
    assert.equal(await tools(),0.16);
    await press('계속');await done(1);
    assert.ok(await tools()>0.98);
    await press('절반');assert.ok(Math.abs(await bar()-0.892)<0.01);
    assert.equal(await tools(),0.16);
    await press('되감기');await done(2);
    await page.waitForTimeout(60);assert.equal(await bar(),0.28);
    await press('재생');await page.waitForTimeout(140);await press('취소');
    const cancelled=await bar();
    await page.waitForTimeout(1500);
    assert.ok(Math.abs(cancelled-await bar())<0.01);
    await page.getByText('취소됨',{exact:true}).waitFor();
    await page.emulateMedia({reducedMotion:'reduce'});
    await press('재생');await done(3);
    assert.equal(await bar(),1);assert.equal(await tools(),1);
    await page.close();
  });
  await t.test("Focus", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#focus");
    const title=page.locator("input"), area=page.locator("textarea");
    const press=label=>page.getByRole("button",{name:label,exact:true}).click();
    const active=el=>el.evaluate(n=>n===document.activeElement);
    await press("제목");
    assert.ok(await active(title));
    await page.keyboard.type("one");
    await press("본문");
    assert.ok(await active(area));
    assert.deepEqual(await area.evaluate(n=>[n.value,n.selectionStart,n.selectionEnd]),["오늘의 기록🙂",0,"오늘의 기록🙂".length]);
    await page.keyboard.type("two");
    assert.equal(await title.inputValue(),"one");
    assert.equal(await area.inputValue(),"two");
    await page.getByText("제목 3자 · 본문 3자").waitFor();
    await press("완료");
    assert.ok(!(await active(area)) && !(await active(title)));
    await page.close();
  });
  await t.test("Profile", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#profile");
    const label=page.getByText("시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리",{exact:true});
    const settings=page.getByRole("button",{name:"설정"});
    const name=await label.elementHandle();
    for (const dir of ["ltr","rtl"]) {
      await page.evaluate(dir=>document.documentElement.dir=dir,dir);
      const first=await label.boundingBox(), edge=await settings.boundingBox();
      assert.equal(first.width,144);
      assert.equal(edge.width,64);
      assert.ok(dir==="ltr" ? first.x+first.width<=edge.x-9 : edge.x+edge.width<=first.x-9);
      assert.ok(await label.evaluate(el=>el.scrollWidth>el.clientWidth && getComputedStyle(el).textOverflow==="ellipsis"));
      await page.getByRole("button",{name:"크게 보기"}).click();
      const next=await label.boundingBox();
      assert.ok(next.height>first.height*1.5 && next.width===first.width);
      assert.equal(await label.evaluate(el=>getComputedStyle(el).fontWeight),"700");
      assert.equal((await settings.boundingBox()).x,edge.x);
      assert.ok(await label.evaluate((el,original)=>el===original,name));
      await settings.click();
      await page.getByText(dir==="ltr"?"열기 1회":"열기 2회").waitFor();
      await page.getByRole("button",{name:"한 줄로"}).click();
      assert.equal((await label.boundingBox()).height,first.height);
    }
    await page.evaluate(()=>document.documentElement.style.fontSize="22px");
    assert.equal(await label.evaluate(el=>getComputedStyle(el).fontSize),"22px");
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    await page.close();
  });
  await t.test("Covers", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#covers");
    const card=page.getByRole("button",{name:"표지 바꾸기"}), panel=card.locator(":scope > div");
    const first=await card.boundingBox();
    assert.equal(first.width,252);assert.equal(first.height,112);
    const paint=()=>panel.evaluate(el=>{
      const css=getComputedStyle(el);
      return [css.backgroundImage,css.backgroundColor,css.borderRadius,css.boxShadow,css.paddingTop]
    });
    const start=await paint();
    assert.match(start[0],/^linear-gradient/);assert.equal(start[2],"20px");
    assert.equal(start[4],"18px");assert.match(start[3],/inset/);
    await card.click();
    await page.getByText("초록 표지",{exact:true}).waitFor();
    const flat=await paint();assert.equal(flat[0],"none");
    assert.equal(flat[1],"rgb(18, 119, 101)");
    assert.notEqual(flat[3],start[3]);
    assert.deepEqual(await card.boundingBox(),first);
    await card.press("Enter");
    await page.getByText("보라 표지",{exact:true}).waitFor();
    assert.deepEqual(await paint(),start);
    await page.close();
  });
  await t.test("Swatches", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#swatches");
    const action=name=>page.getByRole("button",{name,exact:true});
    for(const dir of ["ltr","rtl"]){
      await page.evaluate(d=>document.documentElement.dir=d,dir);
      const [a,b,c,d]=await Promise.all(["바다","숲","노을","저장"].map(x=>action(x).boundingBox()));
      const panel=await action("바다").locator("../..").boundingBox();
      const edge=r=>dir==="ltr"? r.x-panel.x : panel.x+panel.width-r.x-r.width;
      assert.deepEqual([a,b,c,d].map(edge),[22,98,174,162]);
      assert.equal(a.y+a.height,b.y+b.height);
      assert.equal(a.y+a.height,c.y+c.height);
      assert.equal(d.y-a.y-a.height,23);
      const name=dir==="ltr"?"숲":"노을";
      await action(name).click();await action("저장").click();
      await page.getByText(name+" 저장됨",{exact:true}).waitFor();
    }
    await page.close();
  });
  await t.test("Spacing", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#spacing");
    const field=page.getByRole("textbox");
    await field.fill("산책을 마치고 왔다");
    const node=await field.elementHandle();
    await node.evaluate(el=>el.setSelectionRange(2,4));
    const tight=page.getByRole("button",{name:"촘촘하게"});
    const roomy=page.getByRole("button",{name:"여유롭게"});
    for(const expanded of [false,true,false]){
      const action=expanded?roomy:tight;
      await action.evaluate(el=>el.click());
      await page.getByText(expanded?"10자 · 큰 글씨":"10자 · 기본 글씨").waitFor();
      const [a,b]=await Promise.all([tight.boundingBox(),roomy.boundingBox()]);
      assert.equal(a.width,expanded?104:124);
      assert.equal(b.x-a.x-a.width,expanded?16:0);
      assert.deepEqual(await node.evaluate(el=>[el.isConnected,el===document.activeElement,el.value,el.selectionStart,el.selectionEnd]),[true,true,"산책을 마치고 왔다",2,4]);
      assert.equal(await page.getByText("오늘의 문장").evaluate(el=>getComputedStyle(el).fontSize),expanded?"24px":"16px");
    }
    await page.close();
  });
  await t.test("Work", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#work");
    const sea=page.getByText("바다 · #A0B1CC");
    const sun=page.getByText("노을 · #D69D75");
    await sea.waitFor();
    const [worker]=page.workers();
    assert.match(worker.url(),/rnkit-worker\.js$/);
    assert.equal(await worker.evaluate(()=>typeof window),"undefined");
    await page.getByRole("button",{name:"노을"}).click();
    await sun.waitFor();
    assert.deepEqual(page.workers(),[worker]);
    await page.evaluate(()=>{
      const [sea,sun]=document.querySelectorAll("button");
      for(let i=0;i<20;i++){sea.click();sun.click()}
      sea.click();
    });
    await sea.waitFor();
    assert.deepEqual(page.workers(),[worker]);
    assert.equal(await page.evaluate(()=>document.body.scrollWidth<=innerWidth),true);
    await page.close();
  });
  await t.test("Running work is cancelled on replacement and on unmount", async () => {
    const page=await browser.newPage();
    page.setDefaultTimeout(5000);
    let slow=true;
    await page.route("**/rnkit-worker.js",async route=>{
      const response=await route.fetch();
      const source=await response.text();
      await route.fulfill({response, body:slow?source.replace("const result =","await new Promise(r=>setTimeout(r,2500)); const result ="):source});
      slow=false;
    });
    const initial=page.waitForEvent("worker");
    await page.goto(url+"/#work");
    const first=await initial;
    const closed=first.waitForEvent("close");
    await page.getByRole("button",{name:"노을"}).click();
    await closed;
    await page.getByText("노을 · #D69D75").waitFor();
    assert.equal(page.workers().length,1);
    assert.notEqual(page.workers()[0],first);
    const original=page.workers()[0];
    await original.evaluate(()=>{
      const receive=self.onmessage;
      self.onmessage=event=>{globalThis.holding=true; setTimeout(()=>receive(event),2000)};
    });
    await page.getByRole("button",{name:"바다"}).click();
    await original.evaluate(async ()=>{
      const deadline=performance.now()+1500;
      while(!globalThis.holding&&performance.now()<deadline)await new Promise(r=>setTimeout(r,16));
      if(!globalThis.holding)throw new Error("request did not reach the worker");
    });
    const gone=original.waitForEvent("close");
    await page.evaluate(()=>window.dispatchEvent(new PageTransitionEvent("pagehide")));
    await gone;
    assert.equal(page.workers().length,0);
    await page.close();
  });
  await t.test("Blocking a worker surfaces an error and keeps the UI usable", async () => {
    const page=await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.route("**/rnkit-worker.js",route=>route.abort(),{times:1});
    await page.goto(url+"/#work");
    await page.getByText(/compute unavailable/).waitFor();
    await page.getByRole("button",{name:"노을"}).click();
    await page.getByText("노을 · #D69D75").waitFor();
    await page.close();
  });
  await t.test("Reading", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#reading");
    const heading=page.getByRole("heading",{name:"읽고 싶은 책",level:1});
    await heading.waitFor();
    assert.equal(await heading.getAttribute("data-testid"),"reading-title");
    const input=page.getByRole("textbox",{name:"책 제목"});
    const action=page.getByTestId("book-action");
    assert.equal(await input.inputValue(),"여름의 책");
    const first=await action.elementHandle();
    assert.equal(await action.getAttribute("aria-description"),"읽기 목록에 추가합니다");
    const cdp=await page.context().newCDPSession(page);
    const strings=async()=> (await cdp.send("Accessibility.getFullAXTree")).nodes
      .filter(n=>!n.ignored&&n.role?.value==="StaticText")
      .map(n=>n.name?.value);
    const status=page.getByTestId("book-status");
    assert.deepEqual((await strings()).filter(t=>t.includes("목록에")),["목록에 없음"]);
    await page.getByRole("button",{name:"여름의 책 저장"}).click();
    assert.deepEqual((await strings()).filter(t=>t.includes("목록에")),["여름의 책, 목록에 저장됨"]);
    assert.equal(await status.locator('[aria-hidden="true"]').innerText(),"목록에 저장됨");
    const box=await status.boundingBox();
    await input.fill("가".repeat(120));
    assert.deepEqual(await status.boundingBox(), box);
    assert.deepEqual((await strings()).filter(t=>t.includes("목록에")),["가".repeat(120)+", 목록에 저장됨"]);
    assert.equal(await action.getAttribute("aria-description"),"읽기 목록에서 뺍니다");
    await input.fill("별이 뜬 밤");
    await page.getByRole("button",{name:"별이 뜬 밤 삭제"}).click();
    assert.equal(await action.getAttribute("aria-label"),"별이 뜬 밤 저장");
    assert.equal(await status.innerText(),"목록에 없음");
    assert.deepEqual((await strings()).filter(t=>t.includes("목록에")),["목록에 없음"]);
    assert.equal(await status.locator("span").count(),0);
    assert.equal(await action.textContent(),"저장");
    await input.fill("  ");
    assert.equal(await action.isDisabled(),true);
    assert(await first.evaluate(b=>b.isConnected));
    await page.close();
  });
  await t.test("Lookup", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#lookup");
    const title=page.getByTestId("lookup-result");
    const first=await title.elementHandle();
    const save=page.getByRole("button",{name:"목록에 담기"});
    const query=page.getByRole("textbox",{name:"계절 검색"});
    await page.getByText("봄을 기다리며",{exact:true}).waitFor();
    await page.getByRole("button",{name:"여름"}).click();
    assert.equal(await save.isEnabled(),false);
    assert.equal(await title.innerText(),"찾는 중");
    await page.getByRole("button",{name:"가을"}).click();
    await page.getByText("가을의 문장",{exact:true}).waitFor();
    await save.evaluate(b=>{ for(let i=0;i<50;i++) b.click() });
    await page.getByText("가을의 문장 · 1회",{exact:true}).waitFor();
    await page.waitForTimeout(480);
    assert.equal(await title.innerText(),"가을의 문장");
    await query.fill("가을   ");
    assert.equal(await title.innerText(),"가을의 문장");
    await query.fill("안개");
    await page.getByText("다른 계절을 입력해 보세요").waitFor();
    assert.equal(await save.isEnabled(),false);
    await query.fill("겨울");
    await page.getByText("겨울 산책",{exact:true}).waitFor();
    await save.click();
    await page.getByText("겨울 산책 · 2회",{exact:true}).waitFor();
    assert(await first.evaluate(el=>el.isConnected));
    await page.close();
  });
  await t.test("grid respects both gaps and an incomplete last row in either direction", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#grid");
    const tile = n => page.getByRole("button", {name:"기록 "+n,exact:true});
    await tile(11).click();
    await page.getByText("선택 11",{exact:true}).waitFor();
    for (const dir of ["ltr","rtl"]) {
      await page.evaluate(d=>document.documentElement.dir=d,dir);
      const a = await tile(1).boundingBox(), b = await tile(2).boundingBox();
      const i = await tile(9).boundingBox(), k = await tile(11).boundingBox();
      assert.deepEqual([a.width,a.height,Math.abs(a.x-b.x),i.y-a.y],[62,48,70,108]);
      assert.equal(a.x,i.x);
      assert.equal(k.x-a.x,dir==="ltr"?140:-140);
    }
    await page.close();
  });
  await t.test("virtual grid recycles, appends across a partial row and keeps stable actions", async () => {
    const page = await browser.newPage({ viewport: {width:320,height:568} });
    page.setDefaultTimeout(5000);
    const errors=[];
    page.on("pageerror",error=>errors.push(error.message));
    await page.goto(url + "/#gallery");
    const button = name => page.getByRole("button",{name,exact:true});
    const list = page.getByRole("list");
    await button("기록 1").waitFor();
    assert.equal(await list.evaluate(el=>el.scrollHeight),33334*68);
    assert.ok(await list.locator("button").count() < 40);
    await button("끝").click();
    await button("기록 100000").click();
    await page.getByText("선택 100000",{exact:true}).waitFor();
    await button("추가").click();
    await button("기록 100003").waitFor();
    assert.equal(await list.evaluate(el=>el.scrollHeight),33335*68);
    await button("기록 100001").click();
    await page.getByText("선택 100001",{exact:true}).waitFor();
    await button("처음").click();
    await button("기록 2").click();
    await page.getByText("선택 2",{exact:true}).waitFor();
    assert.deepEqual(errors,[]);
    await page.close();
  });
  await t.test("one custom action handles pointer cancellation, keyboard, touch scrolling and disable", async () => {
    const page = await browser.newPage({viewport:{width:320,height:560},hasTouch:true});
    page.setDefaultTimeout(4500);
    await page.goto(url + "/#press");
    const button = name => page.getByRole("button", {name, exact:true});
    const first = button("오늘의 기록");
    const status = n => page.getByText("실행 " + n + "회",{exact:true}).waitFor();
    await status(0);
    const original = await first.elementHandle();
    await first.hover();
    assert.ok(await first.evaluate(el => el.matches(".is-over")));
    await page.mouse.down();
    assert.ok(await first.evaluate(el => el.matches(".is-down")));
    await page.mouse.move(1,2);
    await page.mouse.up();
    await status(0);
    assert.ok(await first.evaluate(el => !el.matches(".is-down,.is-over")));
    await first.click({position:{x:20,y:35}});
    await status(1);
    await first.focus();
    assert.ok(await first.evaluate(el => el.matches(".has-focus")));
    await page.keyboard.press("Space");
    await status(2);
    await page.keyboard.press("Enter");
    await status(3);
    await button("잠그기").click();
    assert.ok(await first.isDisabled());
    await first.evaluate(el => el.click());
    await status(3);
    await button("잠금 해제").click();
    const client = await page.context().newCDPSession(page);
    const {x,y}=await button("함께한 순간").boundingBox();
    const touch = (type,dy) => client.send("Input.dispatchTouchEvent", {
      type, touchPoints: type === "touchEnd" ? [] : [{x:x+65,y:y+55+dy}]
    });
    await touch("touchStart",0);
    for(let i=1;i<=12;i++) await touch("touchMove",-14*i);
    await touch("touchEnd");
    await page.waitForFunction(()=>document.querySelector(".journal").scrollTop>80);
    await status(3);
    assert.equal(await page.locator(".is-down").count(),0);
    await button("작은 메모").tap();
    await status(4);
    assert.ok(await first.evaluate((el,original)=>el===original,original));
    assert.equal(await page.getByRole("button").count(),5);
    await page.close();
  });

  await t.test("native nested scrolling retains both offsets and separates pans from taps", async () => {
    const page = await browser.newPage({ viewport: {width: 320, height: 540}, hasTouch: true });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#scroll");
    const outer = page.locator('[data-rnkit-scroll="y"]');
    const strip = page.locator('[data-rnkit-scroll="x"]');
    const button = name => page.getByRole("button", { name, exact:true });
    const status = value => page.getByText(value, {exact:true}).waitFor();
    await status("처음 · 0");
    const identity = await outer.elementHandle();
    assert.deepEqual(await outer.evaluate(el => [el.classList.contains("rnkit-notes"),
      el.getAttribute("aria-label"), el.style.overscrollBehavior,
      el.style.getPropertyValue("--read-percent")]), [true,"한 주의 기록","contain","0%"]);
    assert.deepEqual(await outer.evaluate(el => [el.clientHeight,el.scrollHeight]), [188,456]);
    assert.deepEqual(await strip.evaluate(el => [el.clientWidth,el.scrollWidth,getComputedStyle(el).scrollbarWidth]), [248,472,"none"]);
    const client = await page.context().newCDPSession(page);
    const touch = (type,x,y) => client.send("Input.dispatchTouchEvent", {
      type, touchPoints: type === "touchEnd" ? [] : [{x,y}]
    });
    const drag = async (x,y,dx,dy) => {
      await touch("touchStart",x,y);
      for (let i=1; i<=10; i++) await touch("touchMove",x+dx*i/10,y+dy*i/10);
      await touch("touchEnd");
    };
    const box = await strip.boundingBox();
    await drag(box.x+200,box.y+20,-180,0);
    await page.waitForFunction(() => document.querySelector('[data-rnkit-scroll=x]').scrollLeft > 125);
    assert.equal(await outer.evaluate(el => el.scrollTop),0);
    await status("처음 · 0");
    await button("도장").tap();
    await status("처음 · 1");
    const left = await strip.evaluate(el => el.scrollLeft);
    await drag(box.x+100,box.y+140,0,-118);
    await page.waitForFunction(() => document.querySelector('[data-rnkit-scroll=y]').scrollTop > 60);
    await button("끝").click();
    await status("끝 · 1");
    const bottom = await outer.evaluate(el => el.scrollTop);
    assert.equal(bottom,268);
    const save = await button("저장").elementHandle();
    await button("저장").click();
    await status("끝 · 11");
    assert.deepEqual(await save.evaluate(el => {
      const css = getComputedStyle(el);
      return [el.isConnected, css.backgroundColor,css.color,css.borderRadius,el.classList.contains("saved")];
    }), [true,"rgb(153, 242, 221)","rgb(17, 35, 55)","24px",true]);
    await page.addStyleTag({content: ".rnkit-notes.at-end { --rnkit-background:#123456; --rnkit-radius:23px }"});
    const theme = () => outer.evaluate(el => {
      const css = getComputedStyle(el);
      return [el.dataset.edge,css.backgroundColor,css.borderRadius,el.classList.contains("at-end")];
    });
    assert.deepEqual(await theme(),["끝","rgb(18, 52, 86)","23px",true]);
    assert.equal(await outer.evaluate(el => el.style.getPropertyValue("--read-percent")), "100%");
    assert.equal(await outer.evaluate(el => el.scrollTop),bottom);
    await button("처음").click();
    await status("처음 · 11");
    assert.deepEqual(await theme(),["처음","rgb(248, 249, 253)","16px",false]);
    assert.equal(await outer.evaluate(el => el.style.getPropertyValue("--read-percent")), "0%");
    assert.equal(await strip.evaluate(el => el.scrollLeft),left);
    assert.ok(await outer.evaluate((el, first) => el === first,identity));
    await page.close();
  });

  await t.test("overlap, padding, hit order and directional placement", async () => {
    const page = await browser.newPage({ viewport: { width: 320, height: 480 } });
    page.setDefaultTimeout(5000);
    await page.goto(url + "/#layers");
    const panels = page.locator("#counter > div > div");
    const panel = panels.first();
    const track = panels.last();
    const moving = page.getByRole("button", { name: "옮기기" });
    const [base, prev, next] = ["처음으로", "이전 쪽", "다음 쪽"].map(name =>
      page.getByRole("button", { name, exact: true }));
    const label = page.locator("#counter span").first();
    await next.waitFor();
    const original = await next.elementHandle();
    for (const dir of ["ltr", "rtl"]) {
      await page.evaluate(dir => { document.documentElement.dir = dir; }, dir);
      const container = await panel.boundingBox();
      const back = await base.boundingBox();
      const before = await prev.boundingBox();
      const after = await next.boundingBox();
      assert.deepEqual([container.width, container.height], [264, 168]);
      assert.deepEqual([back.x - container.x, back.y - container.y], [12, 12]);
      assert.deepEqual([back.width, back.height], [240, 144]);
      assert.equal(after.y, back.y + 6);
      assert.equal(before.y + before.height, back.y + back.height);
      assert.equal(before.x, dir === "ltr" ? back.x : back.x + back.width - before.width);
      assert.equal(after.x, dir === "ltr" ? back.x + back.width - after.width - 12 : back.x + 12);
      const initial = await moving.elementHandle();
      const area = await track.boundingBox();
      assert.deepEqual([area.width, area.height], [264, 64]);
      for (const [x, y] of [[8.5, 6], [167.5, 10]]) {
        const box = await moving.boundingBox();
        assert.deepEqual([box.x - area.x, box.y - area.y], [x,y]);
        await page.mouse.click(box.x + 44, box.y + 24);
        assert.deepEqual(await track.boundingBox(), area);
        assert.ok(await moving.evaluate((el, old) => el === old, initial));
        assert.ok(await moving.evaluate((el, old) =>
          document.elementFromPoint(old.x + 44, old.y + 24) !== el, box));
      }
      assert.equal((await moving.boundingBox()).x, area.x + 8.5);
      // Drag without replacing the button or firing the release click.
      await page.mouse.move(area.x + 50, area.y + 28);
      await page.mouse.down();
      await page.mouse.move(area.x + 129, area.y + 31, { steps: 16 });
      const during = await moving.boundingBox();
      assert.deepEqual([during.x - area.x, during.y - area.y], [87.5, 9]);
      await page.mouse.move(area.x + 280, area.y - 20);
      await page.mouse.up();
      const released = await moving.boundingBox();
      assert.deepEqual([released.x - area.x, released.y - area.y], [172, 4]);
      assert.ok(await moving.evaluate((el, old) => el === old, initial));
      await moving.press("Space");
      assert.equal((await moving.boundingBox()).x, area.x + 8.5);
      for (const [rect, value] of [[after, 2], [before, 1], [after, 2], [back, 1]]) {
        await page.mouse.click(rect.x + rect.width / 2, rect.y + rect.height / 2);
        assert.equal(await label.textContent(), value + " / 12쪽");
        assert.equal(await prev.isDisabled(), value === 1);
        assert.deepEqual(await next.boundingBox(), after);
      }
      assert.ok(await next.evaluate((button, initial) => button === initial, original));
    }
    await page.close();
  });

  for (const scale of [1, 2]) {
    await t.test("mouse, keyboard, identity and close at " + scale + "x", async () => {
      const page = await browser.newPage({ viewport: { width: 400, height: 280 }, deviceScaleFactor: scale });
      const errors = [];
      page.on("pageerror", err => errors.push(err.message));
      page.setDefaultTimeout(5000);
      await page.goto(url);
      const config = JSON.parse(await readFile(join(site, "app.webmanifest"), "utf8"));
      assert.ok(config.name);
      assert.equal(await page.title(), config.name);
      assert.equal(await page.locator('link[rel="manifest"]').getAttribute("href"), "./app.webmanifest");
      const plus = page.getByRole("button", { name: "+", exact: true }).nth(1);
      const minus = page.getByRole("button", { name: "−", exact: true }).nth(1);
      const labels = page.locator("#counter span");
      await plus.waitFor();
      assert.equal(await page.getByRole("button").count(), 6);
      assert.deepEqual(await labels.allTextContents(), ["0", "0", "0"]);
      assert.equal(await page.evaluate(() => devicePixelRatio), scale);
      await layout(page);
      for (let n = 0; n < 4; n++) await page.keyboard.press("Tab");
      assert.ok(await plus.evaluate(el => el === document.activeElement));
      for (let n = 0; n < 9; n++) await plus.click();
      assert.deepEqual(await labels.allTextContents(), ["0", "9", "0"]);
      const before = await plus.boundingBox();
      const observe = await page.evaluateHandle(() => {
        const nodes = [...document.querySelectorAll("#counter *")];
        const label = document.querySelectorAll("#counter span")[1];
        const changes = [];
        const observer = new MutationObserver(records => changes.push(...records));
        observer.observe(document.querySelector("#counter"), { childList: true, subtree: true, characterData: true });
        return () => {
          observer.disconnect();
          return {
            same: nodes.every((el, i) => el === document.querySelectorAll("#counter *")[i]),
            changes: changes.length,
            middle: changes[0]?.target === label,
          };
        };
      });
      await page.keyboard.press("Space");
      assert.deepEqual(await labels.allTextContents(), ["0", "10", "0"]);
      assert.deepEqual(await observe.evaluate(read => read()), { same: true, changes: 1, middle: true });
      assert.deepEqual(await plus.boundingBox(), before);
      assert.ok(await plus.evaluate(el => el === document.activeElement));
      for (const [width, height] of [[240,180], [660,480]]) {
        await page.setViewportSize({width,height});
        await layout(page);
        assert.ok(await plus.evaluate(el => el === document.activeElement));
      }
      // Change device scale on the live page, preserving DOM identity and focus.
      const cdp = await page.context().newCDPSession(page);
      const nextScale = scale === 1 ? 2 : 1;
      await cdp.send("Emulation.setDeviceMetricsOverride", {
        width: 660, height: 480, deviceScaleFactor: nextScale, mobile: false,
      });
      assert.equal(await page.evaluate(() => devicePixelRatio), nextScale);
      await layout(page);
      assert.ok(await plus.evaluate(el => el === document.activeElement));
      assert.deepEqual(await labels.allTextContents(), ["0", "10", "0"]);
      await cdp.detach();
      await minus.click();
      assert.deepEqual(await labels.allTextContents(), ["0", "9", "0"]);
      await page.keyboard.press("Enter");
      assert.deepEqual(await labels.allTextContents(), ["0", "8", "0"]);

      const checks = await page.evaluate(async () => {
        const { mount } = await import("./pkg/counter.js");
        const root = document.createElement("section");
        root.id = "second";
        document.body.appendChild(root);
        let missing = false, duplicate = false;
        try { mount("missing"); } catch { missing = true; }
        try { mount("counter"); } catch { duplicate = true; }
        const first = mount(root.id);
        const stale = root.querySelectorAll("button")[3];
        stale.click();
        const prior = root.querySelectorAll("span")[1].textContent;
        const late = new Promise(resolve => setTimeout(() => {
          stale.click();
          resolve();
        }, 0));
        first.free();
        const empty = !root.hasChildNodes();
        const next = mount(root.id);
        await late;
        const after = [...root.querySelectorAll("span")].map(el => el.textContent);
        root.querySelectorAll("button")[5].click();
        const fresh = [...root.querySelectorAll("span")].map(el => el.textContent);
        next.free();
        root.remove();
        return {missing,duplicate,empty,prior,after,fresh};
      });
      assert.deepEqual(checks, {
        missing:true, duplicate:true, empty:true, prior:"1",
        after:["0","0","0"], fresh:["0","0","1"],
      });
      assert.deepEqual(await labels.allTextContents(), ["0", "8", "0"]);
      await page.reload();
      await plus.waitFor();
      assert.deepEqual(await labels.allTextContents(), ["0", "0", "0"]);
      assert.deepEqual(errors, []);
      await page.close();
    });
  }
});

// Compare logical boxes. Intrinsic line height is font-dependent, so labels
// share a center and width contract, with their height bounded by the row.
async function measure(page) {
  return page.evaluate(() => {
    const boxes = {};
    const record = (name, element) => {
      const { x, y, width, height } = element.getBoundingClientRect();
      boxes[name] = [x, y, width, height];
    };
    const root = document.querySelector("#counter > div");
    record("root", root);
    [...root.children].forEach((row, index) => {
      const id = "row" + index;
      record(id, row);
      ["minus", "label", "plus"].forEach((key, i) => record(id + "." + key, row.children[i]));
    });
    return boxes;
  });
}

function compare(reference, actual, context) {
  assert.equal(Object.keys(reference).length, 13, context);
  assert.deepEqual(Object.keys(actual).sort(), Object.keys(reference).sort(), context);
  for (const [name, box] of Object.entries(actual)) {
    const expected = reference[name];
    const delta = box.map((v, i) => Math.abs(v - expected[i]));
    if (name.endsWith(".label")) {
      const center = ([, y, , h]) => y + h / 2;
      delta[1] = Math.abs(center(box) - center(expected));
      const row = name.split(".")[0];
      for (const sample of [reference, actual]) {
        assert.ok(sample[name][3] > 0 && sample[name][3] <= sample[row][3], context + " " + name);
      }
      delta.pop();
    }
    assert.ok(delta.every(d => d <= 0.5), context + " " + name + ": " + box + " vs " + expected);
  }
}

test("logical layout, font scaling and styled native buttons", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({ deviceScaleFactor: 2 });
  page.setDefaultTimeout(5000);
  await page.goto("http://127.0.0.1:" + server.address().port);
  const styled = page.getByRole("button", { name: "+", exact: true }).nth(2);
  await styled.waitFor();
  assert.deepEqual(await styled.evaluate(el => {
    const css = getComputedStyle(el);
    return [css.backgroundColor, css.color, css.borderRadius];
  }), ["rgb(47, 85, 230)", "rgb(255, 255, 255)", "14px"]);
  await styled.focus();
  await page.keyboard.press("Space");
  assert.deepEqual(await page.locator("#counter span").allTextContents(), ["0", "0", "1"]);
  for (const [width, height] of [[400, 280], [240, 180], [660, 480]]) {
    await page.setViewportSize({ width, height });
    let baseline;
    for (const size of [16, 20, 32]) {
      await page.evaluate(font => { document.documentElement.style.fontSize = font + "px"; }, size);
      const boxes = await measure(page);
      const context = width + "x" + height + " at " + size + "px";
      // How far larger text grows a styled button depends on the font.
      const content = 176 + boxes.row2[3] - 48;
      if (content > height) {
        assert.ok(size > 16, context);
        assert.deepEqual(boxes.root, [0, 0, width, content], context);
        continue;
      }
      await layout(page);
      // The root column takes the bounds of the window.
      assert.deepEqual(boxes.root, [0, 0, width, height], context);
      assert.equal(boxes["row1.plus"][0] - boxes["row1.label"][0] - boxes["row1.label"][2], 12);
      assert.ok(await styled.evaluate(el => el === document.activeElement));
      baseline ??= boxes;
      // A minimum size lets a styled button grow around larger text. Its row
      // stays centered, and every other box stays where it was.
      const row = boxes.row2, before = baseline.row2;
      if (row[2] > before[2] || row[3] > before[3]) {
        assert.ok(size > 16, context);
        assert.ok(Math.abs(row[0] + row[2] / 2 - before[0] - before[2] / 2) <= 0.5, context);
        assert.ok(await styled.evaluate(el => el.scrollHeight <= el.clientHeight), context);
        assert.equal(boxes["row2.plus"][0] - boxes["row2.label"][0] - boxes["row2.label"][2], 12, context);
        for (const name of Object.keys(boxes)) if (name.startsWith("row2")) boxes[name] = baseline[name];
      }
      compare(baseline, boxes, context);
    }
    if (process.platform === "darwin") {
      const reference = {};
      for (const line of appkitFrames()) {
        const [w, h, name, ...frame] = line.split(" ");
        if (+w === width && +h === height) reference[name] = frame.map(Number);
      }
      compare(reference, baseline, "AppKit vs DOM " + width + "x" + height);
      t.diagnostic("Matched all 13 AppKit and DOM controls at " + width + "x" + height);
    }
  }
});

test("an element of the page itself in a screen of the kit", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 400, height: 280 } });
  const errors = [];
  page.on("pageerror", err => errors.push(err.message));
  page.setDefaultTimeout(5000);
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.getByRole("button", { name: "+", exact: true }).first().waitFor();
  await page.evaluate(async () => {
    const { mount_switches } = await import("./pkg/counter.js");
    const root = document.createElement("section");
    root.id = "switches";
    document.body.appendChild(root);
    window.switches = mount_switches(root.id);
  });
  const box = page.locator("#switches input");
  // with_native reached the span that the kit created.
  const label = page.locator("#switches span#state");
  const reset = page.locator("#switches").getByRole("button", { name: "Reset" });
  const shown = async () => [await label.textContent(), await box.isChecked()];
  assert.equal(await box.getAttribute("type"), "checkbox");
  // The role is set through a binding that web-sys leaves out.
  assert.equal(await page.locator("#switches").getByRole("switch").count(), 1);
  assert.deepEqual(await shown(), ["Off", false]);
  // The checkbox keeps the size the browser gives it and sits in the row like a kit control.
  const frames = await page.evaluate(() => {
    const rect = el => el.getBoundingClientRect();
    const [label, box] = document.querySelector("#switches > div > div").children;
    const plain = document.body.appendChild(Object.assign(document.createElement("input"), { type: "checkbox" }));
    const size = [rect(plain).width, rect(plain).height];
    plain.remove();
    const margin = parseFloat(getComputedStyle(box).marginLeft);
    return { gap: rect(box).left - margin - rect(label).right, own: [rect(box).width, rect(box).height], size };
  });
  assert.equal(frames.gap, 12);
  assert.deepEqual(frames.own, frames.size);
  // The page to state to the label, by mouse and by keyboard.
  await box.click();
  assert.deepEqual(await shown(), ["On", true]);
  await box.focus();
  await page.keyboard.press("Space");
  assert.deepEqual(await shown(), ["Off", false]);
  await page.keyboard.press("Space");
  assert.deepEqual(await shown(), ["On", true]);
  // State to the page.
  await reset.click();
  assert.deepEqual(await shown(), ["Off", false]);
  await box.click();
  assert.deepEqual(await shown(), ["On", true]);
  // The element outlives its screen here. Its listener reaches nothing.
  const late = await page.evaluate(() => {
    const box = document.querySelector("#switches input");
    window.switches.free();
    const empty = !document.querySelector("#switches").hasChildNodes();
    box.checked = false;
    box.dispatchEvent(new Event("change"));
    return empty;
  });
  assert.ok(late);
  assert.deepEqual(errors, []);
});

let nativeReport;
function appkitFrames() {
  nativeReport ??= require("node:child_process").execFileSync("cargo",
    ["run", "--locked", "--quiet", "-p", "counter", "--example", "appkit_check", "--", "--layout"],
    { cwd: join(__dirname, "../../../.."), encoding: "utf8", timeout: 120000 }).trim().split("\n");
  return nativeReport;
}

test("IME composition, edits, validation and focus in native inputs", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", err => errors.push(err.message));
  page.setDefaultTimeout(5000);
  await page.goto("http://127.0.0.1:" + server.address().port + "/#fields");
  const draft = page.getByPlaceholder("메시지");
  const code = page.getByPlaceholder("숫자만");
  const labels = page.locator("#counter span");
  await draft.focus();
  const first = await draft.boundingBox();
  const second = await code.boundingBox();
  for (const frame of [first, second]) {
    assert.equal(frame.width, 220);
    assert.equal(frame.height, 48);
  }
  assert.equal(second.x, first.x);
  assert.equal(second.y - first.y, 94);
  t.diagnostic(`DOM fields ${first.width} x ${first.height}, delta ${second.y - first.y} CSS px`);
  const ime = await page.context().newCDPSession(page);
  for (const text of ["ㅎ", "하", "한"]) {
    await ime.send("Input.imeSetComposition", { text, selectionStart: 1, selectionEnd: 1 });
    assert.equal(await draft.inputValue(), text);
    assert.equal(await labels.first().textContent(), "");
  }
  await page.evaluate(() => {
    const button = document.querySelector("#counter button");
    for (let i = 0; i < 100; i++) button.click();
  });
  assert.deepEqual(await draft.evaluate(el => [document.activeElement === el, el.value,
    el.selectionStart, el.selectionEnd]), [true, "한", 1, 1]);
  await ime.send("Input.insertText", { text: "한" });
  assert.deepEqual(await labels.allTextContents(), ["한", "", "100"]);
  // Recover if only the composing input event reached the listener.
  await draft.evaluate(el => {
    el.value = "한국";
    el.dispatchEvent(new InputEvent("input", { isComposing: true }));
  });
  assert.equal(await labels.first().textContent(), "한");
  await draft.blur();
  assert.equal(await labels.first().textContent(), "한국");
  await draft.fill("가🙂나");
  await draft.evaluate(el => el.setSelectionRange(1, 1));
  await page.keyboard.insertText("중");
  assert.deepEqual(await draft.evaluate(el => [el.value, el.selectionStart]), ["가중🙂나", 2]);
  await code.fill("123");
  await code.evaluate(el => el.setSelectionRange(1, 1));
  await page.keyboard.insertText("안🙂");
  assert.deepEqual(await code.evaluate(el => [el.value, el.selectionStart]), ["123", 1]);
  assert.deepEqual(await labels.allTextContents(), ["가중🙂나", "123", "100"]);
  await page.getByRole("button", {name: "Clear"}).click();
  assert.equal(await code.inputValue(), "");
  assert.equal(await draft.inputValue(), "");
  assert.deepEqual(errors, []);
});

test("100k rows, history insertion, delayed height and IME", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({viewport:{width:400,height:480}});
  page.setDefaultTimeout(5000);
  const errors=[];
  page.on("pageerror",err=>errors.push(err.message));
  await page.goto("http://127.0.0.1:"+server.address().port+"/#history");
  const list = page.getByRole("list");
  const items = page.getByRole("listitem");
  await list.waitFor();
  const press = name => page.getByRole("button",{name,exact:true}).evaluate(b=>b.click());
  const anchor = () => list.evaluate(el => {
    const y=el.getBoundingClientRect().top;
    const row=[...el.querySelectorAll("[data-key]")].find(r=>r.getBoundingClientRect().bottom>y);
    return [row.dataset.key,row.getBoundingClientRect().top-y];
  });
  assert.equal(await list.evaluate(el=>el.scrollHeight),4_800_000);
  assert.ok(await items.count()<=10);
  await page.evaluate(()=>{ window.row=document.querySelector('[data-key="1000002"]') });
  await press("Edit");
  assert.equal(await page.evaluate(()=>window.row.textContent),"1000002 · 수정된 메시지");
  await list.evaluate(el=>{el.scrollTop=48*50000+19});
  await page.locator('[data-key="1050000"]').waitFor();
  assert.deepEqual(await anchor(),["1050000",-19]);
  const draft=page.getByPlaceholder("메시지");
  await draft.focus();
  const ime = await page.context().newCDPSession(page);
  for(const text of ["ㅎ","하","한"]) await ime.send("Input.imeSetComposition",{text,selectionStart:1,selectionEnd:1});
  await press("Older");
  assert.deepEqual(await anchor(),["1050000",-19]);
  await press("Grow");
  await press("New");
  assert.deepEqual(await anchor(),["1050000",-19]);
  assert.deepEqual(await draft.evaluate(el=>[el===document.activeElement,el.value,el.selectionStart]),[true,"한",1]);
  assert.equal(await page.locator("#counter span").textContent(),"");
  await ime.send("Input.insertText",{text:"한"});
  assert.equal(await page.locator("#counter span").textContent(),"한");
  t.diagnostic("100000 initial rows, "+await items.count()+" DOM cells in the middle, anchor 1050000 at -19px");
  await press("End");
  await press("New");
  assert.equal(await list.evaluate(el=>el.scrollHeight-el.clientHeight-el.scrollTop),0);
  assert.equal(await items.last().getAttribute("data-key"),"1100001");
  // A recycled element must expose the same key and text when scrolling back.
  await list.evaluate(el=>{el.scrollTop=0});
  await page.locator('[data-key="999900"]').waitFor();
  assert.deepEqual(await anchor(),["999900",0]);
  const detached = await page.evaluate(async () => {
    const {mount_history}=await import("/pkg/counter.js");
    const root = document.createElement("div");
    root.id="history-test";
    document.body.appendChild(root);
    for (let i=0;i<10;i++) {
      const host=mount_history(root.id);
      const viewport=root.querySelector("[role=list]");
      host.free();
      viewport.dispatchEvent(new Event("scroll"));
      if (root.childElementCount!==0) return false;
    }
    root.remove();
    return true;
  });
  assert.ok(detached);
  assert.deepEqual(errors,[]);
});

test("interactive rows recycle event handlers and share screen state", async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({viewport:{width:400,height:600}});
  page.setDefaultTimeout(5000);
  const errors=[];
  page.on("pageerror",err=>errors.push(err.message));
  await page.goto("http://127.0.0.1:"+server.address().port+"/#cards");
  const list=page.getByRole("list");
  const row=id=>page.locator('[data-key="'+id+'"]');
  const press=name=>page.getByRole("button",{name,exact:true}).click();
  await list.waitFor();
  assert.equal(await list.evaluate(el=>el.scrollHeight),7_600_000);
  const first = await row(1000000).locator("button").elementHandle();
  await first.click();
  await row(1000001).locator("button").click();
  assert.equal(await first.innerText(),"Pick");
  await page.getByText("Selected 1000001").waitFor();
  await press("Edit");
  assert.equal(await first.evaluate(b=>b.isConnected),true);
  await row(1000001).getByText("수정된 메시지").waitFor();
  await press("End");
  await row(1099999).getByRole("button",{name:"Pick",exact:true}).waitFor();
  assert.equal(await first.evaluate(b=>{b.click(); return b.isConnected}),false);
  await page.getByText("Selected 1000001").waitFor();
  await press("Back");
  await press("Older");
  assert.equal(await list.evaluate(el=>el.scrollTop),7600);
  assert.equal(await row(1000001).locator("button").innerText(),"Picked");
  await press("Clear");
  assert.equal(await row(1000001).locator("button").innerText(),"Pick");
  const max=await page.evaluate(async()=>{
    const el=document.querySelector("[role=list]");
    let max=0;
    for(let i=0;i<100;i++) {
      el.scrollTop=i*75123;
      el.dispatchEvent(new Event("scroll"));
      max=Math.max(max,el.querySelectorAll("[role=listitem]").length);
    }
    const {mount_cards}=await import("/pkg/counter.js");
    const root=document.createElement("div");
    root.id="cards-check"; document.body.appendChild(root);
    for(let i=0;i<10;i++){
      const host=mount_cards(root.id);
      const old=root.querySelector("button");
      host.free();
      old.click();
      if(root.childElementCount!==0) throw Error("retained rows");
    }
    root.remove();
    return max;
  });
  assert.ok(max<=10 && max>=4);
  t.diagnostic("100 jumps across 100100 cards, maximum "+max+" DOM cells");
  assert.deepEqual(errors,[]);
});

test("100k photos share fetch and decode, cancel late results, and reuse thumbnails", async t => {
  const counts = new Map();
  const assets = [];
  const server = createServer((req,res) => {
    const match = req.url.match(/^\/photo\/(\d+)$/);
    if (!match) return serve(req,res);
    const index=Number(match[1]);
    counts.set(index,(counts.get(index) ?? 0)+1);
    // 0 is still needed by the second row after Swap. 8 is abandoned by a jump.
    setTimeout(() => {
      if (!res.destroyed) res.writeHead(200, {
        "Content-Type":"image/png", "Cache-Control":"public, max-age=600",
      }).end(assets[index%16]);
    }, index===0 || index===8 ? 380 : 15);
  });
  server.listen(0,"127.0.0.1");
  await once(server,"listening");
  t.after(()=>server.close());
  const browser = await chromium.launch();
  t.after(()=>browser.close());
  const page = await browser.newPage({ viewport:{width:400,height:600}, deviceScaleFactor:2 });
  const errors=[];
  page.on("pageerror",err=>errors.push(err.message));
  page.setDefaultTimeout(6000);
  await page.goto("http://127.0.0.1:"+server.address().port+"/");
  await page.locator("#counter button").first().waitFor();
  const png=await page.evaluate(()=>{
    const canvas=document.createElement("canvas");
    canvas.width=768;canvas.height=512;
    const ctx=canvas.getContext("2d");
    return Array.from({length:16},(_,id)=>{
      ctx.fillStyle="rgb("+(20+id*11)+",75,150)";
      ctx.fillRect(0,0,768,512);
      return canvas.toDataURL().split(",")[1];
    });
  });
  assets.push(...png.map(s=>Buffer.from(s,"base64")));
  await page.evaluate(async()=>{
    const {mount_photos}=await import("/pkg/counter.js");
    const root=document.createElement("div");
    root.id="images";
    document.body.replaceChildren(root);
    window.aborts=0;
    const fetch=window.fetch.bind(window);
    window.fetch=(input,init)=>{
      init?.signal?.addEventListener("abort",()=>window.aborts++);
      return fetch(input,init);
    };
    window.decodes=0;
    const decode=window.createImageBitmap.bind(window);
    window.createImageBitmap=(...args)=>{window.decodes++;return decode(...args)};
    const urls=Array.from({length:16},(_,n)=>location.origin+"/photo/"+n);
    window.photos=mount_photos(root.id,urls);
    window.initial=document.querySelector("canvas");
    window.originalHeight=initial.getBoundingClientRect().height;
    window.press=name=>[...root.querySelectorAll("button")].find(el=>el.textContent===name).click();
    window.red=id=>document.querySelector('[data-key="'+id+'"] canvas').getContext('2d').getImageData(30,30,1,1).data[0];
    press("Swap");
  });
  const loaded=()=>page.waitForFunction(()=>[...document.querySelectorAll("canvas")].every(c=>c.dataset.image==="ready"));
  await loaded();
  assert.equal(counts.get(0),1);
  assert.equal(await page.evaluate(()=>window.decodes),counts.size);
  assert.deepEqual(await page.evaluate(()=>[red(0),red(1),initial===document.querySelector("canvas"),
    initial.width,initial.height,originalHeight,initial.getBoundingClientRect().height]),[53,20,true,168,128,64,64]);
  const before = await page.evaluate(()=>window.decodes);
  await page.evaluate(()=>press("Swap"));
  assert.equal(await page.evaluate(()=>red(0)),20);
  assert.equal(await page.evaluate(()=>window.decodes),before);
  const pending=page.waitForRequest(r=>r.url().endsWith("/photo/8"));
  await page.evaluate(()=>press("Mid"));
  await pending;
  await page.evaluate(()=>press("End"));
  await loaded();
  assert.ok(await page.evaluate(()=>window.aborts)>0);
  assert.equal(await page.evaluate(()=>red(99999)),185);
  await page.evaluate(()=>press("Back"));
  await loaded();
  assert.equal(await page.evaluate(()=>red(0)),20);
  const jump=async()=>{
    const list=document.querySelector("[role=list]");
    const samples=[];
    let max=0;
    for(let n=0;n<100;n++){
      await new Promise(requestAnimationFrame);
      const start=performance.now();
      list.scrollTop=n*83171;
      list.dispatchEvent(new Event("scroll"));
      samples.push(performance.now()-start);
      max=Math.max(max,list.querySelectorAll("canvas").length);
    }
    samples.sort((a,b)=>a-b);
    return {max,p50:samples[49].toFixed(2),p95:samples[94].toFixed(2),aborts:window.aborts};
  };
  const metrics=await page.evaluate(jump);
  await loaded();
  assert.ok(metrics.max>=4 && metrics.max<=10);
  assert.ok(await page.evaluate(()=>[...document.querySelectorAll("[data-key]")].every(
    el=>red(el.dataset.key)===20+(Math.floor(Number(el.dataset.key)/2)%16)*11)));
  t.diagnostic("16 URLs, 100 jumps at 2x, synchronous handler (ms), "+JSON.stringify(metrics));
  await page.evaluate(async()=>{
    photos.free();
    window.aborts=0;
    const {mount_photos}=await import("/pkg/counter.js");
    const urls=Array.from({length:50000},(_,n)=>location.origin+"/photo/"+(n+16));
    window.photos=mount_photos("images",urls);
  });
  const cold=await page.evaluate(jump);
  await loaded();
  assert.ok(cold.max<=10 && cold.aborts>0);
  assert.ok(await page.evaluate(()=>[...document.querySelectorAll("[data-key]")].every(
    el=>red(el.dataset.key)===20+(Math.floor(Number(el.dataset.key)/2)%16)*11)));
  t.diagnostic("50000 URLs, 100 jumps at 2x, synchronous handler (ms), "+JSON.stringify(cold));
  await page.evaluate(()=>window.photos.free());
  assert.equal(await page.locator("canvas").count(),0);
  assert.deepEqual(errors,[]);
});

test("inbox keeps an IME draft, its anchor and the latest image through paging and navigation", async t => {
  const server = createServer(serve);
  server.listen(0,"127.0.0.1");
  await once(server,"listening");
  t.after(()=>server.close());
  const browser = await chromium.launch();
  t.after(()=>browser.close());
  const page = await browser.newPage({viewport:{width:320,height:496}});
  page.setDefaultTimeout(5500);
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  let release;
  const slow=new Promise(resolve=>{release=resolve});
  t.after(()=>release());
  const encoded=await page.evaluate(()=>{
    const tile=document.createElement("canvas");
    tile.width=80;tile.height=72;
    const ctx=tile.getContext("2d");
    return [19,103,217].map(value=>{
      ctx.fillStyle="rgb("+value+",113,155)";
      ctx.fillRect(0,0,80,72);
      return tile.toDataURL().split(",")[1];
    });
  });
  let waiting=false;
  await page.route("http://127.0.0.1:18637/photo/*",async route=>{
    const path=new URL(route.request().url()).pathname;
    if(path==="/photo/0.png"){waiting=true;await slow;}
    const index=path==="/photo/0.png"?0:path==="/photo/3.png"?2:1;
    await route.fulfill({status:200,body:Buffer.from(encoded[index],"base64"),
      headers:{"Access-Control-Allow-Origin":"*","Content-Type":"image/png","Cache-Control":"max-age=180"}})
      .catch(e=>{if(!page.isClosed()&&!e.message.includes("closed"))throw e;});
  });
  await page.goto("http://127.0.0.1:"+server.address().port+"/#inbox");
  const draft=page.getByTestId("inbox-draft");
  const rows=page.getByRole("list");
  const count=page.getByTestId("inbox-count");
  const btn=name=>page.getByRole("button",{name,exact:true});
  const anchor=()=>rows.evaluate(el=>{
    const top=el.getBoundingClientRect().top;
    const item=[...el.querySelectorAll("[data-key]")].find(n=>n.getBoundingClientRect().bottom>top);
    return [item.dataset.key,item.getBoundingClientRect().top-top];
  });
  await draft.waitFor();
  await page.locator('[data-key="1000001"] canvas[data-image="ready"]').waitFor();
  assert.ok(waiting);
  assert.equal(await count.textContent(),"100,000개");
  assert.equal(await rows.evaluate(el=>el.scrollHeight),7200000);
  await rows.evaluate(el=>el.scrollTop=19);
  assert.deepEqual(await anchor(),["1000000",-19]);
  await draft.evaluate(el=>window.initialDraft=el);
  await btn("이전 대화").click();
  await draft.focus();
  const ime=await page.context().newCDPSession(page);
  for(const text of ["ㅎ","하","한"])await ime.send("Input.imeSetComposition",{text,selectionStart:1,selectionEnd:1});
  await page.getByText("100,100개",{exact:true}).waitFor();
  await page.locator('[data-key="1000000"] canvas[data-image="ready"]').waitFor();
  const red=()=>page.locator('[data-key="1000000"] canvas').evaluate(c=>c.getContext("2d").getImageData(14,14,1,1).data[0]);
  assert.equal(await red(),217);
  release();
  await page.waitForFunction(()=>[...document.querySelectorAll("[data-key] canvas")].every(c=>c.dataset.image==="ready"));
  assert.equal(await red(),217);
  assert.deepEqual(await anchor(),["1000000",-19]);
  assert.deepEqual(await draft.evaluate(el=>[el===window.initialDraft,el===document.activeElement,el.value,el.selectionStart,el.selectionEnd]),[true,true,"한",1,1]);
  assert.ok(await btn("전송").isDisabled());
  await ime.send("Input.insertText",{text:"한"});
  await draft.press("End");
  await page.keyboard.insertText("강에서 만나요 🌿");
  const line="한강에서 만나요 🌿";
  assert.equal(await draft.inputValue(),line);
  await page.getByTestId("message-1000001").click();
  await btn("돌아가기").click();
  assert.equal(await draft.inputValue(),line);
  assert.deepEqual(await anchor(),["1000000",-19]);
  await page.getByTestId("message-1000001").click();
  await btn("보관하기").click();
  await btn("보관함").click();
  assert.equal(await page.getByTestId("archive-line").textContent(),"저녁 구름이 예쁘다");
  await btn("대화").click();
  assert.deepEqual(await anchor(),["1000000",-19]);
  assert.equal(await draft.inputValue(),line);
  assert.equal(await draft.evaluate(el=>el===window.initialDraft),true);
  // Count writes on this viewport only. Both a jump from history and a
  // send at the end must land on the final offset in one native change.
  await rows.evaluate(list=>{
    const scroll=Object.getOwnPropertyDescriptor(Element.prototype,"scrollTop");
    const descriptor={
      ...scroll,
      set(value) {
        if (this===list) window.sentOffsets.push(value);
        scroll.set.call(this,value);
      }
    };
    window.sentOffsets=[];
    Object.defineProperty(Element.prototype,"scrollTop",descriptor);
    window.restoreScroll=()=>Object.defineProperty(Element.prototype,"scrollTop",scroll);
  });
  await btn("전송").click();
  await page.getByText("100,101개",{exact:true}).waitFor();
  await page.getByTestId("message-1100000").waitFor();
  assert.equal(await draft.inputValue(),"");
  assert.ok(await btn("전송").isDisabled());
  assert.equal(await rows.evaluate(el=>el.scrollHeight-el.scrollTop-el.clientHeight),0);
  assert.ok(await rows.getByRole("listitem").count()<=10);
  const sent=()=>rows.evaluate(el=>[window.sentOffsets.splice(0),el.scrollHeight-el.clientHeight]);
  const [jump,end]=await sent();
  assert.deepEqual(jump,[end]);
  await draft.fill("두 번째");
  await draft.press("Enter");
  await page.getByText("100,102개",{exact:true}).waitFor();
  await page.getByTestId("message-1100001").waitFor();
  const [advance,bottom]=await sent();
  assert.deepEqual(advance,[bottom]);
  assert.equal(bottom,end+72);
  await page.evaluate(()=>window.restoreScroll());
  for(const [width,height,colorScheme] of [[320,480,"light"],[820,1140,"dark"],[1152,730,"light"]]){
    await page.setViewportSize({width,height});
    await page.emulateMedia({colorScheme,reducedMotion:"reduce"});
    const box=await draft.boundingBox();
    assert.ok(box.x>=0 && box.y+box.height<=height);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
    assert.equal(await rows.evaluate(el=>el.scrollHeight-el.scrollTop-el.clientHeight),0);
  }
  assert.deepEqual(errors,[]);
});
