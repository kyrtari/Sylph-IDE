// Run the Windows Release binary against a private profile and an empty project.
import assert from "node:assert/strict";
import { mkdtemp, mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { runDesktop, openProject } from "./desktop.mjs";

const root = await mkdtemp(resolve("src-tauri/target/pty-"));
const project = join(root, "shell sample");
await mkdir(project);
const profile = join(root,"profile");
await runDesktop(profile, async (page, close) => {
  const button = name => page.getByRole("button", {name,exact:true}).first();
  const launch = page.getByRole("button",{name:/启动 PowerShell/});
  const press = key => page.keyboard.press(key);
  const type = async text => {
    await page.keyboard.type(text,{delay:8});
    await press("Enter");
  };
  const wait = (s, timeout=15000) => page.waitForFunction(text =>
    document.querySelector(".xterm-rows")?.textContent.includes(text),s,{timeout});
  await openProject(page, profile, project);
  await page.locator(".project").getByText("shell sample",{exact:true}).waitFor();
  await press("Control+`");
  await launch.click();
  await button("暂不信任").click();
  assert(!await button("结束终端").isVisible());
  await launch.click();
  await button("信任并继续").click();
  await wait("shell sample>");
  await type("Start-Sleep 20");
  await delay(600);
  await press("Control+c");
  await delay(400);
  await type("6*177");
  await wait("1062",6000);
  await page.getByTitle("移至右侧").click();
  await page.locator(".docked .xterm").waitFor();
  await page.locator(".xterm-helper-textarea").focus();
  await type("7*179");
  await wait("1253",6000);
  await page.getByTitle("移至底部").click();
  await wait("1253");
  await press("Control+`");
  await button("结束终端").waitFor({state:"hidden"});
  await press("Control+`");
  await button("结束终端").waitFor();
  await wait("1062");
  await page.setViewportSize({width:960,height:660});
  await page.locator(".xterm-helper-textarea").focus();
  await type("exit");
  await launch.waitFor();
  await launch.click();
  await wait("shell sample>");
  await button("结束终端").click();
  await launch.waitFor();
  console.log("PASS PowerShell trust, cwd, Ctrl+C, dock, hide, resize, exit and restart");
  close();
});
