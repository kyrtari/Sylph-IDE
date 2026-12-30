// Windows Release, including WebView2 CDP attachment. DOM visibility is a proxy for presentation.
import { cp, mkdtemp, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";

const root=await mkdtemp(resolve("src-tauri/target/warm-"));
const project=join(root,"hello_sylph"), profile=join(root,"profile");
await cp("samples/hello_sylph",project,{recursive:true});
console.log("Startup samples",root);
const times=[];
for (let i=0;i<=20;i++) {
  await runDesktop(profile,async(page,close,_pid,started)=>{
    if (!i) {
      await page.keyboard.press("Control+k");
      await page.keyboard.press("Control+o");
      await page.getByRole("textbox",{name:"打开工程"}).fill(project);
      await page.getByRole("button",{name:"打开",exact:true}).click();
      const row=text=>page.locator("aside button.item").filter({hasText:text}).first();
      await row("src").click();
      await row("main.c").dblclick();
    }
    const lines=page.locator(".view-lines").first();
    await lines.filter({hasText:"Heartbeat"}).waitFor();
    await page.keyboard.press("Control+Home");
    await page.keyboard.insertText("X");
    await lines.filter({hasText:"X/*"}).waitFor();
    if (i) {
      times.push(Math.round(performance.now()-started));
      await writeFile(join(root,"samples.json"),JSON.stringify(times));
    }
    await page.keyboard.press("Control+z");
    await page.locator(".tab.dirty").waitFor({state:"detached"});
    close();
  });
}
console.log("Warm launch to edited DOM (ms)",times,"P95",times.toSorted((a,b)=>a-b)[18]);
