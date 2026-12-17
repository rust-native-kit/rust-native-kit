// Only edit a disposable app containing the byte-for-byte notes fixture.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { test } = require("node:test");

test("the web VM keeps a draft and the current detail during code edits", async t => {
  const origin = new URL(process.env.RNKIT_PREVIEW);
  assert.equal(origin.hostname, "127.0.0.1");
  const source = path.resolve(process.env.RNKIT_NOTES_APP, "src/screens/story.rs");
  const original = fs.readFileSync(path.join(__dirname, "notes.rs"), "utf8");
  let expected = original;
  function edit(next) {
    assert.equal(fs.readFileSync(source, "utf8"), expected, "the temporary screen changed");
    assert.notEqual(next, expected);
    fs.writeFileSync(source, next);
    expected = next;
  }
  assert.equal(fs.readFileSync(source, "utf8"), original, "use the notes fixture");
  const browser = await require("playwright")[process.env.RNKIT_BROWSER || "chromium"].launch();
  t.after(() => browser.close());
  t.after(() => { if (expected !== original) edit(original); });
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  page.setDefaultTimeout(15000);
  const press = name => page.getByRole("button", { name, exact: true }).click();
  const at = path => page.waitForURL(new URL(path, origin).href);
  await page.goto(origin.href);
  await at("/library");
  await press("Read story");
  await at("/library/river");
  const field = page.getByPlaceholder("Reading note");
  await field.fill("기록 42");
  await press("Options");
  const modal = page.getByText("Reading options", { exact: true });
  await modal.waitFor();
  await press("Done");
  await modal.waitFor({ state: "hidden" });
  const offset = y => page.getByText("Part one", { exact: true }).evaluate((node, y) => {
    while (node && node.scrollHeight <= node.clientHeight) node = node.parentElement;
    if (!node) throw new Error("missing story scroll view");
    if (y !== undefined) node.scrollTop = y;
    return node.scrollTop;
  }, y);
  assert.equal(await offset(105), 105);
  const entries = await page.evaluate(() => {
    window.storyDocument = true;
    return history.length;
  });
  async function retained() {
    assert.deepEqual(await page.evaluate(() => [window.storyDocument, history.length, location.pathname]),
      [true, entries, "/library/river"]);
    assert.equal(await field.inputValue(), "기록 42");
    assert.equal(await offset(), 105);
  }
  await retained();
  edit(original.replace("old bridge.", "old bridge today."));
  await page.getByText("The path starts at the old bridge today.", { exact: true }).waitFor();
  await retained();
  edit(original.replace('button("Options")',
    'button("Inserted").on_press(move || draft.set("Added".into())),\n            button("Options")'));
  await page.getByRole("button", { name: "Inserted" }).waitFor();
  await retained();
  await press("Inserted");
  assert.equal(await field.inputValue(), "Added");
  await page.goBack();
  await at("/library");
  await page.getByText("Weekend reading").waitFor();
  await page.goForward();
  await at("/library/river");
  await field.waitFor();
  assert.deepEqual(errors, []);
});
