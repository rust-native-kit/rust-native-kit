// Check the original DOM node, focus and accessible order after a keyed move.
// The Rust scenario also verifies layout and the per-row counter.
const assert = require("node:assert/strict");
const { createRequire } = require("node:module");
const { join } = require("node:path");
const { test } = require("node:test");

const [site, engine = "chromium"] = process.argv.slice(2);
const playwright = createRequire(join(process.cwd(), "package.json"))("playwright");
const files = new Map([
    ["/index.html", "text/html"],
    ["/pkg/app.js", "text/javascript"],
    ["/pkg/app_bg.wasm", "application/wasm"],
]);

for (const fallback of [false, true]) {
    test(`Preserve focus and row order in ${engine} (fallback=${fallback})`, async () => {
        const browser = await playwright[engine].launch();
        try {
            const page = await browser.newPage();
            page.setDefaultTimeout(8000);
            const errors = [];
            page.on("pageerror", error => errors.push(String(error)));
            if (fallback) {
                await page.addInitScript(() => {
                    Object.defineProperty(Element.prototype, "moveBefore", {value: undefined});
                });
            }
            await page.route("**/*", route => {
                const path = new URL(route.request().url()).pathname;
                const contentType = files.get(path);
                return contentType ? route.fulfill({path: join(site, path), contentType}) : route.abort();
            });
            await page.goto("http://localhost/index.html");
            const button = name => page.getByRole("button", {name, exact: true});
            const next = button("Next");
            await next.click();
            await next.click();
            for (const id of [100001, 50000]) {
                const original = await button("Row " + id).elementHandle();
                await original.focus();
                // A pointer click on Next itself would move keyboard focus.
                await next.evaluate(el => el.click());
                assert.equal(await original.evaluate(el =>
                    el.isConnected && document.activeElement === el), true);
                const rows = await page.getByRole("listitem").evaluateAll(items => items.map(el => ({
                    pos: Number(el.getAttribute("aria-posinset")),
                    count: Number(el.getAttribute("aria-setsize")),
                })));
                assert(rows.length >= 5 && rows.length <= 12, JSON.stringify(rows));
                assert(rows.every((row, index) =>
                    row.pos === rows[0].pos + index && row.count === 100003), JSON.stringify(rows));
            }
            assert.deepEqual(errors, []);
        } finally {
            await browser.close();
        }
    });
}
