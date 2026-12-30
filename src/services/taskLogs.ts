import { invoke } from "@tauri-apps/api/core";
import { paths, saveSetting, setting } from "./settings.svelte";

export function logDirectory() {
  return (setting("taskLogDirectory") as string | null) ?? null;
}

export async function defaultLogDirectory() { return paths().defaultLog; }

export async function saveLogDirectory(path: string | null) {
  const checked = await invoke<string>("check_log_directory", { path: path?.trim() ?? paths().defaultLog });
  const saved = path === null ? null : checked;
  await saveSetting("taskLogDirectory", saved);
  return saved;
}
