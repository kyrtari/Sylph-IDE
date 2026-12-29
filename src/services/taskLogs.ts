import { invoke } from "@tauri-apps/api/core";

const key = "sylph.taskLogDirectory.v1";

export function logDirectory() {
  return localStorage.getItem(key);
}

export function defaultLogDirectory() {
  return invoke<string>("default_log_directory");
}

export async function saveLogDirectory(path: string | null) {
  if (path === null) {
    localStorage.removeItem(key);
    return null;
  }
  const checked = await invoke<string>("check_log_directory", { path: path.trim() });
  localStorage.setItem(key, checked);
  return checked;
}
