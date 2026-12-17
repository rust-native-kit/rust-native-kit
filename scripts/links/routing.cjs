// Run against a fresh "rnkit init --example routing" site, in dev and release.
const assert = require("node:assert/strict");
const { test } = require("node:test");

test("the generated router owns one browser history across navigation and reload", async t => {
  const origin = new URL(process.env.RNKIT_PREVIEW);
  assert.equal(origin.hostname, "127.0.0.1");
  const browser = await require("playwright")[process.env.RNKIT_BROWSER || "chromium"].launch();
  t.after(() => browser.close());
  const page = await browser.newPage();
  page.setDefaultTimeout(10000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", m => {
    if (m.type() === "error") errors.push(m.text());
  });
  const press = label => page.getByRole("button", { name: label, exact: true }).click();
  const count = () => page.evaluate(() => history.length);
  const suffix = "?edition=2#notes";
  const url = path => new URL(path + suffix, origin).href;
  async function at(path, text) {
    await page.waitForURL(url(path));
    await page.getByText(text, { exact: true }).waitFor();
  }
  const library = () => at("/library", "Weekend reading");
  const story = () => at("/library/river", "A walk along the river");
  await page.goto(url("/"));
  await library();
  const first = await count();
  await press("Read story");
  await story();
  assert.equal(await count(), first + 1);
  await page.goBack();
  await library();
  await page.goForward();
  await story();
  await press("Saved");
  await at("/saved", "The reading list is empty");
  await press("Library");
  await story();
  assert.equal(await count(), first + 1);
  await page.reload();
  await story();
  await press("Finish reading");
  await library();
  await press("Read story");
  await story();
  await press("Finish reading");
  await library();
  await page.goForward();
  await story();
  const fresh = await browser.newPage();
  await fresh.goto(url("/library/river"));
  await fresh.getByText("A walk along the river", { exact: true }).waitFor();
  await fresh.getByRole("button", { name: "Finish reading" }).click();
  await fresh.waitForURL(url("/library"));
  for (const path of ["/library/unknown", "/library/%2F", "/library/%ZZ"]) {
    await page.goto(url(path));
    await library();
  }
  assert.deepEqual(errors, []);
});
