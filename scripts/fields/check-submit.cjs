// Exercise key events that programmatic text replacement cannot reproduce.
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

test(`Return during composition and key repeat in ${engine}`, async () => {
    const browser = await playwright[engine].launch();
    try {
        const page = await browser.newPage();
        page.setDefaultTimeout(8000);
        const errors = [];
        page.on("pageerror", error => errors.push(String(error)));
        await page.route("**/*", route => {
            const path = new URL(route.request().url()).pathname;
            const contentType = files.get(path);
            return contentType ? route.fulfill({path: join(site, path), contentType}) : route.abort();
        });
        await page.goto("http://localhost/index.html");
        const field = page.locator("input");
        await field.fill("한");
        await page.getByText("Title · 1", {exact: true}).waitFor();
        const accepted = await field.evaluate(el => {
            const key = (options = {}) => el.dispatchEvent(new KeyboardEvent("keydown", {
                bubbles: true, cancelable: true, key: "Enter", ...options
            }));
            el.dispatchEvent(new CompositionEvent("compositionstart", {bubbles: true}));
            el.value = "한글";
            el.dispatchEvent(new InputEvent("input", {bubbles: true, isComposing: true}));
            const results = [key(), key({isComposing: true})];
            el.dispatchEvent(new CompositionEvent("compositionend", {bubbles: true, data: "글"}));
            results.push(key({isComposing: true}), key({keyCode: 229}), key({repeat: true}));
            return results;
        });
        assert.deepEqual(accepted, [true, true, true, true, false]);
        await page.getByText("Title · 2", {exact: true}).waitFor();
        await page.getByText("Draft", {exact: true}).waitFor();
        await field.press("Enter");
        await page.getByText("Sent 1 · 한글", {exact: true}).waitFor();
        assert.equal(await field.inputValue(), "");
        const note = page.locator("textarea");
        await note.fill("One");
        await note.press("End");
        await note.press("Enter");
        await note.press("T");
        assert.equal(await note.inputValue(), "One\nT");
        await page.getByText("Sent 1 · 한글", {exact: true}).waitFor();
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
});
