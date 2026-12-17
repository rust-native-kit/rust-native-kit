// Calls the generated bindings of the web in an isolated browser, on
// loopback, and sets what they give next to what the standards say.
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { createServer } = require("node:http");
const { once } = require("node:events");
const { join } = require("node:path");
const browserName = process.env.RNKIT_JS_BROWSER ?? "chromium";
assert.ok(["chromium","firefox","webkit"].includes(browserName));
const engine = require("playwright")[browserName];

const files = new Map([
  ["/", ["index.html", "text/html"]],
  ["/pkg/bindings.js", ["pkg/bindings.js", "text/javascript"]],
  ["/pkg/bindings_bg.wasm", ["pkg/bindings_bg.wasm", "application/wasm"]],
]);

async function serve(req, res) {
  const route = files.get(req.url);
  if (!route) return res.writeHead(404).end();
  try {
    const data = await readFile(join(__dirname, route[0]));
    res.writeHead(200, { "Content-Type": route[1] }).end(data);
  } catch {
    res.writeHead(500).end("Build the Wasm package before running the test.");
  }
}

test(`the generated bindings in ${browserName}`, async t => {
  const server = createServer(serve);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  const browser = await engine.launch();
  t.after(() => browser.close());
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", err => errors.push(err.message));
  page.setDefaultTimeout(5000);
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.waitForFunction(() => window.bindings);
  await t.test("All additional JavaScript bindings execute or report a matching platform absence", async t=>{
    const rows=(await readFile(join(__dirname,"../../../api-js.tsv"),"utf8")).split("\n");
    const expected=rows.map(row=>row.split("\t")[3]).filter(name=>name?.startsWith("rnkit_web_sdk::js::")).map(path=>path.replace("rnkit_web_sdk::js::","")).sort();
    const report=await page.evaluate(require("./language.cjs"));
    assert.deepEqual(report.names,expected);
    t.diagnostic(`${expected.length-report.unavailable.length} matched, ${report.unavailable.length} unavailable, ${report.assertions} matched observations`);
    t.diagnostic(report.unavailable.join(", "));
  });
  if (browserName !== "chromium") {
    assert.deepEqual(errors, []);
    return;
  }
  const call = (name, ...args) =>
    page.evaluate(([name, args]) => window.bindings[name](...args), [name, args]);

  await t.test("packed and fixed append overloads preserve nodes and Unicode text", async () => {
    assert.deepEqual(await call("variadic_append"), ["AB한글!?", true]);
  });

  await t.test("canvas overloads preserve image geometry and path arguments", async () => {
    const red = 0xff0000ff;
    const blue = 0x0000ffff;
    assert.deepEqual(await call("canvas_overloads"), [red, blue, red, red, blue, blue, blue, true, false]);
  });

  await t.test("a type that neither crate has, and its dictionaries", async () => {
    assert.deepEqual(await call("url_pattern"), [
      "/books/:id", undefined, "/books/:id", true, false, "/books/7", "7", true,
    ]);
  });

  await t.test("an attribute that web-sys leaves out of a type", async () => {
    assert.deepEqual(await call("aria_label", "close"), [undefined, "Close", "Close", false]);
  });

  await t.test("a method that web-sys leaves out, giving a dictionary", async () => {
    // "h", then the two bytes of "é". Two bytes hold "h" and no part of "é".
    assert.deepEqual(await call("encode_into"), [5, 6, 0x68, 0xc3, 0xa9, 1, 1]);
  });

  await t.test("a function of a namespace and any number of arguments", async () => {
    const own = await page.evaluate(() => {
      const sum = CSS.px(3).add(CSS.px(4), CSS.px(0.5));
      return [sum.to("px").value, String(sum)];
    });
    assert.deepEqual(own, [7.5, "7.5px"]);
    assert.deepEqual(await call("css_px"), [3, "px", ...own, "2.5em", true]);
  });

  await t.test("a type of js-sys, a dictionary that needs a value, an enum", async () => {
    assert.deepEqual(await call("global"), [true, "i32", undefined, true, 0, 5]);
  });

  await t.test("a method of a type in a namespace, and a type with no object", async () => {
    assert.deepEqual(await call("table"), ["anyfunc", 1, true]);
    assert.deepEqual(await call("hidden_type"), ["M", 2, true]);
  });

  await t.test("an enum that web-sys has a part of", async () => {
    assert.deepEqual(await call("whole_enum"), [true, true, true, "webrtc"]);
  });

  await t.test("a name that cannot be written after a dot", async () => {
    assert.deepEqual(await call("dashed_name"), [
      "3cm", "3cm", "1cm", "@page { margin-top: 1cm; }",
    ]);
  });

  await t.test("a number of arguments that web-sys does not take", async () => {
    assert.deepEqual(await call("for_each", "letters"), ["0a", "1b", "2c"]);
  });

  await t.test("an attribute of a class, and constants", async () => {
    const own = await page.evaluate(() => [
      [...PerformanceObserver.supportedEntryTypes],
      [NodeFilter.SHOW_ALL, NodeFilter.SHOW_TEXT, NodeFilter.FILTER_REJECT],
    ]);
    assert.ok(own[0].includes("resource"));
    assert.deepEqual(await call("entry_types"), own[0]);
    assert.deepEqual(own[1], [0xffffffff, 4, 2]);
    assert.deepEqual(await call("constants"), own[1]);
  });

  await t.test("what can be gone through, a map and an index", async () => {
    assert.deepEqual(await call("style_map", "box"), [12, "px", true, true, false, true]);
    assert.deepEqual(await call("event_counts"), [0, undefined, true, true]);
    // How the browser writes the two parts is its own: Chromium sets an
    // empty comment between them.
    const own = await page.evaluate(() => String(new CSSUnparsedValue(["c", "b"])));
    assert.deepEqual(await call("indexed"), [2, "b", "c", true, own]);
  });

  await t.test("a method of a class, and a promise", async () => {
    assert.deepEqual(await call("response_json"), [200, "application/json"]);
    const bytes = await page.evaluate(async () => [...await window.bindings.request_bytes()]);
    assert.deepEqual(bytes, [0x61, 0x62, 0x63]);
  });

  assert.deepEqual(errors, []);
});
