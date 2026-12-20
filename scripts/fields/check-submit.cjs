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

async function openNotes(page) {
    page.setDefaultTimeout(8000);
    const errors = [];
    page.on("pageerror", error => errors.push(String(error)));
    await page.route("**/*", route => {
        const path = new URL(route.request().url()).pathname;
        const contentType = files.get(path);
        return contentType ? route.fulfill({path: join(site, path), contentType}) : route.abort();
    });
    await page.goto("http://localhost/index.html");
    return errors;
}

test(`Outside taps release only the old editor in ${engine}`, async () => {
    const browser = await playwright[engine].launch();
    try {
        for (const hasTouch of [false, true]) {
            const page = await browser.newPage({hasTouch, viewport: {width: 390, height: 780}});
            const errors = await openNotes(page);
            const title = page.locator("input");
            const note = page.locator("textarea");
            const click = item => hasTouch ? item.tap() : item.click();
            const focused = item => item.evaluate(el => el === el.ownerDocument.activeElement);
            await title.fill("한글");
            await click(title);
            assert.equal(await focused(title), true);
            await click(note);
            assert.equal(await focused(note), true);
            await click(page.getByText("Draft", {exact: true}));
            assert.equal(await focused(note), false);
            assert.equal(await title.inputValue(), "한글");
            await click(title);
            await click(page.getByRole("button", {name: "Save"}));
            await page.getByText("Saved · 한글", {exact: true}).waitFor();
            assert.equal(await focused(title), false);
            assert.deepEqual(errors, []);
            await page.close();
        }
    } finally {
        await browser.close();
    }
});

test(`Return during composition and key repeat in ${engine}`, async () => {
    const browser = await playwright[engine].launch();
    try {
        const page = await browser.newPage();
        const errors = await openNotes(page);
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
