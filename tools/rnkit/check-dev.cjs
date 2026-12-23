const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const fs = require("node:fs"),
  path = require("node:path"),
  assert = require("node:assert/strict");
const cli = path.resolve(process.env.RNKIT);
const root = fs.realpathSync(process.env.RNKIT_APP);
// check-build.sh owns and deletes this fresh project. Never edit a developer app.
assert.equal(path.dirname(root), fs.realpathSync("target"));
assert.match(path.basename(root), /^reader\.[a-zA-Z0-9]+$/);
const file = path.join(root, "src/screens/reader.rs");
const original = fs.readFileSync(file, "utf8");
assert.equal(
  original,
  fs.readFileSync("tools/rnkit-build/templates/src/screens/reader.rs", "utf8"),
);
const edited = original.replace('button("Next page")', 'button("Keep reading")');
assert.notEqual(edited, original);
const delay = (t) => new Promise((r) => setTimeout(r, t));
const { execFileSync } = require("node:child_process");
function inspect(query, ...flags) {
  const output = execFileSync(cli, ["inspect", "--target", "web", "--json", query, ...flags], {
    cwd: root,
    timeout: 10000,
    encoding: "utf8",
  });
  assert.doesNotMatch(output, /Previous page|Next page|C:\\|\/Users\/|\/home\//);
  const response = JSON.parse(output);
  assert.equal(response.jsonrpc, "2.0");
  return response.result;
}
async function inspectStart(page) {
  await page.waitForFunction(() => typeof globalThis.__rnkitInspect === "function");
  const session = inspect("session");
  assert.equal(session.platform, "web");
  const run = ["--run", session.run];
  const { windows } = inspect("windows", ...run);
  assert.equal(windows.length, 1);
  const window = ["--window", String(windows[0].window)];
  const tree = inspect("tree", ...run, ...window);
  assert.equal(tree.nodes.length, 6);
  const title = tree.nodes.find(n => n.kind === "text");
  assert.equal(title.source.file, "src/screens/reader.rs");
  assert.equal(title.source.line, 11);
  assert.deepEqual(tree.nodes.filter(n => n.kind === "button").map(n => n.native), ["button", "button"]);
  const selection = [...run, ...window, "--view", String(title.id)];
  const view = inspect("view", ...selection);
  assert(view.owner.component.endsWith("::reader"));
  const { bindings } = inspect("dependencies", ...selection);
  assert.equal(bindings[0].property, "text");
  assert.equal(bindings[0].dependencies, 1);
  assert.equal(bindings[0].reads[0].source.line, 9);
  assert(inspect("start", ...run, "--duration-ms", "60000").profile.active);
  return { run, window, selection, title, binding: bindings[0].id };
}
function inspectEnd({ run, title, binding }) {
  const { profile } = inspect("stop", ...run);
  const counts = profile.counts;
  assert.equal(counts.writes, 1);
  assert.equal(counts.builds + counts.created + counts.removed, 0);
  assert.equal(counts.calculations, 3);
  assert.equal(counts.applied, 2);
  assert.equal(counts.unchanged, 1);
  const { events, gap } = inspect("trace", ...run);
  assert.equal(gap, null);
  const press = events.find(event => event.input === "press");
  assert(press);
  assert(events.some(event => event.stage === "apply" && event.action === press.seq &&
    event.view === title.id && event.binding === binding));
  console.log("reader inspector OK", counts);
}
async function test(dev) {
  const logs = [];
  const name = dev ? "dev" : "run";
  const p = spawn(cli, [name, "--target", "web", "--locked", "--no-open"], {
    cwd: root,
    env: process.env,
  });
  const log = (x) => {
    logs.push(x.toString());
  };
  p.stdout.on("data", log);
  p.stderr.on("data", log);
  const finished = new Promise((resolve) =>
    p.once("exit", (code, signal) => resolve([code, signal])),
  );
  p.on("error", (e) => logs.push(e.message));
  const wait = async (regex, limit = 200000) => {
    const start = Date.now();
    while (Date.now() - start < limit) {
      const match = logs.join("").match(regex);
      if (match) return match;
      if (p.exitCode !== null || !p.pid) break;
      await delay(85);
    }
    throw Error("Timeout " + regex + " " + logs.join("").slice(-500));
  };
  // Literals are patched. Other edits replace the screen in the running app.
  const count = (words) => logs.join("").split(words).length - 1;
  const PATCHED = "Patched web in ", RELOADED = "Hot reloaded web in ";
  const reach = async (words, number) => {
    const start = Date.now();
    while (count(words) < number) {
      if (p.exitCode !== null || Date.now() - start > 60000)
        throw Error(`Missing ${words}#${number} ` + logs.join("").slice(-900));
      await delay(85);
    }
  };
  let browser;
  try {
    const url = (await wait(/Local (http:\/\/127\.0\.0\.1:\d+\/)/))[1];
    console.log(name, url);
    const html = await (await fetch(url)).text();
    assert.equal(html.includes("__rnkit/follow.js"), dev);
    assert.equal((await fetch(url + "Cargo.toml")).status, 404);
    assert.equal(
      (await fetch(url + "pkg/app_bg.wasm", { method: "HEAD" })).headers.get(
        "content-type",
      ),
      "application/wasm",
    );
    assert.equal(
      (await fetch(url + "pkg/app.js", { method: "POST" })).status,
      405,
    );
    browser = await chromium.launch({ headless: true });
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.setDefaultTimeout(11000);
    page.on("console", (e) => {
      if (e.type() === "error") console.log(e.text().slice(0, 240));
    });
    await page.goto(url);
    const next = page.getByRole("button", { name: "Next page" });
    await next.waitFor();
    assert.equal(await page.evaluate(() => typeof globalThis.__rnkitInspect), dev ? "function" : "undefined");
    const profile = dev ? await inspectStart(page) : null;
    // The browser collects a module after the CLI has published it.
    if (dev) await page.evaluate(() => {
      const apply = globalThis.__rnkitApply;
      globalThis.__rnkitTestModules = 0;
      globalThis.__rnkitApply = (update) => {
        const accepted = apply(update);
        if (accepted && update.startsWith("RNKVM1:")) globalThis.__rnkitTestModules++;
        return accepted;
      };
    });
    const reloaded = async (number) => {
      await reach(RELOADED, number);
      await page.waitForFunction((n) => globalThis.__rnkitTestModules >= n, number);
      await page.evaluate(() => new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done))));
    };
    await next.click();
    await page.getByText("2 / 12").waitFor();
    if (dev) {
      inspectEnd(profile);
      await require('./check-stdio.cjs')(cli, root, profile);
      await require('./check-devtools.cjs')(cli, root, browser, page);
      const button = await next.elementHandle();
      assert.equal(
        await page.evaluate(() => typeof globalThis.__rnkitApply),
        "function",
      );
      fs.writeFileSync(file, original + "\nfn unfinished(\n");
      await wait(/Waiting for the next edit/);
      await page.getByRole("status").waitFor();
      await next.click();
      await page.getByText("3 / 12", { exact: true }).waitFor();
      console.log("Compiler error, old window still interactive");
      fs.writeFileSync(file + ".tmp", edited);
      fs.renameSync(file + ".tmp", file);
      await reach(PATCHED, 1);
      await page.getByRole("button", { name: "Keep reading" }).waitFor();
      await page.getByRole("status").waitFor({ state: "detached" });
      assert.equal(await button.textContent(), "Keep reading");
      await button.click();
      await page.getByText("4 / 12", { exact: true }).waitFor();
      const other = await browser.newPage();
      await other.goto(url);
      await other
        .getByRole("button", { name: "Keep reading" })
        .waitFor({ timeout: 6500 });
      await other.getByText("1 / 12", { exact: true }).waitFor();
      fs.writeFileSync(file, original);
      await reach(PATCHED, 2);
      await next.waitFor();
      assert.equal(await button.textContent(), "Next page");
      await other
        .getByRole("button", { name: "Next page" })
        .waitFor({ timeout: 6500 });
      const selected = inspect("view", ...profile.selection);
      assert.equal(selected.node.id, profile.title.id);
      await other.close();
      await button.click();
      await page.getByText("5 / 12", { exact: true }).waitFor();
      console.log(
        "Patched, opened a second tab and reverted on the same control",
      );
      fs.writeFileSync(
        file,
        original.replace("page.get(), 1)", "page.get(), 2)"),
      );
      await reloaded(1);
      // The new behavior runs on the page that was open.
      await page.getByText("5 / 12", { exact: true }).waitFor();
      await next.click();
      await page.getByText("7 / 12", { exact: true }).waitFor();
      fs.writeFileSync(file, original);
      await reloaded(2);
      await page.getByText("7 / 12", { exact: true }).waitFor();
      await next.click();
      await page.getByText("8 / 12", { exact: true }).waitFor();
      await delay(900);
      assert.equal(count(RELOADED), 2);
      // Start a real browser IME composition, change only presentation
      // literals, and keep both native focus and the uncommitted range.
      const draft = `
        #[screen]
        pub fn reader()->impl View {
            let draft=state(String::new);
            col!{
                text("첫 문장").font_size(16).foreground(Color::rgb(22,42,81)),
                text_field().value(draft),
                text(move||format!("입력 · {}",draft.get())),
            }.gap(4).padding(6).radius(9).background(Color::rgb(239,243,254))
        }`;
      fs.writeFileSync(file, "use rust_native::prelude::*;\n" + draft);
      await reloaded(3);
      const editor = page.getByRole("textbox");
      await editor.focus();
      const input = await editor.elementHandle();
      const ime = await page.context().newCDPSession(page);
      await input.evaluate((el) => {
        el.addEventListener(
          "compositionend",
          () => (el.dataset.ended = "true"),
        );
      });
      await ime.send("Input.insertText", { text: "오늘 " });
      await ime.send("Input.imeSetComposition", {
        text: "ㅎ",
        selectionStart: 1,
        selectionEnd: 1,
      });
      const selection = () =>
        input.evaluate((el) => [
          el === document.activeElement,
          el.value,
          el.selectionStart,
          el.selectionEnd,
          el.dataset.ended || null,
        ]);
      const before = await selection();
      assert.equal(before[1], "오늘 ㅎ");
      const style = draft
        .replace("첫 문장", "제목을 바꾼 문장")
        .replace("16)", "24)")
        .replace("22,42,81", "26,87,62")
        .replace(
          ".gap(4).padding(6).radius(9)",
          ".gap(11).padding(14).radius(18)",
        )
        .replace("239,243,254", "241,249,243");
      fs.writeFileSync(file, "use rust_native::prelude::*;\n" + style);
      await page.getByText("제목을 바꾼 문장").waitFor();
      const settings = await page
        .getByText("제목을 바꾼 문장")
        .evaluate((el) => {
          const parent = getComputedStyle(el.parentElement);
          const label = getComputedStyle(el);
          return [
            label.color,
            label.fontSize,
            parent.gap,
            parent.paddingLeft,
            parent.borderTopLeftRadius,
            parent.backgroundColor,
          ];
        });
      assert.deepEqual(settings, [
        "rgb(26, 87, 62)",
        "24px",
        "11px",
        "14px",
        "18px",
        "rgb(241, 249, 243)",
      ]);
      assert.deepEqual(await selection(), before);
      await ime.send("Input.imeSetComposition", {
        text: "한",
        selectionStart: 1,
        selectionEnd: 1,
      });
      await ime.send("Input.insertText", { text: "한글" });
      await page.getByText("입력 · 오늘 한글", { exact: true }).waitFor();
      assert.equal((await selection())[4], "true");
      await ime.detach();
      assert.equal(count(RELOADED), 3);
      console.log(
        "Patched while composing Korean, committed once on the original input",
      );
      const saved = original.replace(
        "let page = state(|| 1_u32);",
        'let page = rust_native::dev::state("reader.page", 1, || 1_u32);',
      );
      assert.notEqual(saved, original);
      fs.writeFileSync(file, saved);
      await reloaded(4);
      await page.getByText("1 / 12", { exact: true }).waitFor();
      await next.click();
      await next.click();
      await page.getByText("3 / 12", { exact: true }).waitFor();
      await page.evaluate(() => (globalThis.__rnkitTestBefore = true));
      const double = saved.replace("page.get(), 1)", "page.get(), 2)");
      fs.writeFileSync(file, double);
      await reloaded(5);
      assert.equal(await page.evaluate(() => globalThis.__rnkitTestBefore), true);
      await page.getByText("3 / 12", { exact: true }).waitFor();
      await next.click();
      await page.getByText("5 / 12", { exact: true }).waitFor();
      fs.writeFileSync(
        file,
        double.replace('"reader.page", 1', '"reader.page", 2'),
      );
      await reloaded(6);
      await page.getByText("1 / 12", { exact: true }).waitFor();
      assert.equal(
        await page.evaluate(() => sessionStorage.getItem("rnkit-dev:restart")),
        null,
      );
      console.log(
        "Reloaded button behavior in place, kept page 3, reset on schema change",
      );
      assert.equal(count("Could not update preview"), 1);
      assert.equal(count("Build or launch failed"), 0);
      assert.equal(count("Ready web #"), 1);
      assert(
        !fs
          .readFileSync(
            path.join(root, "target/rnkit/web/debug/site/index.html"),
            "utf8",
          )
          .includes("__rnkit"),
      );
    }
    if (!dev)
      assert.equal(
        await page.evaluate(() => typeof globalThis.__rnkitApply),
        "undefined",
      );
    assert.deepEqual(errors, []);
    console.log(name, "app OK");
  } finally {
    if (browser) await browser.close();
    if (p.exitCode === null) p.kill("SIGINT");
    const exit = await Promise.race([
      finished,
      new Promise((resolve) => setTimeout(() => resolve(null), 4500).unref()),
    ]);
    if (!exit) p.kill("SIGKILL");
    if (dev && fs.readFileSync(file, "utf8") !== original)
      fs.writeFileSync(file, original);
    console.log("closed", exit);
    if (!exit || exit[0] !== 0) process.exitCode = 1;
  }
}
(async () => {
  await test(false);
  await test(true);
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
