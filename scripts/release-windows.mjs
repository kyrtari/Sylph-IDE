import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { notices } from "./notices.mjs";

const json = file => JSON.parse(readFileSync(file, "utf8"));
const { version } = json("package.json");
const lock = json("package-lock.json");
const config = json("src-tauri/tauri.conf.json");
const cli = resolve("node_modules/@tauri-apps/cli/tauri.js");
const run = (command, args) => execFileSync(command, args, { stdio: "inherit", windowsHide: true });
const hash = file => createHash("sha256").update(readFileSync(file)).digest("hex");

assert.equal(process.platform, "win32");
assert.equal(process.arch, "x64");
assert.match(execFileSync("rustc", ["-vV"], {encoding:"utf8"}), /^host: x86_64-pc-windows-msvc\s*$/m);
assert.match(version, /^\d+\.\d+\.\d+(-[\w.-]+)?$/);
assert.equal(lock.version, version);
assert.equal(lock.packages[""].version, version);
assert.equal(config.version ?? version, version);

const output = resolve("target/releases/v" + version);
const base = "Sylph-IDE_" + version + "_x64";
const archive = base + ".zip";
const installer = base + "-setup.exe";
const binary = "sylph-ide.exe";
const release = resolve("src-tauri/target/release");
const setup = join(release, "bundle/nsis", config.productName + "_" + version + "_x64-setup.exe");
mkdirSync(output, {recursive:true});
const stage = mkdtempSync(resolve("target/alpha-"));
const files = [binary, "LICENSE.txt", "THIRD-PARTY-NOTICES.txt"];

// NSIS stamps the executable, so take the standalone copy before bundling.
run(process.execPath, [cli, "build", "--ci", "--no-bundle", "--", "--locked"]);
copyFileSync(join(release, binary), join(stage, binary));
copyFileSync("LICENSE", join(stage, files[1]));
writeFileSync(join(stage, files[2]), notices(version));
run("tar.exe", ["-a", "-cf", join(stage, archive), "-C", stage, ...files]);

const overlay = join(stage, "bundle.json");
const resources = Object.fromEntries(files.slice(1).map(name => [join(stage, name), name]));
writeFileSync(overlay, JSON.stringify({bundle:{resources}}));
const started = Date.now();
run(process.execPath, [cli, "bundle", "--ci", "--bundles", "nsis", "--config", overlay]);
assert(statSync(setup).mtimeMs >= started - 2000, "Stale NSIS output");
assert(statSync(setup).size <= 40_000_000, "Installer exceeds the MVP budget");
copyFileSync(setup, join(stage, installer));
const sums = [installer, archive].map(name => hash(join(stage, name)) + "  " + name);
writeFileSync(join(stage, "SHA256SUMS.txt"), sums.join("\n") + "\n");
for (const name of [installer, archive, "SHA256SUMS.txt"]) {
  copyFileSync(join(stage, name), join(output, name));
  console.log(name, statSync(join(output, name)).size, "bytes");
}
console.log(output, ...sums);
