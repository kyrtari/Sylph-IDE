// Verify local settings with a private WebView2 profile and no toolchain or hardware.
import assert from "node:assert/strict";
import { mkdtemp, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";

const root = await mkdtemp(resolve("src-tauri/target/log-settings-"));
const profile = join(root, "profile");
const custom = join(root, "中文 日志", "Sylph");
const settings = async run => runDesktop(profile, async (page, close) => {
  await page.keyboard.press("Control+,");
  const path = page.getByLabel("日志保存目录");
  await path.waitFor();
  const button = name => page.getByRole("button", {name, exact:true});
  const status = page.locator("fieldset").filter({has:path}).getByRole("status");
  await run({page,path,button,status});
  close();
});

await settings(async ({page,path,button,status}) => {
  await path.fill(custom);
  await button("保存日志目录").click();
  await status.getByText("目录已保存").waitFor();
  assert.deepEqual(await readdir(custom), []);
  await page.screenshot({path:join(root, "settings.png")});
  await path.fill("relative/logs");
  await path.press("Enter");
  await status.getByText(/绝对路径/).waitFor();
  await path.fill(resolve("package.json"));
  await button("保存日志目录").click();
  await status.getByText(/无法创建日志目录/).waitFor();
});

await settings(async ({page,path,button,status}) => {
  await page.waitForFunction(expected => document.querySelector("#task-log-path")?.value === expected, custom);
  await button("恢复默认日志目录").click();
  await status.getByText("已恢复默认目录").waitFor();
  assert.equal(await path.inputValue(), "");
  assert.equal(await path.getAttribute("placeholder"), join(profile,"log"));
});
console.log("PASS custom log path, invalid path protection, restart and reset", root);
