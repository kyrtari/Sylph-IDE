import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const legacyKeys = ["appearance", "environments", "builds", "sessions", "developerTools", "taskLogDirectory"] as const;
type Key = typeof legacyKeys[number] | "backgroundIndex" | "cacheDirectory" | "trust" | "debugPort";
type Snapshot = { settings: Partial<Record<Key, unknown>>; file: string; defaultLog: string; defaultCache: string; warning?:string; webCache?:string };
let snapshot: Snapshot = { settings: {}, file: "", defaultLog: "", defaultCache: "" };
export const storage = $state({ error: "", background: true, clearing: false, generation: 0 });
let writes = Promise.resolve();

function readLegacy() {
  const result: Snapshot["settings"] = {};
  for (const key of legacyKeys) {
    const item = localStorage.getItem("sylph." + key + ".v1");
    if (item !== null) result[key] = key === "taskLogDirectory" ? item : JSON.parse(item);
  }
  return result;
}

export async function initialize() {
  if (!isTauri()) {
    try { snapshot.settings = readLegacy(); } catch { /* Browser preview only. */ }
    return true;
  }
  if (getCurrentWindow().label === "migration") {
    let legacy, error;
    try { legacy = readLegacy(); } catch (e) { error = String(e); }
    await invoke("migrate_settings", {legacy, error});
    return false;
  }
  snapshot = await invoke<Snapshot>("load_settings");
  storage.error = snapshot.warning ?? "";
  storage.background = snapshot.settings.backgroundIndex !== false;
  return true;
}

export function paths() { return snapshot; }
export function setting(key: Key) { return snapshot.settings[key]; }

// Capture a plain snapshot immediately. Serialize writes and drain them before destroying the window.
export function saveSetting(key: Key, value: unknown) {
  const data = JSON.parse(JSON.stringify(value));
  const task = writes.then(async () => {
    if (isTauri()) await invoke("save_setting", {key, value:data});
    else localStorage.setItem("sylph." + key + ".v1", JSON.stringify(data));
    snapshot.settings[key] = data;
  });
  writes = task.catch(e => { storage.error = "配置保存失败 · " + String(e); });
  return task;
}
export async function flushSettings() {
  let last;
  do { last = writes; await last; } while (last !== writes);
}
export async function toggleIndex(enabled:boolean) {
  await saveSetting("backgroundIndex", enabled);
  storage.background = enabled;
}

export async function clearCache() {
  storage.clearing = true;
  try { return await invoke<boolean>("clear_cache"); }
  finally { storage.clearing = false; storage.generation++; }
}
