// No desktop bridge or toolchain required. Inspect the real Monaco render and suggestion widget.
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { preview } from "vite";

const server=await preview({preview:{host:"127.0.0.1",port:0,strictPort:false}});
const browser=await chromium.launch({channel:"msedge",headless:true});
const page=await browser.newPage();
page.setDefaultTimeout(5500);
const errors=[];
page.on("pageerror",e=>{errors.push(e);console.error(e);});
page.on("console",m=>{if (m.type()==="error")console.error(m.text());});
const key=k=>page.keyboard.press(k);
const open=async name=>{
  await page.locator("button.file").filter({hasText:name}).dblclick();
  await page.locator(".crumbs").filter({hasText:name}).waitFor();
  await page.waitForFunction(()=>new Set([...document.querySelectorAll(".view-lines span[class^=mtk]")]
    .map(el=>getComputedStyle(el).color)).size>=3);
};
const visible=text=>page.waitForFunction(value=>document.querySelector(".view-lines")?.textContent.replaceAll("\u00a0"," ").includes(value),text);
async function edit(text) {
  await key("Escape");await key("Control+End");
  await page.keyboard.insertText("\n"+text);
}
const item=text=>page.locator(".suggest-widget .monaco-list-row").filter({hasText:text}).first();
try {
  await page.goto(server.resolvedUrls.local[0]);
  await open("CMakeLists.txt");
  await edit("target_sourc");
  await key("e");
  await item("target_sources").click();
  await visible("target_sources(app PRIVATE )");
  await edit("set(MY_LOCAL_DIR src)\nmessage("+ "$" + "{MY_LO");
  await key("Control+Space");
  await item("MY_LOCAL_DIR").click();
  await visible("message($"+"{MY_LOCAL_DIR}");
  await edit("zephyr_library_sources_ifd");
  await key("Control+Space");
  await item("zephyr_library_sources_ifdef").waitFor();
  console.log("PASS CMake highlighting, automatic snippet, local variable, Zephyr command");
  await key("Escape");
  await open("prj.conf");
  await edit("CONFIG_GPI");await key("o");
  await item("CONFIG_GPIO").click();
  await visible("CONFIG_GPIO=");
  await item("启用").waitFor();
  await key("Enter");
  await visible("CONFIG_GPIO=y");
  await edit("CONFIG_MAIN_STA=2048");
  await key("End");
  for (let n=0;n<5;n++)await key("ArrowLeft");
  await key("Control+Space");
  await item("CONFIG_MAIN_STACK_SIZE").click();
  await visible("CONFIG_MAIN_STACK_SIZE=2048");
  await edit("# CONFIG_PRI");await key("Control+Space");
  await page.waitForTimeout(300);
  assert.equal(await item("CONFIG_PRINTK").count(),0);
  assert.deepEqual(errors,[]);
  console.log("PASS prj.conf highlighting, automatic key, boolean, existing value and comment");
} catch(e) {
  console.error((await page.locator("body").innerText()).slice(-600));
  await page.screenshot({path:"src-tauri/target/failed-languages.png"});
  throw e;
} finally {await browser.close();server.httpServer.close();}
