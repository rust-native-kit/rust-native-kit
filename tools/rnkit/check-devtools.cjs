const { spawn } = require('node:child_process');
const assert = require('node:assert/strict');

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
    const post = (headers, body) => fetch(origin+'/rpc', {method:'POST',headers:{
      'X-Rnkit-Panel':key,'Origin':origin,'Content-Type':'application/json',...headers},body});
    assert.equal((await post({'X-Rnkit-Panel':'none'},'{}')).status,403);
    assert.equal((await post({'Origin':'http://127.0.0.1:9'},'{}')).status,403);
    assert.equal((await post({},'a'.repeat(8193))).status,413);
    assert.equal((await fetch(origin+'/Cargo.toml')).status,404);
    const badCall = await post({},JSON.stringify({jsonrpc:'2.0',id:1,method:'state.write'}));
    assert.equal((await badCall.json()).error.code,-32601);
    const errors=[];
    ui=await browser.newPage({viewport:{width:1024,height:675},colorScheme:'light'});
    ui.on('pageerror', e=>errors.push(String(e)));
    ui.on('console',msg=>{if(msg.type()==='error')errors.push(msg.text().slice(0,120))});
    ui.setDefaultTimeout(7000);
    const ready = async () => ui.waitForFunction(() => !document.querySelector('#refresh').disabled &&
        document.querySelector('#platform').classList.contains('ready'));
    const screenshot = async name => {
      if (shotDir) await ui.screenshot({path:shotDir+'/panel-'+name+'.png',fullPage:true});
      assert(await ui.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'page overflow '+name);
    };
    const nav=await ui.goto(url);
    assert.match(nav.headers()['content-security-policy'],/frame-ancestors 'none'/);
    await ready();
    assert.equal(ui.url(),origin+'/');
    assert.equal(await ui.locator('.entry').count(),6);
    assert.equal(await ui.locator('#details h1').innerText(),'text');
    assert.match(await ui.locator('#details').innerText(),/reader\.rs:11/);
    assert.match(await ui.locator('#details').innerText(),/reader\.rs:9/);
    assert.doesNotMatch(await ui.locator('body').innerText(),/Next page|Previous page|12/);
    await screenshot('inspect');
    await ui.locator('#search').fill('button');
    assert.equal(await ui.locator('.entry .label').getByText('text',{exact:true}).count(),0);
    await ui.locator('.entry').last().click();
    await ready();
    assert.equal(await ui.locator('#details h1').innerText(),'button');
    await ui.locator('#search').clear();
    await ui.locator('.disclose').first().click();
    assert.equal(await ui.locator('.entry').count(),1);
    await ui.locator('.disclose').first().click();
    await ui.locator('.entry').filter({hasText:'text'}).first().click();
    await ready();
    await ui.locator('#hierarchy .record').click();
    await ready();
    await ui.locator('#history .record.active').waitFor();
    await page.getByRole('button',{name:'Next page'}).click();
    await page.getByText('3 / 12').waitFor();
    await ui.locator('#history .record.active').click();
    await ready();
    await ui.locator('#events .tag.apply').first().waitFor();
    for (const [key,expected] of Object.entries({inputs:1,writes:1,calculations:3,applied:1,unchanged:2}))
      assert.equal(await ui.locator('[data-metric="'+key+'"] strong').innerText(),String(expected));
    await ui.locator('#related').check();
    assert.equal(await ui.locator('#events .tag.input').count(),1);
    await ui.emulateMedia({colorScheme:'dark'});
    await screenshot('trace');
    await ui.setViewportSize({width:320,height:650});
    await screenshot('small-trace');
    await ui.locator('#events tr').filter({has:ui.locator('.tag.apply')}).locator('button').first().click();
    await ready();
    assert.equal(await ui.locator('#details h1').innerText(),'text');
    await screenshot('small-inspect');
    assert(await ui.locator('.entry[aria-pressed=true]').evaluate(el => {
      const r=el.getBoundingClientRect(),node=document.elementFromPoint(r.left+r.width/2,r.top+r.height/2);
      return el.contains(node);
    }), 'selected row must not be under the header');
    await ui.reload();
    await ready();
    assert.deepEqual(errors,[]);
    await page.getByRole('button',{name:'Previous page'}).click();
    await page.getByText('2 / 12').waitFor();
    console.log('DevTools tree, bindings, trace, refresh, compact layout and access checks OK');
  } catch(e) {
    if(ui) console.error((await ui.locator('body').innerText().catch(()=>'' )).slice(0,500));
    throw e;
  } finally {
    if(ui)await ui.close();
    if(tools.exitCode===null) tools.kill('SIGINT');
    setTimeout(()=>tools.kill('SIGKILL'),4000).unref();
    await exited;
  }
};
