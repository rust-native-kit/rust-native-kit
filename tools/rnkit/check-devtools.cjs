const { spawn } = require('node:child_process');
const assert = require('node:assert/strict');

// The app shows its first page with "Next page" enabled when this starts.
module.exports = async function checkPanel(cli, root, browser, page, shotDir) {
  const tools = spawn(cli, ['devtools','--target','web','--no-open'], { cwd:root });
  const exited = new Promise(r => tools.once('exit',r));
  let output = '', url, ui;
  tools.stdout.on('data', d => output += d.toString());
  tools.stderr.on('data', d => output += d.toString());
  try {
    for (let i=0;i<100 && tools.exitCode==null;i++) {
      url=output.match(/DevTools (http:\/\/127\.0\.0\.1:\d+\/#[0-9a-f]{64})/)?.[1];
      if (url) break;
      await new Promise(r => setTimeout(r,50));
    }
    assert(url,'missing private DevTools address');
    const origin = new URL(url).origin;
    const key = new URL(url).hash.slice(1);
    const post = (path, headers, body) => fetch(origin+path, {method:'POST',headers:{
      'X-Rnkit-Panel':key,'Origin':origin,'Content-Type':'application/json',...headers},body});
    for (const path of ['/rpc','/source','/notes','/about']) {
      assert.equal((await post(path,{'X-Rnkit-Panel':'none'},'{}')).status,403);
      assert.equal((await post(path,{'Origin':'http://127.0.0.1:9'},'{}')).status,403);
    }
    assert.equal((await post('/rpc',{},'a'.repeat(8193))).status,413);
    assert.equal((await fetch(origin+'/Cargo.toml')).status,404);
    assert.equal((await post('/source',{},JSON.stringify({file:'Cargo.toml'}))).status,404);
    assert.equal((await post('/source',{},JSON.stringify({file:'src/../Cargo.toml'}))).status,404);
    const badCall = await post('/rpc',{},JSON.stringify({jsonrpc:'2.0',id:1,method:'state.write'}));
    assert.equal((await badCall.json()).error.code,-32601);
    const errors=[];
    ui=await browser.newPage({viewport:{width:1280,height:800},colorScheme:'light'});
    ui.on('pageerror', e=>errors.push(String(e)));
    ui.on('console',msg=>{if(msg.type()==='error')errors.push(msg.text().slice(0,120))});
    ui.setDefaultTimeout(9000);
    const nav=await ui.goto(url);
    assert.match(nav.headers()['content-security-policy'],/frame-ancestors 'none'/);
    await ui.locator('.vrow').first().waitFor();
    assert.equal(ui.url(),origin+'/');
    const row = name => ui.locator('.vrow', {hasText:name}).first();
    await row('Next page').click();
    assert.equal(await ui.locator('#info h1').innerText(),'Next page');
    assert.match(await ui.locator('#info').innerText(),/src\/screens\/reader\.rs:\d+/);
    assert(await ui.locator('#shot').evaluate(image=>image.naturalWidth>0),'no picture of the app');
    // A press in DevTools reaches the app, and the app's answer comes back.
    const before = await page.getByText(/^\d+ \/ 12$/).innerText();
    await ui.locator('.try').click();
    await ui.locator('.step').first().waitFor();
    const after = await page.getByText(/^\d+ \/ 12$/).innerText();
    assert.equal(Number.parseInt(after),Number.parseInt(before)+1);
    await ui.locator('.step').last().click();
    assert.match(await ui.locator('#info').innerText(),/state changed/);
    await ui.click('#now');
    await ui.keyboard.press('l');
    await ui.locator('.plane').first().waitFor({state:'attached'});
    await ui.keyboard.press('v');
    await ui.fill('#note','Less space here');
    await ui.press('#note','Enter');
    await ui.locator('.pin').waitFor();
    if (shotDir) await ui.screenshot({path:shotDir+'/devtools.png'});
    const {execFileSync} = require('node:child_process');
    assert.match(execFileSync(cli,['notes'],{cwd:root,encoding:'utf8'}),/Less space here/);
    await page.getByRole('button',{name:'Previous page'}).click();
    assert.deepEqual(errors,[]);
  } finally {
    await ui?.close();
    tools.kill('SIGINT');
    await exited;
  }
  console.log('DevTools shows the live app, presses it and keeps notes');
};
