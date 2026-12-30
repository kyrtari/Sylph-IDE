// Disposable Cortex-M3 fixture. Only read tool paths from the selected cache.
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:net";
import { mkdtemp, readFile, mkdir, writeFile, cp, appendFile } from "node:fs/promises";
import { join, resolve, dirname, delimiter } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { runDesktop } from "./desktop.mjs";

const [cache,gdb,qemu] = process.argv.slice(2);
assert(cache && gdb && qemu, "Pass CMakeCache.txt, ARM GDB and qemu-system-arm executable paths");
const raw=await readFile(cache,"utf8");
const entry=name=>raw.match(new RegExp("^"+name+":[^=]+=(.+)$","m"))[1].trim();
const python=entry("WEST_PYTHON");
const input={source:entry("ZEPHYR_BASE"),workspace:entry("WEST_TOPDIR"),python,
  venv:dirname(dirname(python)),west:join(dirname(python),"west.exe"),sdk:entry("ZEPHYR_SDK_INSTALL_DIR"),
  cmake:entry("CMAKE_COMMAND"),ninja:entry("CMAKE_MAKE_PROGRAM"),gdb};
const root=await mkdtemp(resolve("target/p7-"));
const project=join(root,"sample"), profile=join(root,"profile");
console.log(root);
await cp("samples/hello_sylph",project,{recursive:true});
await appendFile(join(project,"prj.conf"),"\nCONFIG_DEBUG_OPTIMIZATIONS=y\n");
const config={name:"Debug",env:"test",board:"qemu_cortex_m3",app:".",dir:"build/qemu"};
const settings={builds:{projects:{[project]:{active:config.name,configs:[config]}}},
  environments:{active:"test",profiles:[{name:"test",input}]}};
await mkdir(join(profile,".sylph"),{recursive:true});
await writeFile(join(profile,".sylph/settings.json"),JSON.stringify({version:1,settings}));
const build=join(project,config.dir);
execFileSync(input.west,["build","-b",config.board,"-d",build,project,"--","-DCMAKE_MAKE_PROGRAM:FILEPATH="+input.ninja],
  {cwd:input.workspace,windowsHide:true,timeout:180000,stdio:["ignore","ignore","inherit"],
    env:{...process.env,ZEPHYR_BASE:input.source,ZEPHYR_SDK_INSTALL_DIR:input.sdk,ZEPHYR_TOOLCHAIN_VARIANT:"zephyr",
      VIRTUAL_ENV:input.venv,PATH:[dirname(python),dirname(input.cmake),dirname(input.ninja),process.env.PATH].join(delimiter)}});
console.log("PASS Zephyr qemu_cortex_m3 build");
async function freePort() {
  const server=createServer().listen(0,"127.0.0.1");
  await once(server,"listening");
  const port=server.address().port;
  await new Promise(done=>server.close(done));
  return port;
}
const port=await freePort();
let machine;
async function launch() {
  machine=spawn(qemu,["-M","lm3s6965evb","-cpu","cortex-m3","-nographic","-monitor","none","-serial","none",
    "-kernel",join(build,"zephyr/zephyr.elf"),"-S","-gdb","tcp:127.0.0.1:"+port],
    {windowsHide:true,stdio:["ignore","ignore","inherit"]});
  await once(machine,"spawn");
  await delay(400);
  assert.equal(machine.exitCode,null);
}
async function shutdown() {
  if (machine && machine.exitCode===null && !machine.signalCode) {
    const exit=once(machine,"exit");
    machine.kill();
    await exit;
  }
}
try {
  await runDesktop(profile,async(page,close)=>{
    const press=key=>page.keyboard.press(key);
    const button=name=>page.getByRole("button",{name,exact:true}).first();
    const panel=page.locator(".debug-panel");
    const row=text=>page.locator("aside button.item").filter({hasText:text}).first();
    await press("Control+k");await press("Control+o");
    await page.getByRole("textbox",{name:"打开工程"}).fill(project);
    await button("打开").click();
    await row("src").click();
    await row("main.c").dblclick();
    await page.locator(".view-lines").filter({hasText:"Heartbeat"}).waitFor();
    await press("Control+Home");
    for (let i=1;i<16;i++) await press("ArrowDown");
    await press("F9");
    await page.locator(".sylph-breakpoint").first().waitFor();
    await press("Control+Shift+d");
    const field=page.getByLabel("调试端口");
    await field.fill("65536");
    await press("F5");
    await panel.getByText(/65535/).first().waitFor();
    await field.fill(String(port));
    await button("连接调试").click();
    await button("暂不信任").click();
    assert(await button("连接调试").isVisible());
    await button("连接调试").click();
    await button("信任并继续").click();
    await panel.getByText(/无法连接本机 GDB Server/).first().waitFor({timeout:20000});
    assert(!(await panel.innerText()).includes("\uFFFD"));
    await button("连接调试").waitFor({timeout:20000});
    console.log("PASS closed port recovery", (await panel.innerText()).slice(0,230));
    await launch();
    await press("F5");
    await panel.locator(".bound").first().waitFor();
    assert(await button("构建").isDisabled());
    await press("F5");
    await panel.getByText(/命中断点/).first().waitFor();
    await panel.getByText(/\bpc\b/).first().waitFor();
    await page.locator(".sylph-execution").first().waitFor();
    assert.match(await panel.innerText(),/\bmain\b/);
    console.log("PASS breakpoint, stack, registers", (await panel.innerText()).slice(0,360));
    await page.screenshot({path:join(root,"stopped.png")});
    await press("F11");
    await panel.locator(".frame").filter({hasText:"printk"}).first().waitFor();
    await press("Shift+F11");
    await panel.getByText(/已跳出函数/).first().waitFor();
    await panel.locator(".frame").filter({hasText:"main.c"}).first().waitFor();
    console.log("PASS step into printk, finish back to main");
    await press("F10");
    await panel.getByText(/单步完成/).first().waitFor();
    await button("删除断点").click();
    await panel.locator(".bound").waitFor({state:"detached"});
    await press("F5");
    await panel.locator(".state").filter({hasText:"运行中"}).waitFor();
    await press("F6");
    await panel.locator(".state").filter({hasText:"已暂停"}).waitFor();
    await panel.getByText(/\bpc\b/).first().waitFor();
    await press("Shift+F5");
    await button("连接调试").waitFor();
    assert(await button("构建").isEnabled());
    console.log("PASS step, remove, pause and detach");
    await press("F5");
    await panel.getByText(/\bpc\b/).first().waitFor();
    await press("F5");
    await panel.locator(".state").filter({hasText:"运行中"}).waitFor();
    await shutdown();
    await button("连接调试").waitFor();
    assert.match(await panel.innerText(),/中断|退出|关闭/);
    await launch();
    await press("F5");
    await panel.getByText(/\bpc\b/).first().waitFor();
    await press("Control+k");await press("f");
    await page.getByText("未打开工程",{exact:true}).first().waitFor();
    await press("Control+Shift+d");
    await button("连接调试").waitFor();
    console.log("PASS server loss, reconnect and project close");
    close();
  });
} finally { await shutdown(); }
