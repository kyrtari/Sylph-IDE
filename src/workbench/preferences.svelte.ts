import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const defaults = { dark: true, fontSize: 15, numbers: true, wrap: false, highlight: true };
const key = "sylph.appearance.v1";

function read() {
  try {
    const parsed = JSON.parse(localStorage.getItem(key) ?? "{}");
    const valid = Object.entries(defaults).every(([name, value]) =>
      typeof parsed[name] === typeof value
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
    const data = JSON.stringify(values);
    try {
      localStorage.setItem(key, data);
      persisted = true;
    } catch {
      persisted = false;
    }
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
