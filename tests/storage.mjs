// Real WebView2 profiles, with an isolated predecessor and no access to the installed profile.
import assert from "node:assert/strict";
import { mkdtemp, readFile, mkdir, writeFile, rename, copyFile, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";
import { spawn, execFileSync } from "node:child_process";
import { once } from "node:events";
import { setTimeout as delay } from "node:timers/promises";

const root=await mkdtemp(resolve("src-tauri/target/storage-"));
console.log(root);
const original=join(root,"v6");
const profile=join(root,"v61");
const legacy=join(profile,"legacy");
const file=join(profile,".sylph","settings.json");
const read=async()=>JSON.parse(await readFile(file,"utf8"));
const custom=join(root,"中文 缓存");
const log=join(root,"my log");
const exe=resolve("src-tauri/target/release/sylph-ide.exe");
const appearance={dark:false,fontSize:18,numbers:true,wrap:false,highlight:true};
await mkdir(profile);
await mkdir(log);
await writeFile(join(log,"history.log"),"keep");
await runDesktop(original,async(page,close)=>{
  await page.evaluate(({appearance,log})=>{
    localStorage.setItem("sylph.appearance.v1",JSON.stringify(appearance));
    localStorage.setItem("sylph.taskLogDirectory.v1",log);
    localStorage.setItem("sylph.developerTools.v1",'["outline"]');
  },{appearance,log});
  close();
});
await rename(join(original,"roming","Sylph-WebView2"),legacy);
// The migration and main windows have separate WebView2 processes. Do not share a CDP port.
const child=spawn(exe,[],{env:{...process.env,SYLPH_TEST_ROOT:profile,WEBVIEW2_USER_DATA_FOLDER:undefined},windowsHide:true});
const exit=once(child,"exit");
try {
  let opened=false;
  for(let n=0;n<30 && !opened;n++){
    await delay(400);
    if(child.exitCode!==null)break;
    const result=execFileSync("powershell.exe",["-NoProfile","-Command",
      "$p=Get-Process -Id "+child.pid+"; if($p.MainWindowHandle){$p.CloseMainWindow()}"],{encoding:"utf8",windowsHide:true});
    opened=result.trim()==="True";
  }
  assert(opened,"migration failed to open the workbench");
  assert.equal((await Promise.race([exit,delay(7000,[],{ref:false})]))[0],0);
}finally{
  if(child.exitCode===null)child.kill();
  await exit;
}
await delay(1800);
assert.deepEqual((await read()).settings.appearance,appearance);
assert.equal((await read()).settings.taskLogDirectory,log);
assert.deepEqual((await read()).settings.developerTools,["outline"]);
assert((await stat(join(legacy,"EBWebView/Default/Local Storage"))).isDirectory());
console.log("PASS migration, original profile retained");
await runDesktop(profile,async(page,close)=>{
  await page.keyboard.press("Control+,");
  const stepFont = async target => {
    const value = page.locator(".pg-step-val");
    const decrease = page.getByRole("button", { name: "减小字号" });
    const increase = page.getByRole("button", { name: "增大字号" });
    for (let i = 0; i < 12; i++) {
      const current = Number(await value.innerText());
      if (current === target) return;
      await (current < target ? increase : decrease).click();
    }
    assert.fail("font size not reached: " + target);
  };
  await stepFont(16);
  await page.getByRole("button", { name: /Sylph 深色/ }).click();
  const path=page.locator("#cache-path");
  assert.equal(await path.getAttribute("placeholder"),join(profile,"roming"));
  await path.fill("relative");
  await path.press("Enter");
  await page.getByText(/请输入绝对路径/).waitFor();
  await path.fill(custom);
  await page.getByRole("button",{name:"保存缓存目录",exact:true}).click();
  await page.getByText(/索引目录已更新/).waitFor();
  await page.screenshot({path:join(root,"settings.png")});
  await page.getByText("清理缓存",{exact:true}).click();
  await page.getByText(/浏览数据已保留/).waitFor();
  close();
});
assert.equal((await read()).settings.cacheDirectory,custom);
await writeFile(join(custom,"keep.idx"),"keep");
await rename(join(profile,"roming"),join(profile,"old-cache"));
await runDesktop(profile,async(page,close)=>{
  assert.equal(await page.locator("html").getAttribute("data-theme"),"dark");
  await page.keyboard.press("Control+,");
  assert.equal(await page.locator(".pg-step-val").innerText(),"16");
  assert.equal(await page.locator("#task-log-path").inputValue(),log);
  assert.equal(await page.locator("#cache-path").inputValue(),custom);
  assert((await stat(join(custom,"Sylph-WebView2","EBWebView"))).isDirectory());
  await page.getByText("清理缓存",{exact:true}).click();
  await page.getByText(/已清理索引并请求 WebView2/).waitFor();
  await page.getByRole("button",{name:"恢复默认缓存目录",exact:true}).click();
  await page.getByText(/索引目录已更新/).waitFor();
  close();
});
assert.equal((await read()).settings.cacheDirectory,null);
assert.equal(await readFile(join(custom,"keep.idx"),"utf8"),"keep");
assert.equal(await readFile(join(log,"history.log"),"utf8"),"keep");
console.log("PASS migration once, JSON preferences, custom cache, safe clear and reset");
// Use the real executable-relative resolver from an unrelated cwd.
const deployed=join(root,"Sylph IDE");
const copied=join(deployed,"sylph-ide.exe");
await mkdir(join(deployed,".sylph"),{recursive:true});
await copyFile(exe,copied);
await copyFile(file,join(deployed,".sylph","settings.json"));
await runDesktop(undefined,async(page,close)=>{
  await page.keyboard.press("Control+,");
  assert.equal(await page.locator("#task-log-path").getAttribute("placeholder"),join(deployed,"log"));
  assert((await stat(join(deployed,"roming/Sylph-WebView2/EBWebView"))).isDirectory());
  const current=join(deployed,".sylph/settings.json");
  await page.getByText("恢复默认目录",{exact:true}).click();
  await page.getByText("已恢复默认目录",{exact:true}).waitFor();
  assert((await stat(join(deployed,"log"))).isDirectory());
  const invalid="{damaged";
  await writeFile(current,invalid);
  for (let size = Number(await page.locator(".pg-step-val").innerText()); size < 19; size++) {
    await page.getByRole("button", { name: "增大字号" }).click();
  }
  assert.equal(await page.locator(".pg-step-val").innerText(), "19");
  await page.getByRole("alert").filter({hasText:"配置保存失败"}).waitFor();
  assert.equal(await readFile(current,"utf8"),invalid);
  close();
},copied);
console.log("PASS executable-relative paths, external config damage is not overwritten");
