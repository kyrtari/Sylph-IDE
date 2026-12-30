import { saveSetting, setting } from "../services/settings.svelte";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const defaults = { dark: true, fontSize: 15, numbers: true, wrap: false, highlight: true };


function read() {
  try {
    const parsed = setting("appearance") as typeof defaults;
    const valid = Object.entries(defaults).every(([name, value]) =>
      typeof parsed[name as keyof typeof defaults] === typeof value
    );
    if (valid && Number.isInteger(parsed.fontSize) && parsed.fontSize >= 11 && parsed.fontSize <= 22)
      return parsed as typeof defaults;
  } catch {
    // A corrupt or unavailable store must not prevent the workbench from opening.
  }
  return { ...defaults };
}

export function createPreferences() {
  const values = $state(read());
  let persisted = $state(true);

  $effect(() => {
    void saveSetting("appearance", values).then(() => persisted = true, () => persisted = false);
  });

  $effect.pre(() => {
    const theme = values.dark ? "dark" : "light";
    document.documentElement.dataset.theme = theme;
    if (isTauri()) {
      void getCurrentWindow().setTheme(theme).catch(console.warn);
    }
  });

  return {
    values,
    update(changes: Partial<typeof defaults>) { Object.assign(values, changes); },
    get persisted() { return persisted; },
    reset() { Object.assign(values, defaults); },
  };
}

export type Preferences = ReturnType<typeof createPreferences>;
