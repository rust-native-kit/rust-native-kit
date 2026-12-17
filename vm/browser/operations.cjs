// Run with a trusted local suite and the operations feature enabled.
const fs = require("node:fs");
const { createHash } = require("node:crypto");
const playwright = require("playwright");

async function measure(minCalls) {
  const read = name => fetch("/" + name).then(response => response.arrayBuffer());
  const [suite, harness] = await Promise.all([read("suite"), read("harness")]);
  const { instance: { exports: api } } = await WebAssembly.instantiate(harness, {});
  const ptr = api.guest_buffer(suite.byteLength);
  new Uint8Array(api.memory.buffer, ptr, suite.byteLength).set(new Uint8Array(suite));
  const count = api.verify_operations();
  const rows = ["index\tround\tcalls\twasmi_ns\trnkit_ns"];
  for (let i = 0; i < count; i++) {
    let n = minCalls;
    const time = side => {
      const start = performance.now();
      api.run_operations(i, side, n);
      return performance.now() - start;
    };
    for (const side of [0, 1]) {
      time(side);
      // A single preempted sample can be much longer than the next
      // measurement. Require two consecutive samples above the floor.
      while (n < 1048576 && Math.min(time(side), time(side)) < 2) n *= 2;
    }
    for (let round = 0; round < 21; round++) {
      const ns = [];
      for (const side of [round % 2, 1 - round % 2]) {
        ns[side] = Math.round(time(side) * 1e6);
      }
      if (Math.min(...ns) < 500000) {
        // Recalibrate the whole pair, never discard just one side.
        if (n >= 1048576) throw Error("timer resolution at case " + i);
        rows.length -= round;
        round = -1;
        n *= 2;
        continue;
      }
      rows.push([i, round, n, ...ns].join("\t"));
    }
    if (i % 10 === 9) await new Promise(resolve => setTimeout(resolve, 0));
  }
  return rows.join("\n") + "\n";
}

async function main() {
  const [engine, suite, harness, output, minimum = "256"] = process.argv.slice(2);
  const minCalls = Number(minimum);
  if (![4, 256].includes(minCalls)) throw Error("expected a batch floor of 4 or 256");
  if (!["chromium","webkit","firefox","chrome","msedge"].includes(engine) ||
      !output || fs.existsSync(output)) throw Error("expected engine suite.wasm harness.wasm new.tsv");
  const channel = ["chrome","msedge"].includes(engine) ? engine : undefined;
  const files = new Map([["/suite",fs.readFileSync(suite)],["/harness",fs.readFileSync(harness)]]);
  const browser = await playwright[channel ? "chromium" : engine].launch({headless:true,channel});
  try {
    console.log(engine, browser.version(), [...files].map(([,b])=>createHash("sha256").update(b).digest("hex")));
    const page = await browser.newPage();
    const html = '<body><script type="module">const out=document.createElement("pre");' +
      'try {out.textContent=await ('+measure.toString()+')('+minCalls+');}' +
      'catch(e) {out.textContent=String(e);}document.body.appendChild(out);</script></body>';
    await page.route("**/*",route=>{
      const url=new URL(route.request().url());
      if(url.origin!=="http://operations.test") return route.abort();
      const body=files.get(url.pathname);
      const headers = {
        "cross-origin-opener-policy": "same-origin",
        "cross-origin-embedder-policy": "require-corp",
      };
      return route.fulfill({headers, body: body || html,
        contentType: body ? "application/wasm" : "text/html"});
    });
    await page.goto("http://operations.test/", {waitUntil:"commit"});
    const data=await page.locator("pre").textContent({timeout:600000});
    if (!data.startsWith("index\t")) throw Error(data.slice(0,500));
    fs.writeFileSync(output,data,{flag:"wx"});
    console.log("batches",data.trim().split("\n").length-1);
  } finally {
    await browser.close();
  }
}
main().catch(err=>{console.error(err);process.exitCode=1});

