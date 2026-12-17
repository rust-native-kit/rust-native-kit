// Exercise the real release Wasm against an app root and an external page.
// Set RNKIT_BROWSER to chromium (default), firefox or webkit.
const assert = require("node:assert/strict");
const { before, after, test } = require("node:test");
const { once } = require("node:events");
const { readFile } = require("node:fs/promises");
const { createServer } = require("node:http");
const { join } = require("node:path");
const site = process.env.RNKIT_HISTORY_SITE || join(__dirname, "../../../../target/counter-web");
const engine = process.env.RNKIT_BROWSER || "chromium";
let browser, origin;

const files = new Map([
  ["/main.js", ["main.js", "text/javascript"]],
  ["/pkg/counter.js", ["pkg/counter.js", "text/javascript"]],
  ["/pkg/counter_bg.wasm", ["pkg/counter_bg.wasm", "application/wasm"]],
]);
const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  try {
    if (pathname === "/outside") {
      return response.writeHead(200, { "Content-Type": "text/html" }).end("<p>Outside</p>");
    }
    if (files.has(pathname)) {
      const [name, mime] = files.get(pathname);
      const data = await readFile(join(site, name));
      return response.writeHead(200, { "Content-Type": mime }).end(data);
    }
    if (request.headers.accept?.includes("text/html")) {
      // Path routing requires a document fallback and a stable asset base.
      const html = (await readFile(join(site, "index.html"), "utf8"))
        .replace("<head>", '<head><base href="/">');
      return response.writeHead(200, { "Content-Type": "text/html" }).end(html);
    }
    response.writeHead(404).end();
  } catch (error) {
    response.writeHead(500).end(String(error));
  }
});

before(async () => {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  origin = "http://127.0.0.1:" + server.address().port;
  browser = await require("playwright")[engine].launch();
});
after(async () => {
  await browser?.close();
  server.closeAllConnections();
  server.close();
});

const diary = "/diary", entry = "/diary/42", photo = entry + "/봄", chat = "/chat";
const screens = new Map([[diary, "Diary list"], [entry, "Entry 42"], [photo, "봄 산책"], [chat, "Chat list"]]);
for (const history of ["single", "details"]) {
  for (const address of ["fragment", "path"]) {
    const label = [engine, history, address].join(" ");
    const url = path => {
      const query = "?history=" + history + "&address=" + address + "&keep=yes";
      const target = address === "path" ? path + query + "#section" : "/app/" + query + "#" + path;
      return new URL(target, origin).href;
    };
    async function setup(t) {
      const page = await browser.newPage();
      page.setDefaultTimeout(4800);
      const errors = [];
      page.on("pageerror", e => errors.push(e.message));
      page.on("console", e => {
        if (e.type() === "error" && e.text().includes("RNKit")) errors.push(e.text());
      });
      t.after(async () => {
        await page.close();
        assert.deepEqual(errors, []);
      });
      await page.goto(origin + "/outside");
      const visit = async path => {
        await page.getByText(screens.get(path), { exact: true }).waitFor();
        await page.waitForURL(url(path));
        assert.equal(page.url(), url(path));
      };
      const press = name => page.getByRole("button", { name, exact: true }).click();
      const count = () => page.evaluate(() => window.history.length);
      return { page, visit, press, count };
    }

    test(label + " direct nested link, reload, duplicate and app Back", async t => {
      const { page, visit, press, count } = await setup(t);
      await page.goto(url(photo));
      await visit(photo);
      const n = await count();
      await page.reload();
      await visit(photo);
      await press("Open shared link");
      await press("Close photo");
      await visit(entry);
      await page.keyboard.press("Escape");
      await visit(diary);
      assert.equal(await count(), n);
      await page.goBack();
      await page.getByText("Outside").waitFor();
      await page.goForward();
      await visit(diary);
    });

    test(label + " traverse details, maintain draft and switch tab", async t => {
      const { page, visit, press, count } = await setup(t);
      await page.goto(url(diary));
      await visit(diary);
      const n = await count();
      await page.getByPlaceholder("Draft").fill("오늘");
      await press("Open entry");
      await visit(entry);
      await press("See photo");
      await visit(photo);
      assert.equal(await count(), n + (history === "details" ? 2 : 0));
      if (history === "details") {
        await page.goBack();
        await visit(entry);
        await page.goBack();
        await visit(diary);
        assert.equal(await page.getByPlaceholder("Draft").inputValue(), "오늘");
        await page.goForward();
        await visit(entry);
        await page.goForward();
        await visit(photo);
        assert.equal(await count(), n + 2);
      }
      await press("Close photo");
      await visit(entry);
      if (history === "details") {
        await page.goForward();
        await visit(photo);
        await page.goBack();
        await visit(entry);
      }
      await press("Chat");
      await visit(chat);
      await press("Diary");
      await visit(entry);
      await press("Chat");
      await visit(chat);
      await page.goBack();
      if (history === "details") {
        await visit(diary);
        assert.equal(await page.getByPlaceholder("Draft").inputValue(), "오늘");
      } else {
        await page.getByText("Outside").waitFor();
      }
      await page.goForward();
      await visit(chat);
    });

    if (history === "details") {
      test(label + " handle consecutive Back actions before the first popstate", async t => {
        const { page, visit, press } = await setup(t);
        await page.goto(url(diary));
        await visit(diary);
        await press("Open entry");
        await visit(entry);
        await press("See photo");
        await visit(photo);
        await page.evaluate(() => {
          for (const title of ["Close photo", "Close entry"]) {
            const button = [...document.querySelectorAll("button")].find(b => b.textContent === title);
            if (!button || button.closest("[hidden]")) throw Error("Missing " + title);
            button.click();
          }
        });
        await visit(diary);
        await page.goForward();
        await visit(entry);
        await page.goForward();
        await visit(photo);
      });
    }

    test(label + " reject unknown or malformed paths and release listeners", async t => {
      const { page, visit, press } = await setup(t);
      for (const raw of ["/diary%2F42", "/bad%EF", "/restricted"]) {
        await page.goto(url(raw));
        await visit(diary);
      }
      await press("Open shared link");
      await visit(photo);
      const result = await page.evaluate(async () => {
        const { mount_routes } = await import("/pkg/counter.js");
        window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false }));
        const root = document.getElementById("counter");
        const released = root.childElementCount === 0;
        const app = mount_routes("counter", true, true);
        app.free();
        window.dispatchEvent(new PopStateEvent("popstate"));
        return [released, root.childElementCount];
      });
      assert.deepEqual(result, [true, 0]);
    });
  }
}
