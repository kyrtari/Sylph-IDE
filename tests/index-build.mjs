// L4. Reuse the paths in an explicitly selected build cache. Build only the bundled sample.
import assert from "node:assert/strict";
import { mkdtemp, readFile, mkdir, writeFile, readdir, stat, cp } from "node:fs/promises";
import { join, resolve, dirname } from "node:path";
import { runDesktop } from "./desktop.mjs";
import { metrics } from "./sense.mjs";

const [cmakeCache, clangd]=process.argv.slice(2);
assert(cmakeCache && clangd, "Pass a CMakeCache.txt and clangd path");
const raw=await readFile(cmakeCache,"utf8");
const entry=name=>raw.match(new RegExp("^"+name+":[^=]+=(.+)$","m"))[1].trim();
const python=entry("WEST_PYTHON");
const input={source:entry("ZEPHYR_BASE"),workspace:entry("WEST_TOPDIR"),python,
  venv:dirname(dirname(python)),west:join(dirname(python),"west.exe"),sdk:entry("ZEPHYR_SDK_INSTALL_DIR"),
  cmake:entry("CMAKE_COMMAND"),ninja:entry("CMAKE_MAKE_PROGRAM"),clangd};
const root=await mkdtemp(resolve("target/l4-"));
const project=join(root,"sample");
const profile=join(root,"profile");
console.log(root);
await cp("samples/hello_sylph",project,{recursive:true});
const configs=["nucleo_g474re","nucleo_f401re"].map((board,i)=>({name:"Build"+i,env:"test",board,app:".",dir:"build/board"+i}));
const settings={builds:{projects:{[project]:{active:"Build0",configs}}},
  environments:{active:"test",profiles:[{name:"test",input}]}};
await mkdir(join(profile,".sylph"),{recursive:true});
await writeFile(join(profile,".sylph/settings.json"),JSON.stringify({version:1,settings}));
const cache=join(profile,"roming","Sylph-Sense");
async function snapshot(){
  const files=(await readdir(cache,{recursive:true})).filter(p=>p.endsWith(".idx"));
  const entries=await Promise.all(files.map(async p=>[p,await stat(join(cache,p))]));
  console.log("shards",entries.length,entries.reduce((n,[,s])=>n+s.size,0),"bytes");
  return new Map(entries.map(([p,s])=>[p,s.mtimeMs]));
}
await runDesktop(profile,async(page,close,pid)=>{
  const press=key=>page.keyboard.press(key);
  const button=name=>page.getByRole("button",{name,exact:true}).first();
  const status=page.locator("footer .sense");
  const ready=status.filter({hasText:"索引就绪"});
  const build=async first=>{
    await button("构建").click();
    if(first)await button("信任并继续").click();
    await status.waitFor({state:"detached"});
    await button("构建").waitFor({timeout:180000});
    const started=Date.now();
    await page.getByRole("tab",{name:"工作台",exact:true}).click();
    await page.getByText(/构建完成 .*退出码 0/).first().waitFor();
    await ready.waitFor({timeout:90000});
    console.log("ready after build",Date.now()-started,"ms");
    metrics(pid);
    return snapshot();
  };
  await press("Control+k");await press("Control+o");
  await page.getByRole("textbox",{name:"打开工程"}).fill(project);
  await button("打开").click();
  await page.locator("aside button.item").filter({hasText:"src"}).first().click();
  await page.locator("aside button.file").filter({hasText:"main.c"}).first().dblclick();
  await page.locator(".view-lines").waitFor();
  const first=await build(true);
  assert(first.size>30);
  const same=await build(false);
  assert.deepEqual(first,same);
  console.log("PASS incremental build reused unchanged index");
  const selector=page.getByLabel("当前构建配置");
  await selector.selectOption("Build1");
  await status.waitFor({state:"detached"});
  const both=await build(false);
  assert(both.size>first.size);
  for (const [key,mtime] of first)assert.equal(both.get(key),mtime);
  await selector.selectOption("Build0");
  await ready.waitFor({timeout:30000});
  assert.deepEqual(await snapshot(),both);
  await press("Control+,");
  await button("清理缓存").click();
  await page.getByText(/已清理索引/).waitFor();
  await status.filter({hasText:"正在索引"}).waitFor();
  await ready.waitFor({timeout:90000});
  const rebuilt=await snapshot();
  assert(rebuilt.size>30 && rebuilt.size<both.size);
  const logs=await readdir(join(profile,"log"));
  assert(logs.filter(p=>p.endsWith(".log")).length>=3);
  console.log("PASS two boards isolated, return to first, clear and rebuild, retained logs",logs);
  close();
});
