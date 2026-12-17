// Run in a new browser context against the release files, without a dev server.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const http = require("node:http");
const playwright = require("playwright");

const mime = {
  "/": "text/html; charset=utf-8",
  "/pkg/app.js": "text/javascript",
  "/pkg/app_bg.wasm": "application/wasm",
  "/rnkit-worker.js": "text/javascript",
  "/app.webmanifest": "application/manifest+json",
};

async function main() {
  const [site, engine = "chromium"] = process.argv.slice(2);
  assert.ok(["chromium", "webkit", "firefox"].includes(engine));
  let wasmTransfers = 0;
  const server = http.createServer((req, res) => {
    if (req.url === "/pkg/app_bg.wasm") wasmTransfers++;
    if (!Object.hasOwn(mime, req.url)) return res.writeHead(404).end();
    const file = req.url === "/" ? "index.html" : req.url.slice(1);
    const data = fs.readFileSync(path.join(site, file));
    res.writeHead(200, { "Content-Type": mime[req.url] }).end(data);
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  let browser;
  try {
    const url = "http://127.0.0.1:" + server.address().port + "/";
    browser = await playwright[engine].launch();
    const page = await browser.newPage({ viewport: { width: 320, height: 568 } });
    const errors = [];
    let wasmRequests = 0;
    page.setDefaultTimeout(8000);
    page.on("pageerror", e => errors.push(e.message));
    page.on("websocket", () => errors.push("Developer connection in release build"));
    page.on("request", r => {
      if (r.url().endsWith("/app_bg.wasm")) wasmRequests++;
      if (!r.url().startsWith(url)) errors.push("Unexpected external request");
    });
    await page.goto(url);
    const previous = page.getByRole("button", { name: "Previous page", exact: true });
    const next = page.getByRole("button", { name: "Next page", exact: true });
    await next.waitFor({ state: "visible" });
    const mounted = await next.elementHandle();
    for (let step = 0; step <= 22; ++step) {
      const current = step < 11 ? step + 1 : 23 - step;
      await page.getByText(current + " / 12", { exact: true }).waitFor({ state: "visible" });
      assert.equal(await previous.isEnabled(), current > 1);
      assert.equal(await next.isEnabled(), current < 12);
      assert.ok(await mounted.evaluate(element => element.isConnected));
      if (step % 11 === 0) {
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
        const [l, r] = await Promise.all([previous.boundingBox(), next.boundingBox()]);
        assert.ok(l.height >= 48 && r.height >= 48 && r.x >= l.x + l.width + 11.5);
      }
      if (step === 11) await page.setViewportSize({ width: 1280, height: 720 });
      if (step < 11) await next.click();
      else if (step < 22) await previous.press(step % 2 ? "Enter" : "Space");
    }
    assert.deepEqual(errors, []);
    assert.equal(wasmTransfers, 1, "Server sent Wasm more than once");
    assert.equal(wasmRequests, 1, "Wasm should only load once");
    console.log(engine + " passed, 22 button activations, layout, focus and both disabled states");
  } finally {
    await browser?.close();
    server.close();
  }
}
main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
