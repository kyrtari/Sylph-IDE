import { saveSetting, setting } from "../services/settings.svelte";
import { disk, type Check, type EnvSnapshot, type Scope } from "../services/workspace";

export const fields = [
  ["workspace", "West 工作区", "含 .west/config 的根目录"],
  ["source", "Zephyr 源码", "含 VERSION 与 include/zephyr 的目录"],
  ["sdk", "Zephyr SDK", "SDK 版本目录或其父目录"],
  ["venv", "Python 虚拟环境", "虚拟环境根目录或 Scripts"],
  ["python", "Python", "安装目录或 python.exe"],
  ["west", "west", "安装目录或 west.exe"],
  ["cmake", "CMake", "安装目录或 cmake.exe"],
  ["ninja", "Ninja", "目录或 ninja.exe"],
  ["programmer", "STM32CubeProgrammer", "安装目录或 STM32_Programmer_CLI.exe"],
  ["clangd", "clangd（可选）", "安装目录或 clangd.exe"],
  ["gdb", "GDB（可选）", "交叉工具链目录或 arm-zephyr-eabi-gdb.exe"],
] as const;

export type Paths = Record<string, string>;
type Profile = { name: string; input: Paths };


export function normalizedInputs(input: Paths): Paths {
  return Object.fromEntries(fields.map(([key]) => [key, (input[key] ?? "").trim()]));
}

function sameInputs(a: Paths, b: Paths) {
  return fields.every(([key]) => (a[key] ?? "").trim() === (b[key] ?? "").trim());
}

export function createEnvironments(notify: (message: string, error?: boolean) => void) {
  let profiles = $state.raw<Profile[]>([]);
  let active = $state("默认环境");
  let source = $state.raw<Scope | null>(null);
  let checks = $state.raw<Record<string, Check>>({});
  let snapshot = $state.raw<EnvSnapshot | null>(null);
  // The build configuration can refer to a different profile from the source explorer.
  let lastBuildProbe: EnvSnapshot | null = null;
  let busy = $state(false);
  try {
    const saved = setting("environments") as {active:string;profiles:Profile[]};
    if (Array.isArray(saved?.profiles)) {
      const loaded: Profile[] = saved.profiles.filter((p: Profile) => typeof p?.name === "string" && p.input && typeof p.input === "object");
      if (loaded.some(p => p.name === saved.active)) active = saved.active;
      profiles = loaded;
    }
  } catch { notify("无法读取本机环境设置", true); }
  const current = $derived(profiles.find(p => p.name === active));

  async function activateProfile(profile: Profile, results?: Record<string, Check>, probed?: EnvSnapshot) {
    const stored: Profile = { name: profile.name, input: normalizedInputs(profile.input) };
    const validation = results ?? await disk.check(stored.input);
    const path = validation.source?.path ?? "";
    const next = path === (source?.root ?? "") ? source : await disk.activate(path, true);
    lastBuildProbe = null;
    active = stored.name;
    checks = probed?.checks ?? validation;
    snapshot = probed && sameInputs(probed.inputs, stored.input) ? probed : null;
    source = next;
    return stored;
  }

  async function apply(profile: Profile, results?: Record<string, Check>, previous?: string, probed?: EnvSnapshot) {
    if (busy || !disk.desktop) return;
    busy = true;
    try {
      const stored = await activateProfile(profile, results, probed);
      profiles = [...profiles.filter(p => p.name !== stored.name && p.name !== previous), stored];
      await saveSetting("environments", {active, profiles});
    } finally { busy = false; }
  }

  async function remove(name: string) {
    if (busy || !disk.desktop) return;
    if (!profiles.some(p => p.name === name)) return;
    busy = true;
    try {
      const remaining = profiles.filter(p => p.name !== name);
      profiles = remaining;
      lastBuildProbe = null;
      if (active === name) {
        checks = {};
        snapshot = null;
        if (remaining.length) await activateProfile(remaining[0]);
        else {
          active = "";
          source = await disk.activate("", true);
        }
      }
      await saveSetting("environments", {active, profiles});
    } finally { busy = false; }
  }

  async function select(name: string) {
    const profile = profiles.find(p => p.name === name);
    if (profile) await apply(profile);
  }

  async function probe(input: Paths): Promise<EnvSnapshot> {
    const values = normalizedInputs(input);
    const result = await disk.probe(values);
    lastBuildProbe = result;
    if (current && sameInputs(normalizedInputs(current.input), values)) {
      checks = result.checks;
      snapshot = result;
    }
    return result;
  }

  function matches(name: string, snap: EnvSnapshot) {
    const profile = profiles.find(p => p.name === name);
    return !!profile && sameInputs(normalizedInputs(profile.input), snap.inputs);
  }

  async function ensureSnapshot(name: string, taskId?: string): Promise<EnvSnapshot> {
    const profile = profiles.find(p => p.name === name);
    if (!profile) throw new Error("所选环境不存在：" + name + "。请先在「Zephyr 环境」中创建并保存。");
    const values = normalizedInputs(profile.input);
    if (snapshot?.build_ok && active === name && matches(name, snapshot)) {
      return snapshot;
    }
    if (lastBuildProbe?.build_ok && matches(name, lastBuildProbe)) return lastBuildProbe;
    const result = await disk.probe(values, taskId);
    if (!matches(name, result)) throw new Error("环境已变更，请重新探测");
    lastBuildProbe = result;
    if (active === name) {
      checks = result.checks;
      snapshot = result;
    }
    return result;
  }

  return {
    get profiles() { return profiles; }, get current() { return current; },
    get source() { return source; }, get checks() { return checks; },
    get snapshot() { return snapshot; }, get busy() { return busy; },
    apply, remove, select, probe, ensureSnapshot, matches,
    async restore(name?: string) {
      try { await select(profiles.find(p => p.name === name)?.name ?? active); }
      catch (e) { notify("环境恢复失败 · " + String(e), true); }
    },
  };
}

export type Environments = ReturnType<typeof createEnvironments>;
