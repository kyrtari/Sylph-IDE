import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";
const target = resolve("src-tauri/target");
const profile = await mkdtemp(resolve(target, "test-window-"));
try {
  await runDesktop(profile,async (page, requestClose)=>{
  const open = name => page.locator("button.file").filter({ hasText: name }).click();
  const lines = page.locator(".view-lines");
  await open("main.c");
  await lines.getByText("Heartbeat", {exact:false}).first().waitFor();
  await page.keyboard.type("firstEdit");
  await open("prj.conf");
  await lines.getByText("CONFIG_", {exact:false}).first().waitFor();
  await page.keyboard.type("secondEdit");
  await open("CMakeLists.txt");
  await page.locator(".tab.preview").waitFor();
  assert.equal(await page.locator(".tab.dirty").count(), 2);
  assert.equal(await page.getByText("窗口关闭保护初始化失败", {exact:false}).count(), 0);
  await page.getByTitle("关闭窗口",{exact:true}).click();
  const prompt = page.getByRole("dialog");
  await prompt.getByText("main.c、prj.conf").waitFor();
  await prompt.getByRole("button", {name:"取消"}).click();
  await prompt.waitFor({state:"detached"});
  await open("main.c");
  await lines.getByText("firstEdit", {exact:false}).first().waitFor();
  await open("prj.conf");
  await lines.getByText("secondEdit", {exact:false}).first().waitFor();
  console.log("PASS native window close cancelled, both edits retained");
  requestClose();
  await prompt.getByRole("button", {name:"放弃并退出"}).click();
  });
  console.log("PASS native window closed after explicit discard");
} finally {
  assert.equal(dirname(profile), target);
  await rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 150 });
}
