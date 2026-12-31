import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { chromium } from "playwright";
import { createServer, preview } from "vite";
import { documents, largeDocuments, verifyModels } from "./documents.mjs";

// Exercise the packaged web assets by default, or Vite's separate worker path in dev.
const dev = process.argv.includes("--dev");
const local = { host: "127.0.0.1", port: 0, strictPort: false };
const server = dev ? await createServer({ server: local }) : await preview({ preview: local });
let browser;
try {
  if (dev) await server.listen();
  const origin = server.resolvedUrls.local[0];
  browser = await chromium.launch({ channel: "msedge", headless: true });
  const page = await browser.newPage({ viewport: { width: 1240, height: 800 } });
  page.setDefaultTimeout(8000);
  const errors = [];
  const requests = [];
  page.on("request", r => requests.push(r.url()));
  page.on("response", r => { if (r.status() >= 400) errors.push(r.url() + " " + r.status()); });
  page.on("pageerror", e => { errors.push(e.message); console.error(e.message); });
  page.on("console", e => { if (e.type() === "warning" || e.type() === "error") console.log(e.text().slice(0, 220)); });
  const press = key => page.keyboard.press(key);
  const lines = page.locator(".monaco-editor .view-lines");
  const waitText = async text => page.waitForFunction(t =>
    document.querySelector(".monaco-editor .view-lines")?.textContent.includes(t), text);
  const open = () => page.locator("button.file").filter({ hasText: "main.c" }).click();
  const search = page.getByLabel("搜索内置示例");
  const dock = page.getByRole("complementary", { name: "开发辅助工具" });
  const cdp = await page.context().newCDPSession(page);
  // A cold Vite dev server transforms the dependency graph on first navigation.
  await page.goto(origin,dev ? {timeout:30000} : undefined);
  await page.locator(".welcome").waitFor();
  assert.equal(await dock.count(), 0);
  assert.equal(await page.locator("html").getAttribute("data-theme"),"dark");
  assert(!requests.some(url => /monaco|editor\.worker/.test(url)));
  await open();
  await waitText("Heartbeat");
  await page.locator(".view-lines .mtk1").first().waitFor();
  await page.waitForFunction(() => new Set([...document.querySelectorAll(".view-lines span[class^=mtk]")]
    .map(node => getComputedStyle(node).color)).size >= 3);
  console.log("PASS lazy loading and C syntax highlighting");
  await lines.getByText("main", {exact:true}).first().click({button:"right"});
  const menu=page.locator(".monaco-menu");
  await menu.getByText("转到定义",{exact:true}).waitFor();
  assert.match(await menu.locator(".monaco-action-bar").first().evaluate(el=>getComputedStyle(el).backgroundColor),/^rgb\(/);
  await menu.getByText("查找引用",{exact:true}).hover();
  await page.waitForTimeout(150); // Monaco ignores mouse-up during the first 100 ms.
  await menu.getByText("查找引用",{exact:true}).click();
  await page.locator(".locations").filter({hasText:"本地工程"}).waitFor();
  await page.locator(".locations .close").click();
  await lines.getByText("main", {exact:true}).first().click();
  console.log("PASS opaque context menu and unavailable navigation explanation");
  await press("Control+Home");
  await page.keyboard.type("// ");
  const compose = text => cdp.send("Input.imeSetComposition", {
    text, selectionStart: text.length, selectionEnd: text.length,
  });
  await compose("取消");
  await compose("");
  await compose("中文");
  await cdp.send("Input.insertText", { text: "中文" });
  await waitText("中文");
  assert.equal((await lines.textContent()).split("中文").length, 2);
  assert(!(await lines.textContent()).includes("取消"));
  await press("Control+z");
  await page.waitForFunction(() => !document.querySelector(".view-lines").textContent.includes("中文"));
  await press("Control+y");
  await waitText("中文");
  console.log("PASS Chromium IME cancel and commit, undo and redo");

  await press("Control+h");
  const find = page.locator(".find-widget.visible");
  await find.waitFor();
  const fields = find.locator("textarea, input[type=text]");
  await fields.first().fill("Heartbeat");
  await fields.nth(1).fill("Pulse");
  await fields.nth(1).press("Enter");
  await waitText("Pulse");
  await press("Escape");
  await press("Control+Home");
  await press("Control+Alt+ArrowDown");
  await page.keyboard.type("testmarker");
  await page.waitForFunction(() => document.querySelector(".view-lines").textContent.split("testmarker").length === 3);
  await press("Control+z");
  await press("Escape");
  await press("Control+g");
  await page.locator(".quick-input-widget input").fill(":8");
  await press("Enter");
  await page.locator("footer").getByText("行 8，").waitFor();
  console.log("PASS replace, multiple cursors, goto line");
  await press("Control+k");
  await press("z");
  await page.getByText("退出专注模式", { exact: false }).waitFor();
  await press("Escape");
  await page.locator("aside").first().waitFor();
  await press("Control+Shift+p");
  await page.getByRole("dialog", { name: "命令面板" }).waitFor();
  await press("Escape");
  console.log("PASS focus chord, Escape and command palette inside editor");

  await press("Control+,");
  await page.getByRole("heading", { name: "设置", exact: true }).waitFor();
  const lightTheme = page.getByRole("button", { name: /Sylph 浅色/ });
  const darkTheme = page.getByRole("button", { name: /Sylph 深色/ });
  await lightTheme.click();
  assert.equal(await page.locator("html").getAttribute("data-theme"),"light");
  await press("Control+w");
  await page.locator(".monaco-editor.vs").first().waitFor();
  await press("Control+,");
  await darkTheme.click();
  await press("Control+w");
  await waitText("Pulse");
  await page.locator(".monaco-editor.vs-dark").first().waitFor();
  await page.locator("footer").getByText("行 8，").waitFor();
  await page.locator("button.file").filter({ hasText: "prj.conf" }).click();
  await waitText("CONFIG_");
  await press("Control+PageUp");
  await waitText("Pulse");
  await press("Control+Shift+f");
  await search.fill("Pulse");
  await page.locator(".result").click();
  await page.locator("footer").getByText("行 16，").waitFor();
  await press("Control+s");
  await page.getByText("无法保存到磁盘", { exact: false }).waitFor();
  console.log("PASS settings, view state, tab switch, search in edited buffer, memory-only save notice");

  await press("Control+Alt+b");
  await dock.getByLabel("代码大纲").check();
  await dock.getByLabel("构建资源分析").check();
  await dock.getByText("完成").click();
  assert.equal(await dock.locator("section").count(), 2);
  await press("Control+Alt+b");
  await press("Control+w");
  await page.getByRole("button", { name: "取消" }).click();
  await waitText("Pulse");
  await press("Control+w");
  await page.getByRole("button", { name: "放弃修改" }).click();
  await press("Control+Shift+e");
  await open();
  await waitText("Heartbeat");
  assert(!(await lines.textContent()).includes("Pulse"));
  assert.equal(await lines.count(), 1);
  await press("Control+w");
  await press("Control+w");
  await documents(page, dev);
  const heap = async () => {
    await cdp.send("HeapProfiler.collectGarbage");
    return Math.round((await cdp.send("Runtime.getHeapUsage")).usedSize / 1024);
  };
  const baseline = await heap();
  for (let index = 0; index < 20; index++) {
    await open();
    await waitText("Heartbeat");
    assert.equal(await lines.count(), 1);
    if (dev) await verifyModels(page, 1);
    await press("Control+w");
    await lines.waitFor({ state: "detached" });
    if (dev) await verifyModels(page, 0);
  }
  console.log("PASS 20 open and close cycles, post-GC JS heap KiB before/after cycles", baseline, await heap());
  await open();
  await waitText("Heartbeat");
  await press("Control+k");
  await press("Enter");
  await page.locator(".tabs .preview").waitFor({state:"detached"});
  await press("Control+w");
  if (!dev) {
    const worker = (await readdir("dist/assets")).find(name => /^editor\.worker-.*\.js$/.test(name));
    assert(worker);
    const response = await page.request.get(origin + "assets/" + worker);
    assert(response.ok() && response.headers()["content-type"].includes("javascript"));
  }
  await page.reload();
  await page.locator(".welcome").waitFor();
  assert.equal(await dock.count(), 0);
  await press("Control+Alt+b");
  assert.equal(await dock.locator("section").count(), 2);
  if (dev) await largeDocuments(page);
  assert.deepEqual(errors, []);
  assert(!requests.some(url => url.startsWith("http") && !url.startsWith(origin)));
  console.log("PASS discard confirmation, reopen, tool preferences, local resources only");
} finally {
  await browser?.close();
  await server.close();
}
