import { disk, type Check, type Scope } from "../services/workspace";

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
] as const;

export type Paths = Record<string, string>;
type Profile = { name: string; input: Paths };
const storage = "sylph.environments.v1";

export function createEnvironments(notify: (message: string, error?: boolean) => void) {
  let profiles = $state.raw<Profile[]>([]);
  let active = $state("默认环境");
  let source = $state.raw<Scope | null>(null);
  let checks = $state.raw<Record<string,Check>>({});
  let busy = $state(false);
  try {
    const saved = JSON.parse(localStorage.getItem(storage) ?? "null");
    if (Array.isArray(saved?.profiles)) {
      const loaded: Profile[] = saved.profiles.filter((p:Profile) => typeof p?.name === "string" && p.input && typeof p.input === "object");
      if (loaded.some(p => p.name === saved.active)) active = saved.active;
      profiles = loaded;
    }
  } catch { notify("无法读取本机环境设置", true); }
  const current = $derived(profiles.find(p => p.name === active));
  async function apply(profile: Profile, results?: Record<string,Check>, previous?: string) {
    if (busy || !disk.desktop) return;
    busy = true;
    try {
      const validation = results ?? await disk.check(profile.input);
      const path = validation.source?.path ?? "";
      const next = path === (source?.root ?? "") ? source : await disk.activate(path,true);
      profiles = [...profiles.filter(p => p.name !== profile.name && p.name !== previous),profile];
      active = profile.name;
      checks = validation;
      source = next;
      localStorage.setItem(storage, JSON.stringify({active, profiles}));
    } finally { busy = false; }
  }
  async function select(name: string) {
    const profile = profiles.find(p => p.name === name);
    if (profile) await apply(profile);
  }
  return {
    get profiles() {return profiles;}, get current() {return current;},
    get source() {return source;}, get checks() {return checks;}, get busy() {return busy;},
    apply, select,
    async restore(name?:string) {
      try { await select(profiles.find(p => p.name === name)?.name ?? active); }
      catch (e) {notify("环境恢复失败 · " + String(e),true);}
    },
  };
}

export type Environments = ReturnType<typeof createEnvironments>;
