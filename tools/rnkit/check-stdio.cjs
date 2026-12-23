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
  // An assistant sees the app, presses a button by its text and reads the change.
  for(const legacy of [false,true]) {
    const meta = legacy ? {} : { _meta:{
      'io.modelcontextprotocol/protocolVersion':'2026-07-28',
      'io.modelcontextprotocol/clientCapabilities':{},
    }};
    const call = (method,id,params={})=>JSON.stringify({jsonrpc:'2.0',id,method,params:{...meta,...params}});
    const tool = (id,name,args={})=>call('tools/call',id,{name,arguments:args});
    const setup = legacy ? [
      call('initialize','init',{protocolVersion:'2025-11-25',clientInfo:{name:'RNKit',version:'1'},capabilities:{}}),
      JSON.stringify({jsonrpc:'2.0',method:'notifications/initialized'}),
    ]:[call('server/discover','init')];
    const out = execFileSync(cli,['mcp'],{cwd:root,timeout:40000,encoding:'utf8',maxBuffer:1<<26,input:[
      ...setup, call('tools/list',1),
      tool(2,'rnkit_look'),
      tool(3,'rnkit_press',{on:'Next page'}),
      tool(4,'rnkit_press',{on:'Previous page'}),
      tool(5,'rnkit_press',{on:'Nowhere'}),
      tool(6,'rnkit_logs'),
      tool(7,'rnkit_context'),
      tool(8,'rnkit_api',{query:'button',limit:1}),
      tool(9,'rnkit_look',{path:'/'}),
      tool(10,'rnkit_network'),
    ].join('\n')+'\n'}).trim().split('\n').map(line=>JSON.parse(line));
    const by = id => out.find(reply=>reply.id===id);
    assert.equal(by(1).result.tools.length,9);
    const [image,list] = by(2).result.content;
    assert.equal(image.mimeType,'image/jpeg');
    assert.match(list.text,/button #\d+ "Next page" .*reader\.rs:\d+/);
    assert.match(by(3).result.content[0].text,/Pressed via event button #\d+ "Next page"[\s\S]*\d+ \/ 12/);
    assert.equal(by(4).result.isError,false);
    assert.equal(by(5).result.isError,true);
    assert.match(by(5).result.content[0].text,/"Next page"/);
    assert.match(by(6).result.content[0].text,/Ready web/);
    assert(by(7).result.structuredContent.sources.includes('src/screens/reader.rs'));
    assert.equal(by(8).result.structuredContent.results[0].name,'button');
    assert.equal(by(9).error.code,-32602);
    assert.equal(by(10).result.isError,false);
    const network = JSON.parse(by(10).result.content[0].text);
    assert(Array.isArray(network) && network.length <= 32);
  }
  console.log('The raw protocol answers 6 queries, and an assistant can see and use the app in both MCP versions');
};
