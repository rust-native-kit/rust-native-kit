// Exercise Cargo resolution, the native JS adapter, lifecycle and incremental removal.
const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const { readFileSync, existsSync, writeFileSync, renameSync, realpathSync } = require("node:fs");
const { resolve, join } = require("node:path");
const assert = require("node:assert/strict");
const cli = resolve(process.env.RNKIT);
const root = resolve(process.env.RNKIT_APP);
const out = join(root, "target/rnkit/web/debug");

async function test(enabled) {
  const edit = enabled && process.env.RNKIT_FIXTURE;
  const args = [edit ? "dev" : "run", "--target", "web", "--locked", "--no-open"];
  if (enabled) args.push("--features", "observer");
  const p = spawn(cli, args, { cwd: root });
  const finished = new Promise((resolve) => p.once("exit", resolve));
  let browser;
  try {
    const url = await new Promise((resolve, reject) => {
      let log = "";
      const timer = setTimeout(() => reject(new Error("timeout " + log.slice(-1200))), 200000);
      const data = chunk => {
        log += chunk;
        const match = log.match(/Local (http:\/\/127\.0\.0\.1:\d+\/)/);
        if (match) { clearTimeout(timer); resolve(match[1]); }
      };
      p.on("error", error => { clearTimeout(timer); reject(error); });
      p.stdout.on("data", data);
      p.stderr.on("data", data);
      finished.then(() => { clearTimeout(timer); reject(new Error(log.slice(-1200))); });
    });
    const plan = JSON.parse(readFileSync(join(out, "extensions.json")));
    assert.deepEqual(plan.installed.map(e => e.id), enabled ? ["dev.rnkit.observer"] : []);
    assert.equal(existsSync(join(out, "site/extensions.json")), false);
    for (const file of ["register.js", "src/dev.rnkit.observer/observer.js", "src/dev.rnkit.observer/label.mjs"]) {
      assert.equal(existsSync(join(out, "site/rnkit-extensions", file)), enabled);
      assert.equal((await fetch(url + "rnkit-extensions/" + file)).status, enabled ? 200 : 404);
    }
    browser = await chromium.launch();
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto(url);
    const status = () => page.locator("#app").getAttribute("data-extension");
    await page.getByText("Next page", { exact: true }).click({ timeout: 5000 });
    await page.getByText(/^2 \/ \d+$/).waitFor({ timeout: 5000 });
    const expected = enabled ? "rnkit.observer" : null;
    assert.equal(await status(), expected);
    if (edit) {
      const fixture = realpathSync(edit);
      assert.equal(require("node:path").dirname(fixture), realpathSync("target"));
      assert.match(require("node:path").basename(fixture), /^observer\.[a-zA-Z0-9]+$/);
      const file = join(fixture, "label.mjs");
      const original = readFileSync(file, "utf8");
      assert.equal(original, readFileSync("tools/rnkit-build/tests/fixtures/observer/label.mjs", "utf8"));
      for (const label of ["rnkit.updated", "rnkit.observer"]) {
        writeFileSync(file + ".tmp", original.replace("rnkit.observer", label));
        renameSync(file + ".tmp", file);
        await page.locator('#app[data-extension="' + label + '"]').waitFor({ state: "attached", timeout: 45000 });
        await page.getByText("Next page", { exact: true }).waitFor({ timeout: 10000 });
      }
    }
    const hide = persisted => page.evaluate(persisted => {
      window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted }));
    }, persisted);
    await hide(true);
    assert.equal(await status(), expected);
    await hide(false);
    assert.equal(await status(), null);
    assert.deepEqual(errors, []);
    console.log("extension, input and cleanup OK", { enabled });
  } finally {
    if (browser) await browser.close();
    if (p.exitCode === null) p.kill("SIGINT");
    const exit = await Promise.race([finished,
      new Promise(r => setTimeout(() => r(null), 5000).unref())]);
    if (exit === null) p.kill("SIGKILL");
    if (exit !== 0) process.exitCode = 1;
  }
}

(async () => {
  await test(true);
  await test(false);
})().catch(error => { console.error(error); process.exitCode = 1; });
