// Read-only environment discovery against a synthetic machine layout.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { runDesktop, openProject } from "./desktop.mjs";

const target = resolve("src-tauri/target");
const fixture = await mkdtemp(join(target, "discover-"));
const workspace = join(fixture, "ZephyrWS");
const project = join(workspace, "探测工程");
const profile = join(fixture, "webview");
const source = join(workspace, "zephyr");
const sdk = join(workspace, "sdk", "zephyr-sdk-1.0.1");
const venv = join(workspace, ".venv");
const tools = join(fixture, "tools");
const tools2 = join(fixture, "tools2");
const cube = join(fixture, "cube");
const pythonPath = join(fixture, "python-path");
const systemRoot = process.env.SystemRoot ?? "C:\\Windows";

const touch = async file => {
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, "");
};
const text = async (file, value) => {
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, value);
};
const norm = value => value.trim().replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase();
const same = (a, b) => norm(a) === norm(b);

const env = {
  ZEPHYR_BASE: source,
  ZEPHYR_SDK_INSTALL_DIR: "",
  VIRTUAL_ENV: "",
  STM32_PRG_PATH: cube,
  PATH: [tools, tools2, cube, pythonPath, join(systemRoot, "System32"), systemRoot].join(";"),
};

const watch = page => {
  const errors = [];
  page.on("pageerror", error => errors.push(String(error)));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
  });
  return errors;
};
const button = (page, name) => page.getByRole("button", { name, exact: true });
const field = (page, key) => page.locator("#env-" + key);
const fieldBox = (page, key) => page.locator(".pg-field").filter({ has: page.locator("#env-" + key) });
const openWorkbench = async page => {
  await page.getByTitle("Zephyr 工作台", { exact: true }).click();
  if (!(await button(page, "Zephyr 环境").isVisible())) {
    await page.getByTitle("Zephyr 工作台", { exact: true }).click();
  }
  await button(page, "Zephyr 环境").click();
};
const openProjectFixture = async (page, profile, path) => {
  await openProject(page, profile, path);
  await page.locator(".project, footer").getByText(path.split(/[\\/]/).pop(), { exact: true }).waitFor();
};

try {
  await text(join(workspace, ".west", "config"), "[manifest]\npath = zephyr\n");
  await text(join(source, "VERSION"), "VERSION_MAJOR = 4\n");
  await mkdir(join(source, "include", "zephyr"), { recursive: true });
  await text(join(sdk, "sdk_version"), "1.0.1\n");
  await mkdir(join(sdk, "cmake"), { recursive: true });
  await touch(join(sdk, "gnu", "arm-zephyr-eabi", "bin", "arm-zephyr-eabi-gdb.exe"));
  await touch(join(sdk, "gnu", "riscv64-zephyr-elf", "bin", "riscv64-zephyr-elf-gdb.exe"));
  await text(join(venv, "pyvenv.cfg"), "home = C:/Python\n");
  await touch(join(venv, "Scripts", "python.exe"));
  await touch(join(venv, "Scripts", "west.exe"));
  for (const exe of ["cmake.exe", "ninja.exe", "clangd.exe"]) await touch(join(tools, exe));
  await touch(join(tools2, "ninja.exe"));
  await touch(join(cube, "STM32_Programmer_CLI.exe"));
  await touch(join(pythonPath, "python.exe"));
  await touch(join(pythonPath, "west.exe"));
  await mkdir(project, { recursive: true });
  const custom = join(fixture, "custom", "cmake.exe");
  await touch(custom);

  await runDesktop(profile, async (page, close) => {
    const errors = watch(page);
    await openProjectFixture(page, profile, project);
    await openWorkbench(page);
    await button(page, "自动探测本机环境").click();
    await page.locator(".pg-source").first().waitFor();
    assert(same(await field(page, "workspace").inputValue(), workspace));
    assert(same(await field(page, "source").inputValue(), source));
    assert(same(await field(page, "sdk").inputValue(), sdk));
    assert(same(await field(page, "venv").inputValue(), venv));
    assert(same(await field(page, "python").inputValue(), join(venv, "Scripts", "python.exe")));
    assert(same(await field(page, "west").inputValue(), join(venv, "Scripts", "west.exe")));
    assert(same(await field(page, "cmake").inputValue(), join(tools, "cmake.exe")));
    assert(same(await field(page, "ninja").inputValue(), join(tools, "ninja.exe")));
    assert(same(await field(page, "clangd").inputValue(), join(tools, "clangd.exe")));
    assert(same(await field(page, "programmer").inputValue(), join(cube, "STM32_Programmer_CLI.exe")));
    assert(same(await field(page, "gdb").inputValue(), join(sdk, "gnu", "arm-zephyr-eabi", "bin", "arm-zephyr-eabi-gdb.exe")));
    assert.match(await fieldBox(page, "source").locator(".pg-source").innerText(), /来源：环境变量 ZEPHYR_BASE/);
    assert.match(await fieldBox(page, "python").locator(".pg-source").innerText(), /来源：由虚拟环境推导/);
    assert.match(await fieldBox(page, "cmake").locator(".pg-source").innerText(), /来源：PATH/);
    assert.match(await fieldBox(page, "programmer").locator(".pg-source").innerText(), /来源：环境变量 STM32_PRG_PATH/);
    assert.match(await fieldBox(page, "gdb").locator(".pg-source").innerText(), /来源：由 Zephyr SDK 推导/);
    const notes = await page.locator(".pg-discovery").innerText();
    assert.match(notes, /已忽略 PATH 中的 python\.exe/);
    assert.match(notes, /已忽略 PATH 中的 west\.exe/);
    const ninjaCandidates = fieldBox(page, "ninja").locator(".pg-cand-row");
    const secondNinja = ninjaCandidates.filter({ hasText: "tools2" });
    assert.equal(await secondNinja.count(), 1);
    assert(same(await secondNinja.locator(".pg-candidate").innerText(), join(tools2, "ninja.exe")));
    assert.match(await secondNinja.locator(".pg-cand-src").innerText(), /PATH · 第 2 项/);
    const gdbCandidates = fieldBox(page, "gdb").locator(".pg-cand-row");
    assert.equal(await gdbCandidates.count(), 1);
    assert.match(await gdbCandidates.first().locator(".pg-cand-src").innerText(), /riscv64-zephyr-elf/);
    const status = await page.locator(".pg-status").innerText();
    assert.match(status, /已自动填入 11 项/);
    assert.match(status, /请检查后点击「保存并应用」/);
    assert(await button(page, "清空自动填入").isVisible());
    await page.screenshot({ path: join(target, "discover-dark.png") });
    console.log("PASS read-only discovery fills all 11 fields with sources, notes and candidates");

    await button(page, "清空自动填入").click();
    for (const key of ["workspace", "source", "sdk", "venv", "python", "west", "cmake", "ninja", "programmer", "clangd", "gdb"]) {
      assert.equal(await field(page, key).inputValue(), "", key);
    }
    assert.equal(await page.locator(".pg-source").count(), 0);
    assert.equal(await page.locator(".pg-discovery").count(), 0);
    assert.match(await page.locator(".pg-status").innerText(), /已清空自动填入/);
    console.log("PASS clearing auto-filled values restores an empty form");

    await field(page, "cmake").fill(custom);
    await button(page, "自动探测").click();
    await page.locator(".pg-source").first().waitFor();
    assert(same(await field(page, "cmake").inputValue(), custom));
    assert.equal(await fieldBox(page, "cmake").locator(".pg-source").count(), 0);
    assert(same(await field(page, "python").inputValue(), join(venv, "Scripts", "python.exe")));
    const kept = await page.locator(".pg-status").innerText();
    assert.match(kept, /已自动填入 10 项/);
    assert.match(kept, /1 项保留现有值/);
    const cmakeCandidates = fieldBox(page, "cmake").locator(".pg-cand-row");
    assert.equal(await cmakeCandidates.count(), 1);
    assert(same(await cmakeCandidates.first().locator(".pg-candidate").innerText(), join(tools, "cmake.exe")));
    assert.match(await cmakeCandidates.first().locator(".pg-cand-src").innerText(), /PATH/);
    console.log("PASS discovery keeps existing values and offers the other candidates");

    await button(page, "保存并应用").click();
    await page.locator(".pg-status").getByText(/已保存并应用/).waitFor();
    assert.equal(await page.locator(".pg-source").count(), 0);
    assert.equal(await page.locator(".pg-fstat.bad").count(), 0);
    assert.equal(await page.locator(".pg-item").filter({ hasText: "默认环境" }).count(), 1);
    assert.match(await page.locator(".pg-item").filter({ hasText: "默认环境" }).innerText(), /11 项已配置/);
    const removeButton = page.getByRole("button", { name: "删除环境", exact: true });
    await button(page, "新建环境").click();
    assert(await removeButton.isDisabled());
    await page.getByLabel("环境名称").fill("备用");
    await button(page, "保存并应用").click();
    await page.locator(".pg-status").getByText(/已保存并应用/).waitFor();
    assert.equal(await page.locator(".pg-item").count(), 2);
    assert(await removeButton.isEnabled());
    await removeButton.click();
    const confirm = page.getByRole("dialog");
    await confirm.getByText("删除环境「备用」？").waitFor();
    await confirm.getByRole("button", { name: "取消" }).click();
    await confirm.waitFor({ state: "detached" });
    assert.equal(await page.locator(".pg-item").count(), 2);
    await removeButton.click();
    await confirm.getByRole("button", { name: "删除" }).click();
    await confirm.waitFor({ state: "detached" });
    await page.locator(".pg-status").getByText(/已删除环境 · 备用/).waitFor();
    assert.equal(await page.locator(".pg-item").count(), 1);
    assert.match(await page.locator(".pg-item").first().innerText(), /默认环境[\s\S]*当前/);
    await removeButton.click();
    await confirm.getByRole("button", { name: "删除" }).click();
    await page.locator(".pg-rail-empty").getByText("尚未保存环境", { exact: true }).waitFor();
    assert(await removeButton.isDisabled());
    await page.locator(".pg-status").getByText(/已删除环境 · 默认环境/).waitFor();
    assert.deepEqual(errors, []);
    close();
  }, undefined, false, env);
  console.log("PASS untrusted project can discover, validate and save");
  const persisted = JSON.parse(await readFile(join(profile, ".sylph", "settings.json"), "utf8"));
  assert.deepEqual(persisted.settings.environments.profiles, []);
  assert.equal(persisted.settings.environments.active, "");
  console.log("PASS environment delete asks for confirmation, switches to the remaining environment and persists");

  const noVenvWorkspace = join(fixture, "NoVenv");
  const noVenvProject = join(noVenvWorkspace, "无虚拟环境");
  const noVenvSource = join(noVenvWorkspace, "zephyr");
  const noVenvSdk = join(noVenvWorkspace, "sdk", "zephyr-sdk-1.0.1");
  await text(join(noVenvWorkspace, ".west", "config"), "[manifest]\npath = zephyr\n");
  await text(join(noVenvSource, "VERSION"), "VERSION_MAJOR = 4\n");
  await mkdir(join(noVenvSource, "include", "zephyr"), { recursive: true });
  await text(join(noVenvSdk, "sdk_version"), "1.0.1\n");
  await mkdir(join(noVenvSdk, "cmake"), { recursive: true });
  await mkdir(noVenvProject, { recursive: true });
  const profile2 = join(fixture, "webview2");
  await runDesktop(profile2, async (page, close) => {
    const errors = watch(page);
    await openProjectFixture(page, profile2, noVenvProject);
    await openWorkbench(page);
    assert(await page.getByRole("button", { name: "删除环境", exact: true }).isDisabled());
    await page.locator(".pg-rail-empty").getByText("尚未保存环境", { exact: true }).waitFor();
    await button(page, "自动探测本机环境").click();
    await page.locator(".pg-source").first().waitFor();
    assert(same(await field(page, "workspace").inputValue(), noVenvWorkspace));
    assert(same(await field(page, "source").inputValue(), noVenvSource));
    assert(same(await field(page, "sdk").inputValue(), noVenvSdk));
    assert.equal(await field(page, "venv").inputValue(), "");
    assert.equal(await field(page, "python").inputValue(), "");
    assert.equal(await field(page, "west").inputValue(), "");
    const venvNote = await fieldBox(page, "venv").locator(".pg-fstat.neutral").innerText();
    assert.match(venvNote, /未找到虚拟环境/);
    const westNote = await fieldBox(page, "west").locator(".pg-fstat.neutral").innerText();
    assert.match(westNote, /未找到虚拟环境/);
    assert.match(await page.locator(".pg-discovery").innerText(), /未找到虚拟环境：Python 与 west 不会从 PATH 自动填写/);
    const status = await page.locator(".pg-status").innerText();
    assert.match(status, /需手动填写：Python 虚拟环境、Python、west/);
    await page.screenshot({ path: join(target, "discover-no-venv.png") });
    assert.deepEqual(errors, []);
    close();
  }, undefined, false, {
    ...env,
    ZEPHYR_BASE: noVenvSource,
    PATH: [tools, pythonPath, join(systemRoot, "System32"), systemRoot].join(";"),
  });
  console.log("PASS missing virtual environment leaves Python and west empty with reasons");
} finally {
  await import("node:fs/promises").then(fs => fs.rm(fixture, { recursive: true, force: true }));
}
