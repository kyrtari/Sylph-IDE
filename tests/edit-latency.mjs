// Keydown to the first animation frame after Monaco updates its rendered line.
// This is a repeatable DOM proxy. It does not measure physical display latency.
import { cp, mkdtemp, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";

const root=await mkdtemp(resolve("src-tauri/target/latency-"));
const project=join(root,"hello_sylph");
await cp("samples/hello_sylph",project,{recursive:true});
const line="int value = 123;\n";
await writeFile(join(project,"src","large.c"),line.repeat(Math.ceil(1048576/line.length)).slice(0,1048576));
console.log("Editing samples",root);
await runDesktop(join(root,"profile"),async(page,close)=>{
  const key=k=>page.keyboard.press(k);
  await key("Control+k"); await key("Control+o");
  await page.getByRole("textbox",{name:"打开工程"}).fill(project);
  await page.getByRole("button",{name:"打开",exact:true}).click();
  const row=name=>page.locator("aside button.item").filter({hasText:name}).first();
  await row("src").click();
  for (const file of ["main.c","large.c"]) {
    await row(file).dblclick();
    await page.locator(".view-lines").filter({hasText:file==="main.c" ? "Heartbeat" : "value"}).first().waitFor();
    await key("Control+Home");
    const samples=[];
    for (let i=0;i<200;i++) {
      await page.evaluate(()=>{
        window.measured=new Promise((resolve,reject)=>{
          const timeout=setTimeout(()=>reject(Error("Missing rendered character")),2000);
          window.addEventListener("keydown",()=>{
            const start=performance.now();
            function frame() {
              if (!document.querySelector(".view-lines .view-line")?.textContent.startsWith("x")) {
                requestAnimationFrame(frame);
                return;
              }
              clearTimeout(timeout);
              resolve(performance.now()-start);
            }
            requestAnimationFrame(frame);
          },{capture:true,once:true});
        });
      });
      await key("x");
      samples.push(await page.evaluate(()=>window.measured));
      await key("Backspace");
      await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
    }
    console.log(file,"P95 ms",samples.toSorted((a,b)=>a-b)[189]);
    await writeFile(join(root,file+".json"),JSON.stringify(samples));
    await key("Control+s");
    await page.locator(".tab.dirty").waitFor({state:"detached"});
  }
  close();
});
