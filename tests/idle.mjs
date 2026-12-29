// Windows x64 Release. Only the copied sample and a private WebView2 profile are used.
import { cp, mkdtemp } from "node:fs/promises";
import { join, resolve } from "node:path";
import { execFileSync } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";
import { runDesktop } from "./desktop.mjs";

const root = await mkdtemp(resolve("src-tauri/target/idle-"));
const project = join(root, "hello_sylph");
await cp("samples/hello_sylph", project, {recursive:true});
console.log("Idle samples:", root);
await runDesktop(join(root, "profile"), async (page, close, pid) => {
  await page.setViewportSize({width:1240, height:800});
  await page.keyboard.press("Control+k");
  await page.keyboard.press("Control+o");
  await page.getByRole("textbox", {name:"打开工程"}).fill(project);
  await page.getByRole("button", {name:"打开",exact:true}).click();
  await page.getByLabel("当前构建配置").waitFor();
  const row = name => page.locator("aside button.item").filter({hasText:name});
  await row("prj.conf").dblclick();
  await page.locator(".view-lines").first().waitFor();
  await row("src").click();
  await row("main.c").dblclick();
  await page.locator(".view-lines").filter({hasText:"Heartbeat"}).first().waitFor();
  await page.screenshot({path:join(root, "idle.png")});
  await delay(30000);
  console.log(execFileSync("powershell.exe", ["-NoProfile","-File","tests/idle.ps1",
    String(pid),join(root, "idle.csv")], {encoding:"utf8",windowsHide:true,timeout:90000}));
  close();
});
