import assert from "node:assert/strict";

const inspect = page => page.evaluate(async () => (await import("/tests/inspect.mjs")).stats());

export async function verifyModels(page, count) {
  const state = await inspect(page);
  assert.equal(state.models.length, count);
  assert.equal(state.editors, count ? 1 : 0);
}

export async function documents(page, dev) {
  const press = key => page.keyboard.press(key);
  const row = name => page.locator("button.file").filter({ hasText: name });
  const tab = name => page.locator(".tabs .tab").filter({ hasText: name });
  const previews = page.locator(".tabs .preview");
  const modified = page.locator(".tabs .dirty");
  const rendered = async text => page.waitForFunction(t =>
    document.querySelector(".view-lines")?.textContent.includes(t), text);
  const main = row("main.c");
  const conf = row("prj.conf");
  const cmake = row("CMakeLists.txt");

  await main.click();
  await rendered("Heartbeat");
  await previews.getByText("main.c", { exact: false }).waitFor();
  await conf.click();
  await rendered("CONFIG_");
  assert.equal(await tab("main.c").count(), 0);
  assert.equal(await previews.count(), 1);
  if (dev) await verifyModels(page, 1);
  await tab("prj.conf").locator(".name").dblclick();
  assert.equal(await previews.count(), 0);
  await main.dblclick();
  await rendered("Heartbeat");
  assert.equal(await previews.count(), 0);
  await cmake.click();
  await previews.waitFor();
  await press("Control+k");
  await press("Enter");
  await previews.waitFor({ state: "detached" });
  assert.equal(await page.locator(".tabs .tab").count(), 3);
  if (dev) await verifyModels(page, 3);
  await press("Control+w");
  await press("Control+w");
  await press("Control+w");
  if (dev) await verifyModels(page, 0);
  console.log("PASS single preview slot, tree and tab double click, keep shortcut");

  await main.click();
  await rendered("Heartbeat");
  await press("Control+Home");
  await page.keyboard.type("alpha");
  await modified.waitFor();
  assert.equal(await previews.count(), 0);
  await conf.click();
  await rendered("CONFIG_");
  await press("Control+Home");
  await page.keyboard.type("beta");
  await rendered("beta");
  assert.equal(await modified.count(), 2);
  await press("Control+z");
  await previews.waitFor({state:"detached"});
  assert.equal(await modified.count(), 1);
  await press("Control+PageUp");
  await rendered("alpha");
  await page.locator("footer").getByText("行 1，列 6", {exact:true}).waitFor();
  await press("Control+z");
  assert.equal(await modified.count(), 0);
  await press("Control+PageDown");
  await press("Control+y");
  await rendered("beta");
  await press("Control+PageUp");
  await press("Control+y");
  await rendered("alpha");
  await tab("prj.conf").locator(".close").click();
  const prompt = page.getByRole("dialog");
  await prompt.getByText("放弃 prj.conf 的修改？").waitFor();
  await press("Escape");
  await prompt.waitFor({state:"detached"});
  await rendered("alpha");
  assert.equal(await modified.count(), 2);
  await tab("prj.conf").locator(".name").click({button:"middle"});
  await prompt.getByRole("button", {name:"放弃修改"}).click();
  await tab("prj.conf").waitFor({state:"detached"});
  await rendered("alpha");
  await press("Control+w");
  await prompt.getByRole("button", {name:"放弃修改"}).click();
  await tab("main.c").waitFor({state:"detached"});
  if (dev) await verifyModels(page, 0);
  console.log("PASS auto keep, independent undo/redo and cursor, dirty background close and cancel");
}

export async function largeDocuments(page) {
  const open = name => page.locator("button.file").filter({ hasText: name }).click();
  // Serve generated text at the Vite raw-import boundary, never touching sample files.
  const fixture = /\/samples\/hello_sylph\/src\/main\.c\?.*raw/;
  const line = "int value = 123;\n";
  const bytes = 2 * 1024 * 1024;
  const block = line.repeat(Math.floor(bytes / line.length)).padEnd(bytes);
  for (const [source, simplified] of [
    [block.slice(0, bytes / 2), false],
    [block, true],
    [("中".repeat(100) + "\n").repeat(7000), true],
    ["x".repeat(19999), false],
    ["x".repeat(20000), true],
  ]) {
    await page.route(fixture, route => route.fulfill({
      contentType: "application/javascript", body: "export default " + JSON.stringify(source),
    }));
    await page.reload();
    await open("main.c");
    await page.locator(".view-lines .view-line").first().waitFor();
    const state = await inspect(page);
    assert(state.first.startsWith(source.slice(0, 5)));
    assert.equal(state.language, simplified ? "plaintext" : "c");
    assert.equal(state.folding, !simplified);
    assert.equal(await page.getByText("简化模式").count(), Number(simplified));
    await page.keyboard.press("Control+End");
    await page.keyboard.type("x");
    await page.locator(".tab.dirty").waitFor();
    const before = await inspect(page);
    await open("prj.conf");
    await page.locator(".view-lines").getByText("CONFIG_",{exact:false}).first().waitFor();
    const other = await inspect(page);
    assert.equal(other.language, "kconfig");
    assert.equal(other.folding, true);
    await page.keyboard.press("Control+PageUp");
    const after = await inspect(page);
    assert.deepEqual(after.position, before.position);
    assert.equal(after.top, before.top);
    await page.keyboard.press("Control+z");
    await page.locator(".tab.dirty").waitFor({state:"detached"});
    await page.unroute(fixture);
  }
  console.log("PASS large file and long line simplification, editing, scroll and normal settings restoration");
}
