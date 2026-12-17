// Test the packaged site in an isolated browser context.
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const http = require("node:http");
const path = require("node:path");
const { test } = require("node:test");

test("second browser windows are independent and release their hosts", async t => {
  const dir = process.argv[2] || process.env.RNKIT_HISTORY_SITE;
  const engine = process.argv[3] || process.env.RNKIT_BROWSER || "chromium";
  const mime = new Map([
    ["/", "text/html; charset=utf-8"], ["/pkg/app.js", "text/javascript"],
    ["/pkg/app_bg.wasm", "application/wasm"], ["/rnkit-worker.js", "text/javascript"],
    ["/app.webmanifest", "application/manifest+json"],
  ]);
  let requests = 0;
  const server = http.createServer(async (req, res) => {
    if (!mime.has(req.url)) return res.writeHead(404).end();
    if (req.url.endsWith(".wasm")) requests++;
    try {
      const data = await fs.readFile(path.join(dir, req.url === "/" ? "index.html" : req.url.slice(1)));
      res.writeHead(200, { "Content-Type": mime.get(req.url) }).end(data);
    } catch { res.writeHead(404).end(); }
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  t.after(() => { server.closeAllConnections(); server.close(); });
  const browser = await require("playwright")[engine].launch();
  t.after(() => browser.close());
  const context = await browser.newContext();
  context.setDefaultTimeout(6500);
  const errors = [];
  context.on("page", page => {
    page.on("pageerror", e => errors.push(e.message));
    page.on("console", msg => {
      if (msg.type() === "error" && /RNKit|wasm|panic/i.test(msg.text())) errors.push(msg.text());
    });
  });
  const root = await context.newPage();
  const at = (page, text) => page.getByText(text, { exact: true }).waitFor();
  const press = (page, name) => page.getByRole("button", {name, exact: true}).click();
  const field = page => page.getByPlaceholder("New draft");
  const child = async (page, number) => {
    const [popup] = await Promise.all([context.waitForEvent("page"), press(page, "New window")]);
    await at(popup, "Pages 0");
    assert.equal(await popup.title(), "Book " + number);
    assert.equal(await popup.evaluate(() => window.opener === null), true);
    assert.equal(await field(popup).inputValue(), "");
    return popup;
  };

  await root.goto("http://127.0.0.1:" + server.address().port);
  await press(root, "Add page");
  await field(root).fill("다이어리");
  await root.evaluate(() => { window.realOpen = window.open; window.open = () => null; });
  await press(root, "New window");
  await at(root, "Window unavailable");
  await root.evaluate(() => { window.open = window.realOpen; delete window.realOpen; });
  assert.equal(context.pages().length, 1);

  const first = await child(root, 1);
  await field(first).fill("첫 창");
  await press(first, "Read entry");
  await at(first, "Entry details");
  await first.keyboard.press("Escape");
  await at(first, "Pages 0");
  assert.equal(await field(first).inputValue(), "첫 창");
  assert.equal(await field(root).inputValue(), "다이어리");
  await at(root, "Pages 1");
  await press(root, "Show latest");
  await at(root, "Activated");
  await Promise.all([first.waitForEvent("close"), press(root, "Close latest")]);
  await press(root, "Show latest");
  await at(root, "Already closed");

  const second = await child(root, 2);
  const nested = await child(second, 3);
  await second.close();
  await press(root, "Show latest");
  await at(root, "Already closed");
  await press(nested, "Add page");
  await at(nested, "Pages 1");
  await press(nested, "Read entry");
  await press(nested, "Back to book");
  await at(nested, "Pages 1");
  assert.equal(requests, 1, "all windows share one Wasm instance");
  await Promise.all([
    nested.waitForEvent("close"),
    root.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false }))),
  ]);
  assert.equal(await root.locator("main").evaluate(el => el.childElementCount), 0);
  assert.deepEqual(errors, []);
});
