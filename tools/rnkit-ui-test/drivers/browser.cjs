// A separate browser context exercises the shipped site through its DOM.
const fs = require("node:fs");
const { createRequire } = require("node:module");
const path = require("node:path");
const [engine, url, scenario, output] = process.argv.slice(2);
const local = createRequire(path.join(process.cwd(), "package.json"));
const { steps } = JSON.parse(fs.readFileSync(scenario, "utf8"));

// Read both elements in a single browser task. Coordinates are CSS pixels.
// Resolve test IDs as data, including IDs containing selector punctuation.
function distance(nodes, step) {
    const target = nodes.filter(node => node.dataset.testid === step.id);
    const anchor = step.id === step.value ? target :
        nodes.filter(node => node.dataset.testid === step.value);
    if (target.length > 1 || anchor.length > 1)
        return {matches:Math.max(target.length, anchor.length)};
    if (!target.length || !anchor.length) return {matches:0};
    const a = anchor[0].getBoundingClientRect();
    const b = target === anchor ? a : target[0].getBoundingClientRect();
    const edges = ["left", "top", "right", "bottom"];
    return {matches:1, actual:b[edges[step.measure.to]] - a[edges[step.measure.from]]};
}

async function run() {
    const playwright = local("playwright");
    const browser = await playwright[engine].launch();
    let completed = 0;
    const version = browser.version();
    const measured = [];
    const reply = (code, matches) => ({code, matches, completed, version, measured});
    try {
        const page = await browser.newPage();
        let crashed = false;
        page.on("pageerror", () => { crashed = true; });
        page.on("crash", () => { crashed = true; });
        const response = await page.goto(url, {waitUntil:"domcontentloaded", timeout:30000});
        if (!response?.ok()) return reply("APP_ERROR");
        for (const step of steps) {
            let matches;
            const end = Date.now() + 10000;
            if (step.action === "snapshot") {
                if (crashed || page.isClosed() || new URL(page.url()).origin !== new URL(url).origin)
                    return reply("APP_ERROR");
                await page.evaluate(async () => {
                    await document.fonts.ready;
                    await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
                });
                let subject = page;
                if (step.id !== undefined) {
                    subject = page.getByTestId(step.id).filter({visible:true});
                    try { await subject.first().waitFor({timeout:10000}); }
                    catch { return reply("MISSING", 0); }
                    const matches = await subject.count();
                    if (matches !== 1) return reply(matches ? "AMBIGUOUS" : "MISSING", matches);
                }
                const png = await subject.screenshot({type:"png", caret:"hide", timeout:10000});
                if (crashed || page.isClosed() || new URL(page.url()).origin !== new URL(url).origin)
                    return reply("APP_ERROR");
                fs.writeFileSync(path.join(path.dirname(output), "capture-" + completed + ".png"), png, {flag:"wx"});
                completed++;
                continue;
            }
            if (step.measure) {
                const all = page.locator("[data-testid]").filter({visible:true});
                while (true) {
                    if (crashed || page.isClosed()) return reply("APP_ERROR");
                    const {matches, actual} = await all.evaluateAll(distance, step);
                    if (matches > 1) return reply("AMBIGUOUS", matches);
                    const passed = matches && Math.abs(actual - step.measure.expected) <= step.measure.tolerance;
                    if (passed || Date.now() >= end) {
                        if (!matches) return reply("MISSING", matches);
                        measured.push(actual);
                        if (!passed) return reply("LAYOUT", matches);
                        break;
                    }
                    await page.waitForTimeout(35);
                }
                completed++;
                continue;
            }
            const field = ["fill", "value", "focused", "unfocused", "submit"].includes(step.action);
            let found;
            if (step.action === "scroll") found = page.getByTestId(step.id);
            else if (field) found = page.locator('input:not([type]), input[type="text"], textarea');
            else if (step.action === "text") found = page.getByText(step.value, {exact:true});
            else found = page.getByRole("button", {name:step.value, exact:true});
            if (step.id !== undefined && step.action !== "scroll") found = found.and(page.getByTestId(step.id));
            found = found.filter({visible:true});
            while (true) {
                if (crashed || page.isClosed()) return reply("APP_ERROR");
                matches = await found.count();
                if (matches > 1) return reply("AMBIGUOUS", matches);
                if (matches === 1) {
                    if (step.action === "text") break;
                    if (step.action === "scroll") {
                        try {
                            const result = await found.evaluate((el, direction) => {
                                const y = direction === "up" || direction === "down";
                                const style = getComputedStyle(el);
                                const overflow = y ? style.overflowY : style.overflowX;
                                if (!["scroll", "auto", "overlay"].includes(overflow)) return "UNSUPPORTED";
                                const amount = (y ? el.clientHeight : el.clientWidth) *
                                    (direction === "up" || direction === "left" ? -1 : 1);
                                el.scrollBy({behavior:"instant", left:y ? 0 : amount, top:y ? amount : 0});
                                return "OK";
                            }, step.value, {timeout:Math.max(1, end - Date.now())});
                            if (result !== "OK") return reply(result, matches);
                        } catch { return reply("ACTION", matches); }
                        break;
                    }
                    if (step.action === "submit") {
                        if (await found.evaluate(el => el === el.ownerDocument.activeElement)) {
                            try { await found.press("Enter", {timeout:Math.max(1, end - Date.now())}); }
                            catch { return reply("ACTION", matches); }
                            break;
                        }
                    } else if (step.action === "fill") {
                        try {
                            if (step.value.includes("\n") && !await found.evaluate(el => el.tagName === "TEXTAREA"))
                                return reply("UNSUPPORTED", matches);
                            await found.fill(step.value, {timeout:Math.max(1, end - Date.now())});
                        } catch { return reply("ACTION", matches); }
                        break;
                    } else if (step.action === "press") {
                        // The locator checks actionability before dispatch. Do not
                        // repeat a click after an unknown outcome.
                        try { await found.click({timeout:Math.max(1, end - Date.now())}); }
                        catch { return reply("ACTION", matches); }
                        break;
                    } else if (step.action === "value") {
                        if (await found.inputValue({timeout:1000}) === step.value) break;
                    } else if (step.action === "focused" || step.action === "unfocused") {
                        const focused = await found.evaluate(el => el === el.ownerDocument.activeElement);
                        if (focused === (step.action === "focused")) break;
                    } else if (await found.isEnabled({timeout:1000}) === (step.action === "enabled")) break;
                }
                if (Date.now() >= end) return reply(matches ? "STATE" : "MISSING", matches);
                await page.waitForTimeout(35);
            }
            completed++;
        }
        return reply(crashed ? "APP_ERROR" : "OK");
    } finally {
        await browser.close();
    }
}
run().then(result => fs.writeFileSync(output, JSON.stringify(result), {flag:"wx"}))
    .catch(error => { console.error(error.message); process.exitCode=1; });
