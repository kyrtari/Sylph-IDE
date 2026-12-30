// Exercise the packaged panel in Edge. This process has no native bridge or port access.
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { preview } from "vite";

const server = await preview({preview:{host:"127.0.0.1",port:0,strictPort:false}});
let browser;
try {
  browser = await chromium.launch({channel:"msedge",headless:true});
  const page = await browser.newPage();
  page.setDefaultTimeout(6000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.addInitScript(() => {
    window.isTauri = true;
    const serial = window.serial = { attempts:0, closed:0, sent:"", saved:"" };
    window.__TAURI_INTERNALS__ = {
      metadata:{currentWindow:{label:"main"},currentWebview:{label:"main"}},
      transformCallback: () => 1,
      async invoke(cmd, args) {
        if (cmd === "load_settings") return {settings:{}};
        if (cmd === "backend_version") return "mock";
        if (cmd === "serial_ports") return [{name:"TEST",label:"模拟端口"}];
        if (cmd === "open_serial") {
          if (++serial.attempts === 1) throw Error("端口被占用");
          serial.connection = args;
          serial.emit = data => args.progress.onmessage(data);
        }
        if (cmd === "session_input") serial.sent = args.text;
        if (cmd === "close_session") serial.closed++;
        if (cmd === "export_serial") {
          serial.saved = args.text;
          return "mock.log";
        }
      }
    };
  });
  await page.goto(server.resolvedUrls.local[0]);
  const button = name => page.getByRole("button", {name,exact:true});
  await page.getByRole("tab",{name:"串口"}).click();
  await button("刷新串口").click();
  assert(await button("连接").isDisabled());
  await page.getByLabel("串口",{exact:true}).selectOption("TEST");
  await button("连接").click();
  await page.getByText(/端口被占用/).waitFor();
  await button("连接").click();
  await button("断开").waitFor();
  assert.deepEqual(await page.evaluate(() => {
    const {baud,port} = window.serial.connection;
    const bytes = Array.from(new TextEncoder().encode("ECU_A 正常"));
    for (const part of [bytes.slice(0,7),bytes.slice(7)]) window.serial.emit({kind:"data",bytes:part});
    return [baud,port];
  }),[115200,"TEST"]);
  const log = page.locator('pre[aria-label="串口接收"]');
  await log.filter({hasText:"ECU_A 正常"}).waitFor();
  await page.getByTitle("移至右侧").click();
  await page.locator(".docked").waitFor();
  await page.setViewportSize({width:780,height:620});
  await button("断开").waitFor();
  await page.keyboard.press("Control+j");
  await page.keyboard.press("Control+j");
  await log.filter({hasText:"ECU_A 正常"}).waitFor();
  await page.getByTitle("移至底部").click();
  assert.equal(await page.evaluate(()=>window.serial.closed),0);
  await page.getByLabel("发送文本").fill("ping");
  await button("发送").click();
  assert.equal(await page.evaluate(()=>window.serial.sent),"ping\r\n");
  await button("导出串口日志").click();
  assert.equal(await page.evaluate(()=>window.serial.saved),"ECU_A 正常");
  await button("清空串口").click();
  assert.equal(await log.textContent(),"");
  await page.evaluate(() => {
    const bytes = Array(4096).fill(65);
    for(let i=0;i<257;i++) window.serial.emit({kind:"data",bytes});
    window.serial.emit({kind:"exit",message:"模拟拔出"});
  });
  await page.getByText("模拟拔出").waitFor();
  await page.getByText(/已截断 4096/).waitFor();
  assert.equal((await log.textContent()).length,64000);
  await button("导出串口日志").click();
  assert.equal(await page.evaluate(()=>window.serial.saved.length),1048576);
  assert.equal(await page.evaluate(()=>window.serial.attempts),2);
  await button("连接").click();
  await button("断开").waitFor();
  await page.evaluate(()=>window.serial.emit({kind:"data",bytes:[66]}));
  await log.filter({hasText:/B$/}).waitFor();
  await button("断开").click();
  assert.equal(await page.evaluate(()=>window.serial.closed),1);
  assert.deepEqual(errors,[]);
  console.log("PASS simulated serial selection, busy, UTF-8, TX, export, clear, bounds, unplug, reconnect");
} finally {
  await browser?.close();
  await server.close();
}
