// Launch only the local Windows test build, with a private, temporary WebView2 profile.
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { once } from "node:events";
import { rm, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { chromium } from "playwright";

// Native folder pickers cannot be driven through CDP; the test queues the next picked path in its profile.
export async function pickFolder(profile, path) {
  const queue = join(profile, "pick-path.txt");
  if (path) await writeFile(queue, path, "utf8");
  else await rm(queue, { force: true });
}

export async function openProject(page, profile, path) {
  await pickFolder(profile, path);
  await page.keyboard.press("Control+k");
  await page.keyboard.press("Control+o");
}

export async function runDesktop(profile, run, executable = "src-tauri/target/release/sylph-ide.exe", legacy = false, extraEnv = {}) {
const server = createServer().listen(0, "127.0.0.1");
await once(server, "listening");
const port = server.address().port;
await new Promise(done => server.close(done));
const endpoint = "http://127.0.0.1:" + port;
const started = performance.now();
const child = spawn(resolve(executable), [], {
  windowsHide: true,
  env: {
    ...process.env,
    ...extraEnv,
    SYLPH_TEST_ROOT: profile,
    // P5.1 release fixtures predate SYLPH_TEST_ROOT.
    WEBVIEW2_USER_DATA_FOLDER: legacy ? profile : undefined,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-address=127.0.0.1 --remote-debugging-port=" + port,
  },
});
const exited = once(child, "exit");
function requestClose() {
  assert.equal(child.exitCode, null);
  const sent = execFileSync("powershell.exe", [
    "-NoProfile", "-Command", "(Get-Process -Id " + child.pid + ").CloseMainWindow()",
  ], { windowsHide: true, encoding: "utf8" });
  assert.equal(sent.trim(), "True");
}
let browser;
try {
  let ready = false;
  for (let attempt = 0; attempt < 80; attempt++) {
    await delay(200);
    assert.equal(child.exitCode, null);
    const targets = await fetch(endpoint + "/json/list").then(r => r.json()).catch(() => []);
    if (targets.some(t => t.url.startsWith("http://tauri.localhost/"))) {ready = true;break;}
  }
  assert(ready,"Release WebView failed to start");
  browser = await chromium.connectOverCDP(endpoint, { timeout: 5000 });
  const page = browser.contexts()[0].pages()[0] ?? await browser.contexts()[0].waitForEvent("page", {timeout:6000});
  await page.waitForURL("http://tauri.localhost/**",{timeout:10000});
  page.setDefaultTimeout(9000);
  page.on("pageerror", console.error);
  await page.getByText(/Rust 核心 v\d/).first().waitFor();
  try {
    await run(page,requestClose,child.pid,started);
  } catch(error) {
    await page.screenshot({path:resolve("src-tauri/target/failed-workspace.png")}).catch(()=>{});
    console.error((await page.locator("body").innerText().catch(()=>"")).slice(-550));
    throw error;
  }
  const result = await Promise.race([exited, delay(5000, [], {ref:false})]);
  assert.equal(result[0], 0);
  // Let the WebView2 browser release this profile before the next real process starts.
  await delay(1800);
} finally {
  await browser?.close();
  if (child.exitCode === null) child.kill();
  await exited;
}
}
