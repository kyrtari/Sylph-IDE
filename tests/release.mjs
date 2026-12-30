// Exercise both shipping payloads without running the installer or touching HKCU.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { runDesktop } from "./desktop.mjs";

const version = JSON.parse(readFileSync("package.json", "utf8")).version;
const root = resolve("target/releases/v" + version);
const base = "Sylph-IDE_" + version + "_x64";
const sums = readFileSync(join(root, "SHA256SUMS.txt"), "utf8").trim().split(/\r?\n/);
const files = ["LICENSE.txt", "THIRD-PARTY-NOTICES.txt", "sylph-ide.exe"];
const sha = path => createHash("sha256").update(readFileSync(path)).digest("hex");
assert.equal(sums.length, 2);
let noticeHash;
for (const ext of ["-setup.exe", ".zip"]) {
  const name = base + ext;
  const file = join(root, name);
  assert(sums.includes(sha(file) + "  " + name), "Checksum mismatch for " + name);
  const dir = mkdtempSync(resolve("src-tauri/target/alpha-check-"));
  // Only extract the three application files, never the installer plug-ins.
  execFileSync("7z.exe", ["e", file, "-o" + dir, ...files], { windowsHide:true });
  assert.deepEqual(readdirSync(dir).sort(), files);
  assert.equal(sha(join(dir, files[0])), sha("LICENSE"));
  const notices = readFileSync(join(dir, files[1]), "utf8");
  for (const token of ["Sylph IDE " + version, "monaco-editor ", "tauri v", "serialport v", "webview2-com v"])
    assert(notices.includes(token), "Missing notice: " + token);
  noticeHash ??= sha(join(dir, files[1]));
  assert.equal(sha(join(dir, files[1])), noticeHash);
  const executable = join(dir, files[2]);
  const pe = readFileSync(executable);
  assert.equal(pe.readUInt16LE(pe.readUInt32LE(0x3c) + 4), 0x8664, "Expected x64");
  await runDesktop(join(dir, "profile"), async (page, close) => {
    await page.getByText("Rust 核心 v" + version, {exact:true}).waitFor();
    await page.locator(".welcome").waitFor();
    assert.equal(await page.locator("html").getAttribute("data-theme"), "dark");
    await page.locator("button.file").filter({hasText:"main.c"}).dblclick();
    await page.locator(".view-lines").filter({hasText:"Heartbeat"}).first().waitFor();
    await page.keyboard.press("Control+Home");
    // One edit so a single Undo restores the clean model.
    await page.keyboard.insertText("Alpha");
    await page.locator(".view-lines").filter({hasText:"Alpha"}).first().waitFor();
    await page.locator(".tab.dirty").waitFor();
    await page.keyboard.press("Control+z");
    await page.locator(".tab.dirty").waitFor({state:"detached"});
    await page.screenshot({path:join(dir, "editor.png")});
    close();
  }, executable, version === "0.2.0-alpha.1");
  console.log("PASS", name, "checksum, notices, x64, version, first launch and editing", dir);
}
