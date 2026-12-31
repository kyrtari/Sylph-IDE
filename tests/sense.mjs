import assert from "node:assert/strict";
import { join } from "node:path";
import { execFileSync } from "node:child_process";

export function metrics(pid) {
  const script = "$p=Get-CimInstance Win32_Process -Filter \"ParentProcessId="+pid+" AND Name='clangd.exe'\"; if($p){$p | Select-Object PeakWorkingSetSize,KernelModeTime,UserModeTime,CommandLine | ConvertTo-Json -Compress}";
  const info = JSON.parse(execFileSync("powershell.exe",["-NoProfile","-Command",script],{encoding:"utf8",windowsHide:true}));
  assert.match(info.CommandLine,/-j=2/);
  assert.match(info.CommandLine,/--background-index /);
  console.log("clangd CPU s", (Number(info.KernelModeTime)+Number(info.UserModeTime))/1e7, "peak MiB", info.PeakWorkingSetSize/1024);
}

export async function verifySense(page,root) {
  const press = key=>page.keyboard.press(key);
  async function undoEdits(){
    const dirty=page.locator(".tab.dirty");
    for(let i=0;i<12 && await dirty.count();i++)await press("Control+z");
    await dirty.waitFor({state:"detached"});
  }
  const ready = page.locator("footer .sense").filter({hasText:"索引就绪"});
  const menu = page.locator(".monaco-menu").first();
  const main = page.locator(".tab .name").filter({hasText:"main.c"}).first();
  const source = page.locator(".view-lines");
  async function action(target,label,theme){
    const box=await target.boundingBox();
    assert(box);
    await page.mouse.click(box.x+box.width/2,box.y+box.height/2,{button:"right"});
    await menu.getByText(label,{exact:true}).waitFor();
    const text=await menu.innerText();
    assert.match(text,/F12/);
    assert.match(text,/Shift\+F12/i);
    const surface=await menu.locator(".monaco-action-bar").first().evaluate(el=>getComputedStyle(el).backgroundColor);
    assert.match(surface,/^rgb\(/);
    await menu.getByText(label,{exact:true}).hover();
    await page.waitForTimeout(200); // Monaco deliberately ignores mouse-up for 100 ms.
    await page.screenshot({path:join(root,"menu-"+theme+".png")});
    await menu.getByText(label,{exact:true}).click();
  }
  await main.click();
  await press("Control+Home");
  await page.keyboard.insertText('#include <zephyr/sys/printk.h>\nvoid demo(void) { printk("probe"); }\n');
  const name=source.getByText("printk",{exact:true}).first();
  await name.waitFor();
  await press("Control+Home");
  await action(name,"查找引用","dark");
  const results=page.locator(".locations");
  await results.getByText(/printk\.c/).first().waitFor();
  await results.getByText(/boot_banner\.c/).first().waitFor();
  await results.locator(".close").click();
  await name.click();
  await press("Shift+F12");
  await results.getByText(/boot_banner\.c/).first().waitFor();
  await results.locator(".close").click();
  await name.click();
  await press("F12");
  await page.locator(".crumbs").filter({hasText:"printk.c"}).waitFor();
  await main.click();
  await press("Control+Home");
  await press("Control+,");
  await page.getByRole("button", { name: /Sylph 浅色/ }).click();
  await main.click();
  await action(name,"转到定义","light");
  await page.locator(".crumbs").filter({hasText:"printk.c"}).waitFor();
  const definition=source.getByText("printk",{exact:true}).first();
  await definition.waitFor();
  await action(definition,"查找引用","readonly");
  await results.getByText(/main\.c/).first().waitFor();
  await results.locator(".close").click();
  await main.click();
  await undoEdits();
  console.log("PASS right-click target, opaque menus, key hints, unseen definition and references, read-only code");
  await press("Control+,");
  const toggle=page.getByLabel("全量后台索引");
  assert(await toggle.isChecked());
  await toggle.uncheck();
  await ready.waitFor({state:"detached"});
  await main.click();
  await page.getByTitle("clangd 已就绪",{exact:true}).waitFor();
  await press("Control+End");
  await page.keyboard.insertText("\nvoid sylph_test(void) { gpio_pin_conf");
  await press("Control+Space");
  await page.locator(".suggest-widget .monaco-list-row").filter({hasText:"gpio_pin_configure_dt"}).first().waitFor();
  await press("Escape");
  await undoEdits();
  assert.equal(await page.locator("footer .sense").count(),0);
  await press("Control+,");
  await toggle.check();
  await main.click();
  await ready.waitFor({timeout:30000});
  console.log("PASS index off, completion retained, index on");
}
