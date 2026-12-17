// Compare identical reader apps on a local server with gzip and empty browser caches.
// Run: node scripts/reader/load.cjs <baseline site> <candidate site> [rounds].
const assert = require("node:assert/strict");
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");
const zlib = require("node:zlib");
const { chromium } = require("playwright");

function files(dir) {
  const types = [
    ["index.html", "text/html; charset=utf-8"],
    ["pkg/app.js", "text/javascript"],
    ["pkg/app_bg.wasm", "application/wasm"],
    ["app.webmanifest", "application/manifest+json"],
    ["rnkit-worker.js", "text/javascript"],
  ];
  return new Map(types.map(([name, type]) => {
    const content = fs.readFileSync(path.join(dir, name));
    return [name, { type, data: zlib.gzipSync(content, { level: 9 }) }];
  }));
}

async function observe(browser, url, shaped) {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
  try {
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
    if (shaped) await cdp.send("Network.emulateNetworkConditions", {
      offline: false, latency: 75, downloadThroughput: 1250000, uploadThroughput: 1250000,
    });
    const errors = [];
    let wasmRequests = 0;
    page.on("request", r => { if (r.url().endsWith("/app_bg.wasm")) wasmRequests++; });
    page.on("pageerror", error => errors.push(error.message));
    // Observe when the real page controls are mounted and enabled. Only
    // Chromium's paint entry is reported as first contentful paint.
    await page.addInitScript(() => {
      const observer = new MutationObserver(() => {
        const buttons = document.querySelectorAll("#app button");
        if (buttons.length === 2 && !buttons[1].disabled && buttons[0].disabled) {
          performance.mark("rnkit-mounted");
          observer.disconnect();
        }
      });
      observer.observe(document, { childList: true, attributes: true, subtree: true });
    });
    await page.goto(url);
    await page.waitForFunction(() =>
      performance.getEntriesByName("rnkit-mounted").length &&
      performance.getEntriesByName("first-contentful-paint").length,
      null, { timeout: 8000 });
    const metrics = await page.evaluate(() => {
      const wasm = performance.getEntriesByType("resource").find(r => r.name.endsWith("app_bg.wasm"));
      return {
        paint: performance.getEntriesByName("first-contentful-paint")[0].startTime,
        mounted: performance.getEntriesByName("rnkit-mounted")[0].startTime,
        wasm: wasm.responseEnd,
        wasmBytes: wasm.encodedBodySize,
      };
    });
    await page.getByRole("button", { name: "Next page", exact: true }).click();
    await page.getByText("2 / 12", { exact: true }).waitFor({ state: "visible" });
    assert.deepEqual(errors, []);
    assert.equal(wasmRequests, 1, "Unexpected repeated Wasm transfer");
    return metrics;
  } finally {
    await context.close();
  }
}

function summary(samples) {
  return Object.fromEntries(["paint", "mounted", "wasm"].map(key => {
    const values = samples.map(sample => sample[key]).sort((a, b) => a - b);
    const n = values.length;
    const middle = (values[Math.floor((n - 1) / 2)] + values[Math.floor(n / 2)]) / 2;
    return [key, { median: middle, p95: values[Math.ceil(n * 0.95) - 1] }];
  }));
}

async function main() {
  const rounds = Number(process.argv[4] || 20);
  assert.ok(Number.isSafeInteger(rounds) && rounds > 0 && rounds % 2 === 0);
  const sites = { original: files(process.argv[2]), candidate: files(process.argv[3]) };
  // Compare the same static HTML. The boot script may start both requests in parallel.
  const html = site => zlib.gunzipSync(site.get("index.html").data).toString("utf8")
    .replace(/<script type="module">[^]*?<\/script>/, "");
  assert.equal(html(sites.original), html(sites.candidate));
  const server = http.createServer((req, res) => {
    const [, name, ...rest] = req.url.split("/");
    const site = Object.hasOwn(sites, name) ? sites[name] : null;
    const file = site?.get(rest.join("/") || "index.html");
    if (!file) return res.writeHead(404).end();
    res.writeHead(200, { "Content-Type": file.type, "Content-Encoding": "gzip",
      "Cache-Control": "no-store", "Content-Length": file.data.length });
    res.end(file.data);
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  let browser;
  try {
    browser = await chromium.launch();
    const url = "http://127.0.0.1:" + server.address().port + "/";
    const result = { chromium: browser.version(), rounds, cases: {} };
    for (const mode of ["local", "10Mbps-75ms"]) {
      const runs = { original: [], candidate: [] };
      for (let round = 0; round < rounds; round++) {
        const order = Object.keys(sites);
        if (round % 2) order.reverse();
        for (const name of order) {
          const sample = await observe(browser, url + name + "/", mode !== "local");
          assert.equal(sample.wasmBytes, sites[name].get("pkg/app_bg.wasm").data.length);
          runs[name].push(sample);
        }
      }
      result.cases[mode] = Object.fromEntries(Object.entries(runs).map(([key, series]) =>
        [key, { samples: series, ms: summary(series) }]));
    }
    console.log(JSON.stringify(result, null, 2));
  } finally {
    await browser?.close();
    server.close();
  }
}
main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
