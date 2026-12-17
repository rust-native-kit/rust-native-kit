// Run with Node and Playwright. The page loads no external script or asset.
const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");
const playwright = require("playwright");
const [engine, directory, file, count] = process.argv.slice(2);
const timings = count !== undefined;
const runs = count ?? "1";

async function main() {
  if (!["chromium", "webkit", "firefox", "chrome", "msedge"].includes(engine) || !directory || !file ||
      !Number.isSafeInteger(+runs) || +runs < 1 || fs.existsSync(file)) {
    throw Error("Expected chromium|webkit|firefox|chrome|msedge, release directory, new JSON path and optional run count");
  }
  const read = name => fs.readFileSync(path.join(directory, name + ".wasm"));
  const guest = read("rnkit_vm_reader");
  const harness = read("rnkit_vm_browser_check");
  const channel = ["chrome", "msedge"].includes(engine) ? engine : undefined;
  const browser = await playwright[channel ? "chromium" : engine].launch({ headless: true, channel });
  const samples = [];
  try {
    for (let i = 0; i < +runs; ++i) {
      const page = await browser.newPage();
      await page.route("http://reader.test/**", route => {
        const name = new URL(route.request().url()).pathname;
        const body = name === "/guest" ? guest : name === "/host" ? harness : null;
        return route.fulfill(body ? { body, contentType: "application/wasm" }
          : { body: markup(), contentType: "text/html" });
      });
      await page.goto("http://reader.test/");
      const contents = await page.locator("#results").textContent({timeout: 120000});
      const result = JSON.parse(contents);
      if (result.error) throw Error(result.error);
      samples.push(result);
      await page.close();
    }
    const hash = b => createHash("sha256").update(b).digest("hex");
    const details = {
      engine, version: browser.version(), os: process.platform, arch: process.arch,
      guest_sha256: hash(guest), harness_sha256: hash(harness),
      command_batches_checked: 27, lifecycle_checked: true
    };
    if (!timings) {
      if (samples[0].verified !== true) throw Error("Reader verification did not complete");
      fs.writeFileSync(file, JSON.stringify({schema: 2, ...details}, null, 2) + "\n", {flag:"wx"});
      console.log(engine, details.version, "Reader lifecycle and 27 command batches verified");
      return;
    }
    const medians = {};
    for (const key of Object.keys(samples[0])) {
      medians[key] = {};
      for (const p of ["p50", "p95"]) {
        const x = samples.map(s => s[key][p]).sort((a,b) => a-b);
        medians[key][p] = (x[Math.floor((x.length-1)/2)] + x[Math.floor(x.length/2)]) / 2;
      }
    }
    const report = {
      schema: 1, ...details, batches: 31, unit: "microseconds per event, batch averages",
      medians, samples
    };
    fs.writeFileSync(file, JSON.stringify(report, null, 2) + "\n", {flag: "wx"});
    console.log(engine, report.version, medians);
  } finally {
    await browser.close();
  }
}
main().catch(e => { console.error(e); process.exitCode = 1; });

// Only read completed measurements over the Playwright protocol. Execute
// inside the page so that the debugger is not evaluating the benchmark.
function markup() {
  return `<title>Reader VM</title>
  <script type="module">
    const run = ${runPage.toString()};
    const out = document.createElement("pre");
    out.id = "results";
    try { out.textContent = JSON.stringify(await run(${timings})); }
    catch (error) { out.textContent = JSON.stringify({ error: String(error) }); }
    document.body.appendChild(out);
  </script><body>`;
}
async function runPage(measure) {
  const read = url => fetch(url).then(r => r.arrayBuffer());
  const [data, host] = await Promise.all([read("/guest"),read("/host")]);
  const bytes = new Uint8Array(data);
  const { instance: { exports: api } } = await WebAssembly.instantiate(host, {});
  const ptr = api.guest_buffer(bytes.length);
  new Uint8Array(api.memory.buffer, ptr, bytes.length).set(bytes);
  api.verify_reader();
  if (!measure) return { verified: true };
  const keys = ["browser-wasm", "host-wasmi", "host-rnkit", "wasmi", "rnkit-plain", "rnkit-optimized"];
  const time = (index, n) => {
    const start = performance.now();
    api.run_batch(index, n);
    return performance.now() - start;
  };
  // Use the same number of taps in each pair. Batch past the browser
  // clock resolution and rotate the order within every measurement.
  const result = {};
  for (const group of [[0,1,2], [3,5], [4]]) {
    let n = 128;
    for (const index of group) {
      api.run_batch(index, 512);
      while (time(index, n) < 20 && n < 131072) n *= 2;
    }
    const times = group.map(() => []);
    for (let round = 0; round < 31; round++) {
      for (let k = 0; k < group.length; k++) {
        const slot = (round + k) % group.length;
        times[slot].push(time(group[slot], n) * 1000 / n);
      }
    }
    group.forEach((index, j) => {
      const t = times[j].sort((a,b) => a-b);
      if (!(t[15] > 0)) throw Error("timer resolution");
      result[keys[index]] = { p50: t[15], p95: t[29], events: n };
    });
  }
  return result;
}
