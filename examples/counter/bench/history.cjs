// One fresh browser per launch. Both variants load the same release Wasm
// before the clock starts so only the moving list is under test.
const assert = require("node:assert/strict");
const { serve } = require("./serve.cjs");

async function workload(mode) {
  const api = await import("/pkg/counter.js");
  await api.default();
  const mount = document.getElementById("counter");
  const app = api.mount_history("counter");
  const tick = () => new Promise(requestAnimationFrame);
  await tick();

  if (mode === "native") {
    // Start with an identical, inert copy of the visible HTML. The reference
    // handles scrolling and page delivery directly using a nine-node window.
    const copy = [...mount.childNodes].map(node => node.cloneNode(true));
    app.free();
    mount.replaceChildren(...copy);
  }
  const list = mount.querySelector('[role="list"]');
  const older = [...mount.querySelectorAll("button")].find(b => b.textContent === "Older");

  function direct() {
    const body = list.firstElementChild;
    let first = 1_000_000;
    let start = -1;
    const pool = Array.from({ length: 9 }, () => {
      const node = document.createElement("div");
      node.setAttribute("role", "listitem");
      return node;
    });
    body.replaceChildren();
    function show(force = false) {
      const i = Math.max(0, Math.floor(list.scrollTop / 48) - 2);
      if (i === start && !force) return;
      start = i;
      const count = 1_100_000 - first;
      const end = Math.min(count, Math.floor((list.scrollTop + list.clientHeight) / 48) + 3);
      for (let index = i; index < end; index++) {
        const id = first + index;
        const cell = pool[id % pool.length];
        if (cell.dataset.key === String(id) && !force) continue;
        if (cell.dataset.key !== String(id)) {
          cell.dataset.key = String(id);
          cell.textContent = id + " · 메시지";
          if (index === i && cell !== body.firstChild) body.prepend(cell);
          else body.appendChild(cell);
        }
        cell.setAttribute("aria-setsize", count);
        cell.setAttribute("aria-posinset", index + 1);
        cell.style.cssText = "position:absolute;inset-inline:0;top:" + (index * 48) +
          "px;height:48px;overflow:hidden;display:flex;align-items:center;white-space:nowrap";
      }
    }
    show();
    list.addEventListener("scroll", () => show());
    older.addEventListener("click", () => {
      const top = list.scrollTop;
      first -= 100;
      body.style.height = (1_100_000 - first) * 48 + "px";
      list.scrollTop = top + 4800;
      show(true);
    });
  }
  if (mode === "native") direct();
  if (list.scrollHeight !== 4_800_000 || list.clientHeight !== 192 || !older)
    throw new Error("Unexpected initial list");
  let y = 50_000 * 48 + 19;
  let first = 1_000_000;
  list.scrollTop = y;
  await tick();
  await tick();
  const warmup = 32;
  const total = warmup + 192;
  const every = 8;
  const tickNs = [], updateNs = [], readyNs = [];
  let initial;
  let peak = 0;
  const ns = ms => Math.round(ms * 1e6);
  function verify(step, phase) {
    const index = Math.floor(y / 48);
    const message = first + index;
    const rect = list.getBoundingClientRect();
    const nodes = list.querySelectorAll('[role="listitem"]');
    peak = Math.max(peak, nodes.length);
    const cell = [...nodes].find(node => node.getBoundingClientRect().bottom > rect.top);
    const actual = cell?.getBoundingClientRect();
    if (list.scrollTop !== y || list.scrollHeight !== (1_100_000 - first) * 48 ||
        actual?.height !== 48 || actual.top - rect.top !== index * 48 - y ||
        cell.dataset.key !== String(message) || cell.textContent !== message + " · 메시지" ||
        +cell.getAttribute("aria-posinset") !== index + 1 ||
        +cell.getAttribute("aria-setsize") !== 1_100_000 - first) {
      throw new Error(`${phase} ${step}, expected ${message} at ${y}, got ${cell?.textContent} at ${list.scrollTop}`);
    }
  }
  for (let i = 0; i <= total; i++) {
    const time = await tick();
    verify(i, "settled");
    if (i === warmup) initial = time;
    if (i >= warmup) tickNs.push(ns(time - initial));
    if (i === total) break;
    const dy = i < warmup + 96 ? 16 : -16;
    y += dy;
    const before = performance.now();
    list.scrollTop = list.scrollTop + dy;
    if (i % every === 0) {
      older.click();
      y += 4800;
      first -= 100;
    }
    const updated = performance.now();
    list.firstElementChild.getBoundingClientRect();
    const ready = performance.now();
    if (i >= warmup) {
      updateNs.push(ns(updated - before));
      readyNs.push(ns(ready - before));
    }
    verify(i, "layout");
  }
  const width = list.clientWidth, height = list.clientHeight;
  if (mode === "rnkit") app.free();
  return { mode, platform: "web", count: 1_100_000 - first, verified: total, warmup, every,
    row: 48, page: 100, width, height, peak,
    updateNs, readyNs, elapsedNs: tickNs.pop(), tickNs };
}

async function measure(url, name, mode) {
  const browser = await require("playwright")[name].launch();
  try {
    const page = await browser.newPage({ viewport: { width: 400, height: 680 }, deviceScaleFactor: 2 });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.route("**/main.js", route => route.fulfill({ contentType: "text/javascript", body: "" }));
    await page.goto(url);
    let timer;
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error("History trial stalled")), 45_000);
    });
    const result = await Promise.race([page.evaluate(workload, mode), timeout])
      .finally(() => clearTimeout(timer));
    assert.deepEqual(errors, []);
    return { browser: name, version: browser.version(), ...result };
  } finally {
    await browser.close();
  }
}

async function main() {
  const [name = "chromium", count = "6"] = process.argv.slice(2);
  assert.ok(["chromium", "webkit", "firefox"].includes(name));
  const pairs = Number(count);
  assert.ok(Number.isSafeInteger(pairs) && pairs > 0);
  const { server, url } = await serve();
  try {
    for (let i = 0; i < pairs; i++) {
      for (const mode of i % 2 === 0 ? ["native", "rnkit"] : ["rnkit", "native"]) {
        const data = await measure(url, name, mode);
        console.log("TRIAL " + JSON.stringify(data));
      }
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
