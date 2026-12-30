// Exercise an isolated unbuilt fixture, then read the selected MiniECU isolation copy.
// All edits remain in Monaco. No external tools, source writes or hardware.
import assert from "node:assert/strict";
import {mkdtemp, mkdir, readFile, writeFile} from "node:fs/promises";
import {join, resolve} from "node:path";
import {runDesktop} from "./desktop.mjs";

const [projectArg,dir]=process.argv.slice(2);
assert(projectArg && dir,"Pass the isolated MiniECU root and build directory");
const project=resolve(projectArg);
const cmake=await readFile(join(project,dir,"CMakeCache.txt"),"utf8");
const source=cmake.match(/^ZEPHYR_BASE:[^=]+=(.+)$/m)[1].trim();
const root=await mkdtemp(resolve("src-tauri/target/completion-"));
console.log(root);
const profile=join(root,"profile");
const fixture=join(root,"offline");
const app="firmware/ecu_a";
const config={name:"Selected",env:"test",board:"nucleo_g474re",app,dir};
const settings={
  builds:{projects:{[project]:{active:"Selected",configs:[config,{...config,name:"Wrong",board:"other_board"}]}}},
  environments:{active:"test",profiles:[{name:"test",input:{source}}]},
};
await mkdir(join(profile,".sylph"),{recursive:true});
await writeFile(join(profile,".sylph/settings.json"),JSON.stringify({version:1,settings}));
await mkdir(fixture);
await writeFile(join(fixture,"Kconfig.demo"),'config APP_FEATURE\n    bool "Test"\n    default y\n');
await writeFile(join(fixture,"settings.cmake"),'set(APP_BOARD test)\nmessage("board")\n');
await writeFile(join(fixture,"app.conf"),"CONFIG_PRINTK=y\n");
const readApp=()=>Promise.all(["prj.conf","CMakeLists.txt"].map(file=>readFile(join(project,app,file),"utf8")));
const original=await readApp();
await runDesktop(profile,async(page,close)=>{
  const key=k=>page.keyboard.press(k);
  const button=name=>page.getByRole("button",{name,exact:true}).first();
  const openProject=async path=>{
    await key("Control+k");await key("Control+o");
    await page.getByRole("textbox",{name:"打开工程"}).fill(path);
    await button("打开").click();
  };
  const open=async name=>{
    await page.locator("aside button.file").filter({hasText:name}).first().dblclick();
    await page.locator(".crumbs").filter({hasText:name}).waitFor();
    await page.waitForFunction(()=>new Set([...document.querySelectorAll(".view-lines span[class^=mtk]")]
      .map(el=>getComputedStyle(el).color)).size>=3);
  };
  const edit=async text=>{
    await key("Control+End");
    await page.keyboard.insertText("\n"+text);
    await key("Control+Space");
  };
  const undo=async()=>{
    await key("Escape");
    const dirty=page.locator(".tab.dirty");
    for(let n=0;n<6 && await dirty.count();n++) await key("Control+z");
    await dirty.waitFor({state:"detached"});
  };
  const item=text=>page.locator(".suggest-widget .monaco-list-row").filter({hasText:text}).first();
  const shot=name=>page.screenshot({path:join(root,name+".png")});
  await openProject(fixture);
  await open("Kconfig.demo");
  await edit("    depen");
  await item("depends on").waitFor();
  await undo();
  await edit("    depends on APP_F");
  await item("APP_FEATURE").click();
  await page.waitForFunction(()=>document.querySelector(".view-lines").textContent.replaceAll("\u00a0"," ").includes("depends on APP_FEATURE"));
  await undo();
  await open("app.conf");
  await edit("CONFIG_APP_F");
  await item("CONFIG_APP_FEATURE").waitFor();
  await undo();
  await open("settings.cmake");
  await edit("message($"+"{APP_B");
  await item("APP_BOARD").waitFor();
  await undo();
  console.log("PASS offline Kconfig, local dependencies, assignment prefix and .cmake");

  await openProject(project);
  await button("构建配置").click();
  await page.getByText("信任此工程",{exact:true}).click();
  await button("信任并继续").click();
  for(const folder of ["firmware","ecu_a"])await page.locator("aside button.item").filter({hasText:folder}).first().click();
  await open("CMakeLists.txt");
  await edit("message($"+"{CMAKE_ASM_COMPILER_A");
  await item("CMAKE_ASM_COMPILER_AR").waitFor();
  await undo();
  await edit("target_sources(app PRIVATE src/ma");
  await item("main.c").waitFor();
  await shot("cmake");
  await undo();
  await open("prj.conf");
  await edit("CONFIG_CAN_STM32_FDCAN_MAX_STD_ID_F");
  await item("CONFIG_CAN_STM32_FDCAN_MAX_STD_ID_FILTERS").waitFor();
  await undo();
  const started=Date.now();
  await edit("CONFIG_LOG_PROCESS_THREAD_STARTUP_DEL");
  await item("CONFIG_LOG_PROCESS_THREAD_STARTUP_DELAY_MS").waitFor({timeout:20000});
  console.log("PASS build cache, relative path, .config and disabled Kconfig definition",Date.now()-started,"ms");
  await shot("kconfig");
  await undo();
  await page.getByLabel("当前构建配置").selectOption("Wrong");
  await page.locator(".view-lines .view-line").first().click();
  await edit("CONFIG_CAN_STM32_FDCAN_MAX_STD_ID_F");
  await page.waitForTimeout(450);
  assert.equal(await item("CONFIG_CAN_STM32_FDCAN_MAX_STD_ID_FILTERS").count(),0);
  await undo();
  close();
});
assert.deepEqual(await readApp(),original);
console.log("PASS stale configuration cleared, source unchanged");
