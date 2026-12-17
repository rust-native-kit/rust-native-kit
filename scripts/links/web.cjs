// Against the generated Route Book preview. Pass the URL printed by rnkit run.
const assert = require("node:assert/strict");
const { test } = require("node:test");

test("fresh CLI application opens a deep path, reloads and follows history", async t => {
  const origin = new URL(process.env.RNKIT_PREVIEW);
  assert.equal(origin.hostname, "127.0.0.1");
  const browser = await require("playwright")[process.env.RNKIT_BROWSER || "chromium"].launch();
  t.after(() => browser.close());
  const page = await browser.newPage();
  page.setDefaultTimeout(5000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  async function at(path, title) {
    await page.waitForURL(new URL(path, origin).href);
    await page.getByText(title, { exact: true }).waitFor();
  }
  const press = name => page.getByRole("button", {name, exact: true}).click();
  const photo = "/diary/42/봄";
  await page.goto(new URL(photo, origin).href);
  await at(photo, "봄 산책");
  await page.reload();
  await at(photo, "봄 산책");
  await press("Close photo");
  await at("/diary/42", "Entry 42");
  await press("Close entry");
  await at("/diary", "Diary list");
  await page.getByPlaceholder("Draft").fill("메모");
  await press("Open entry");
  await press("See photo");
  await at(photo, "봄 산책");
  await page.goBack();
  await at("/diary/42", "Entry 42");
  await page.goBack();
  await at("/diary", "Diary list");
  assert.equal(await page.getByPlaceholder("Draft").inputValue(), "메모");
  await page.goForward();
  await at("/diary/42", "Entry 42");
  await press("Chat");
  await at("/chat", "Chat list");
  await press("Diary");
  await at("/diary/42", "Entry 42");
  const missing = await page.request.get(new URL("/missing.js", origin).href);
  assert.equal(missing.status(), 404);
  assert.deepEqual(errors, []);
});
