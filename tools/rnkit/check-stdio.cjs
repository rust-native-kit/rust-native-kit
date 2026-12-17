module.exports = async function checkStdio(cli, root, profile) {
  const {execFileSync} = require('node:child_process');
  const assert = require('node:assert/strict');
  const run = profile.run[1];
  const window = Number(profile.window[1]);
  const view = profile.title.id;
  function exchange(args, calls) {
    const buf = execFileSync(cli, [...args, '--target', 'web'], {
      cwd:root, timeout:25000, encoding:'utf8',
      input: calls.map(c=>typeof c === 'string'?c:JSON.stringify(c)).join('\n')+'\n',
    });
    assert.doesNotMatch(buf,/Next page|Previous page|\/Users\/|C:\\|\/home\//);
    return buf.trim().split('\n').map(line=>JSON.parse(line));
  }
  const args = [{}, {run}, {run,window}, {run,window,view}, {run,window,view}, {run}];
  const calls = ['session.open','window.list','tree.snapshot','view.inspect','state.dependencies','trace.since'];
  const raw = calls.map((method,i)=>({jsonrpc:'2.0',id:i+3,method,params:args[i]}));
  const ide = exchange(['inspect','rpc'],[
    '{', {jsonrpc:'2.0',method:'ignored'}, ...raw, {...raw[0],id:'unknown',method:'shell'},
  ]);
  assert.equal(ide.shift().error.code,-32700);
  const ignored = ide.pop();
  assert.equal(ignored.id,'unknown');
  assert.equal(ignored.error.code,-32601);
  const names=['session','windows','tree','view','dependencies','trace'].map(k=>'rnkit_'+k);
  for(const legacy of [false,true]) {
    const meta = legacy ? {} : { _meta:{
      'io.modelcontextprotocol/protocolVersion':'2026-07-28',
      'io.modelcontextprotocol/clientCapabilities':{},
    }};
    const call = (method,id,params={})=>({jsonrpc:'2.0',id,method,params:{...meta,...params}});
    const setup = legacy ? [
      call('initialize','init',{protocolVersion:'2025-11-25',clientInfo:{name:'RNKit',version:'1'},capabilities:{}}),
      {jsonrpc:'2.0',method:'notifications/initialized'},
    ]:[call('server/discover','init')];
    const replies = exchange(['mcp'],[
      ...setup, call('tools/list',2),
      ...names.map((name,i)=>call('tools/call',i+3,{name,arguments:args[i]})),
      call('tools/call',20,{name:'rnkit_context',arguments:{}}),
      call('tools/call',21,{name:'rnkit_api',arguments:{query:'button',limit:1}}),
      call('tools/call',22,{name:'rnkit_api',arguments:{query:'button',target:'macos'}}),
      call('tools/call',10,{name:'profile.start',arguments:{run}}),
      call('tools/call',11,{name:'rnkit_view',arguments:{run:'wrong',window,view}}),
    ]);
    const startup=replies.shift().result;
    if(legacy) assert.equal(startup.protocolVersion,'2025-11-25');
    else assert(startup.supportedVersions.includes('2026-07-28'));
    const tools=replies.shift().result.tools;
    assert.deepEqual(tools.map(t=>t.name),[...names,'rnkit_context','rnkit_api']);
    assert(tools.every(t=>t.annotations.readOnlyHint));
    assert.equal(replies.pop().result.content[0].text,'STALE_RUN');
    assert.equal(replies.pop().error.code,-32602);
    assert.equal(replies.pop().error.code,-32602);
    const api=replies.pop().result.structuredContent;
    const context=replies.pop().result.structuredContent;
    assert.equal(api.results[0].name,'button');
    assert(context.sources.includes('src/screens/reader.rs'));
    assert.deepEqual(context.hosts.map(h=>h.target),['web']);
    assert.equal(replies.length,ide.length);
    for (let i=0;i<ide.length;i++) {
      const original=structuredClone(ide[i].result);
      if(i===0) original.methods=original.methods.filter(m=>!m.startsWith('profile.'));
      assert.equal(replies[i].id,ide[i].id);
      const r=replies[i].result;
      if(!legacy) assert.equal(r.resultType,'complete');
      assert.equal(r.isError,false);
      assert.deepEqual(r.structuredContent,original);
      assert.deepEqual(JSON.parse(r.content[0].text),original);
    }
  }
  console.log('CLI, IDE, initialized MCP and per-request MCP agree on 6 runtime queries. Both MCP versions also read app context and public APIs');
};
