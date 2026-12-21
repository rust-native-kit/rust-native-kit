// Run with the same Playwright installation as check-dev.cjs, plus ws.
// The only servers used here are the generated application and this loopback peer.
const {test} = require("node:test");
const assert = require("node:assert/strict");
const {execFileSync, spawn} = require("node:child_process");
const {once} = require("node:events");
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");
const {setTimeout: delay} = require("node:timers/promises");
const {chromium} = require("playwright");
const {Server} = require("ws");

function fixture() {
  const counts = {reads: 0, checks: 0, sockets: 0};
  const server = http.createServer((req, res) => {
    const cors = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Headers": "*",
      "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
      "Access-Control-Expose-Headers": "grpc-status,grpc-message,content-type",
    };
    if (req.method === "OPTIONS") {
      res.writeHead(204, cors);
      return res.end();
    }
    if (req.url === "/grpc.health.v1.Health/Check") {
      counts.checks++;
      const trailers = Buffer.from("grpc-status: 0\r\n");
      res.writeHead(200, {...cors, "Content-Type": "application/grpc-web+proto"});
      // HealthCheckResponse { status: SERVING } followed by gRPC-Web trailers.
      return res.end(Buffer.concat([
        Buffer.from([0,0,0,0,2,8,1,128,0,0,0,trailers.length]), trailers,
      ]));
    }
    assert.match(req.url, /^\/books\?private=sample-key/);
    counts.reads++;
    res.writeHead(200, {...cors, "Content-Type":"application/json"});
    res.end(JSON.stringify("test-title"));
  });
  const peer = new Server({server});
  peer.on("connection", socket => {
    counts.sockets++;
    socket.on("message", body => socket.send(body.toString()));
  });
  return {server, peer, counts};
}

function project(cli, root, port) {
  execFileSync(cli, ["init", root, "--name", "shelf", "--targets", "web", "--kit-path", process.cwd()]);
  const manifest = path.join(root, "Cargo.toml");
  const config = fs.readFileSync(manifest, "utf8")
    .replace("rust-native-kit = {", 'rust-native-kit = { features = ["http","query","websocket","grpc"],');
  fs.writeFileSync(manifest, config + `
[target.'cfg(not(rnkit_vm_guest))'.dependencies]
tonic-health = "0.14"
futures-util = "0.3"
`);
  const guide = fs.readFileSync("docs/guide/networking.md", "utf8");
  const snippets = Array.from(guide.matchAll(/\x60\x60\x60rust\n([\s\S]*?)\x60\x60\x60/g), match=>match[1]);
  const names = ["api", "transfers", "library", "subscription", "health_service"];
  assert.equal(snippets.length, names.length, "update the guide compile check");
  const examples = names.map((name,i) =>
    (name === "subscription" ? '#[cfg(not(target_family="wasm"))]\n' : "") +
    "pub mod " + name + " {\n" + snippets[i] + "}\n").join("");
  // Compile the actual examples on native. Keep unrelated API functions
  // out of the browser fixture and its hot reload catalog.
  fs.writeFileSync(path.join(root, "src/lib.rs"), examples);
  execFileSync("cargo", ["check", "--quiet"], {cwd:root, stdio:"inherit"});
  execFileSync("cargo", ["check", "--quiet", "--locked", "--target", "wasm32-unknown-unknown"], {cwd:root, stdio:"inherit"});
  const source = `use rust_native::prelude::*;

#[cfg(not(rnkit_vm_guest))]
static BOOKS: ApiClient = ApiClient::new("http://127.0.0.1:PORT/").timeout(5);

#[api]
async fn read_book(id: u32) -> Result<String, ApiError> {
    BOOKS.get("books").query("private","sample-key").query("id",&id.to_string())
        .label("books.list").json().await
}
#[api]
async fn echo() -> Result<String, SocketError> {
    use futures_util::StreamExt;
    let socket = Socket::new("ws://127.0.0.1:PORT/live").connect().await?;
    let mut messages = std::pin::pin!(socket.messages::<String>());
    socket.send("socket-result").await?;
    let value = messages.next().await.ok_or(SocketError::NotConnected)?;
    socket.close();
    value
}
#[screen]
pub fn app() -> impl View {
    let cache = QueryCache::default();
    let first = cache.query(|| 7, read_book);
    let second = cache.query(|| 7, read_book);
    let socket = resource(|| (), |()| echo());
    let grpc = resource(|| (), |()| health_service::health("http://127.0.0.1:PORT".into()));
    col! {
        text(move || format!("first {:?}", first.get())),
        text(move || format!("second {:?}", second.get())),
        text(move || format!("socket {:?}", socket.get())),
        text(move || format!("grpc {:?}", grpc.get())),
        button("Reload").on_press(move || first.reload()),
    }.fill()
}
`;
  fs.writeFileSync(path.join(root, "src/lib.rs"),
    source.replaceAll("PORT", String(port)) + "mod health_service {\n" + snippets[4] + "}\n");
}

async function inspectPanel(cli, root, browser, page, counts) {
  const process = spawn(cli, ["devtools", "--target", "web", "--no-open"], {cwd: root});
  const exited = once(process, "exit");
  let link = "";
  for (const pipe of [process.stdout, process.stderr]) pipe.on("data", chunk => {link += chunk;});
  try {
    const match = /DevTools (http:\/\/127\.0\.0\.1:\d+\/#[0-9a-f]{64})/;
    for (let i=0; i<100 && !match.test(link); i++) await delay(50);
    const address = link.match(match)?.[1];
    assert.ok(address, "missing private inspector address");
    const panel = await browser.newPage();
    await panel.goto(address);
    await panel.locator("#network").click();
    const rows = panel.locator("#net-rows");
    await rows.getByText("GET books.list").first().waitFor({timeout:12000});
    const body = await rows.innerText();
    for (const label of ["HTTP","WebSocket","gRPC","CALL Check"]) assert.ok(body.includes(label), label);
    assert.doesNotMatch(body, /sample-key|127\.0\.0\.1|test-title|socket-result/);
    await panel.locator("#net-protocol").selectOption("web_socket");
    assert.doesNotMatch(await rows.innerText(), /HTTP|gRPC/);
    assert.match(await rows.innerText(), /WebSocket/);
    await panel.locator("#net-errors").check();
    assert.equal(await rows.locator("tr").count(), 0);
    await panel.locator("#net-errors").uncheck();
    await panel.locator("#net-protocol").selectOption("");
    await panel.locator("#net-pause").click();
    await panel.locator("#net-clear").click();
    const response = page.waitForResponse(r => r.url().includes("/books?"));
    await page.getByText("Reload",{exact:true}).click();
    await response;
    assert.equal(await rows.locator("tr").count(), 0);
    await panel.locator("#net-pause").click();
    await rows.getByText("GET books.list").first().waitFor({timeout:12000});
    assert.equal(await rows.locator("tr").count(), 1);
    assert.equal(counts.reads, 2);
    await panel.setViewportSize({width:390,height:778});
    await panel.keyboard.press("Escape");
    const header = await panel.locator("header").boundingBox();
    assert.ok(header.x >= 0 && header.x+header.width <= 390);
    await panel.close();
  } finally {
    if (process.exitCode === null) process.kill("SIGINT");
    await exited;
  }
}

test("one launch, shared reads, gRPC-Web, socket echo and debug network events", {timeout:900000}, async () => {
  const cli = path.resolve(process.env.RNKIT || "target/debug/rnkit");
  const parent = fs.mkdtempSync(path.resolve("target/net."));
  const root = path.join(parent, "shelf");
  const {server,peer,counts} = fixture();
  let dev,browser,exited;
  try {
    server.listen(0,"127.0.0.1");
    await once(server,"listening");
    project(cli,root,server.address().port);
    dev = spawn(cli, ["dev","web","--locked","--no-open"], {cwd:root});
    exited = once(dev,"exit");
    let output = "";
    for (const pipe of [dev.stdout, dev.stderr]) pipe.on("data", chunk=>{output+=chunk;});
    for (let i=0; i<5400 && !output.includes("Ready web #1") && dev.exitCode===null; i++) await delay(100);
    assert.match(output, /VM published #1/, output.slice(-1600));
    const url = output.match(/Local (http:\/\/127\.0\.0\.1:\d+\/)/)?.[1];
    assert.ok(url, output.slice(-1600));
    browser = await chromium.launch({headless:true});
    const page = await browser.newPage();
    await page.goto(url);
    const ready = async page => {
      for (const text of ['first Ready("test-title")','second Ready("test-title")','socket Ready("socket-result")','grpc Ready(1)'])
        await page.getByText(text,{exact:true}).waitFor({timeout:15000});
    };
    await ready(page);
    assert.deepEqual(counts,{reads:1,checks:1,sockets:1});
    await inspectPanel(cli,root,browser,page,counts);
    await page.close();
    // A debug binary must remain usable after the CLI goes away.
    const disconnected = await browser.newPage();
    await disconnected.route("**/__rnkit/follow.js", r=>r.fulfill({contentType:"application/javascript",body:"void 0;"}));
    await disconnected.goto(url);
    await ready(disconnected);
    assert.deepEqual(counts,{reads:3,checks:2,sockets:2});
  } finally {
    await browser?.close();
    if (dev && dev.exitCode === null) dev.kill("SIGINT");
    if (exited) await exited;
    for (const socket of peer.clients) socket.terminate();
    peer.close();
    server.close();
    fs.rmSync(parent, {recursive:true,force:true});
  }
});
